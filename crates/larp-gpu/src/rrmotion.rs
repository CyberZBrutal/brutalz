//! How what a surface mirrors moved, for DLSS Ray Reconstruction (`GBuffer.SpecularMvec`).
//!
//! The title's motion vectors follow the surface. A picture in still water or a wet road is not on it: it
//! lies behind it as far as its ray went, and moves with the camera as something at that depth does. With the
//! surface's motion alone the denoiser looks for a reflection's earlier frames in the wrong place, and it
//! smears or flickers. Here each glossy pixel gets the motion of the point its ray hit, seen in a flat mirror.
//! Rough surfaces, those that moved by themselves (the title's vectors say so) and those whose ray is not known
//! keep the title's.
//!
//! From VODKA v0.9.1 (`rr/motion.rs`, `motion.hlsl`), in the terms of our guides (`crate::rrdecode`).

use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
use std::sync::{Mutex, OnceLock};

use windows::Win32::Graphics::Direct3D12::*;
use windows::Win32::Graphics::Dxgi::Common::*;
use windows::core::s;

use crate::dlssfg::View;
use crate::host::HostList;
use crate::rrdecode::{Outputs, Pass};
use crate::rrhit::{Rays, Snapshot};

const GROUP: u32 = 8;
const HEAPS: usize = 16;
const VIEWS: u32 = 8;
const WORDS: usize = 28;

const SOURCE: &str = r#"
cbuffer Motion : register(b0) {
    uint2 extent;
    // bit 0: the scene's rays; bit 1: the water's; bit 2: the water's surface; bit 3: the camera of the frame before
    uint sources;
    uint padding;
    uint2 scene_rays;
    uint2 water_rays;
    float2 pixel_scale;
    float2 depth_ab;
    float2 lens;
    float2 old_lens;
    // The camera of now in the one before: each row gives a coordinate there of (view space, 1).
    float4 old_right;
    float4 old_up;
    float4 old_forward;
};
Texture2D<float4> normal_roughness : register(t0);
Texture2D<float> scene_depth : register(t1);
Texture2D<float2> surface_motion : register(t2);
Texture2D<float4> scene_hit : register(t3);
Texture2D<float4> water_surface : register(t4);
Texture2D<float> water_depth : register(t5);
Texture2D<float2> water_hit : register(t6);
RWTexture2D<float2> result : register(u0);

static const float SKY = 65504.0;

// The distance from the camera's plane of the surface in front, and whether that is water.
float surface_z(uint2 p, out bool wet) {
    float d = scene_depth[p];
    wet = false;
    if ((sources & 4u) != 0u) {
        float4 s = water_surface[p];
        float w = water_depth[p];
        wet = any(s.rgb) && ((uint)round(saturate(s.a) * 255.0) & 63u) != 0u
            && w > 0.0 && w <= 1.0 && d >= 0.0 && w >= d * 0.999;
        if (wet) d = w;
    }
    return d > 0.0 && d <= 1.0 ? depth_ab.y / (d - depth_ab.x) : 0.0;
}

// As the title keeps it: nothing where no ray went, negative where it hit nothing.
float ray_at(int2 q, bool wet) {
    int2 size = int2(wet ? water_rays : scene_rays);
    if (any(q < 0) || any(q >= size)) return 0.0;
    float d = wet ? water_hit[q].x : scene_hit[q].x;
    if (!isfinite(d) || d == 0.0) return 0.0;
    return d < 0.0 ? SKY : min(d, SKY);
}

float ray_distance(uint2 p, bool wet) {
    return ray_at(int2(p * (wet ? water_rays : scene_rays) / extent), wet);
}

// Fewer rays than pixels: the nearest that went.
float ray_near(uint2 p, bool wet) {
    static const int2 around[9] = {
        int2(0, 0), int2(-1, 0), int2(1, 0), int2(0, -1), int2(0, 1), int2(-1, -1), int2(1, -1), int2(-1, 1), int2(1, 1)
    };
    int2 q = int2(p * (wet ? water_rays : scene_rays) / extent);
    float d = 0.0;
    [loop] for (int i = 0; i < 9 && d == 0.0; ++i) d = ray_at(q + around[i], wet);
    return d;
}

// One over the depth of what is mirrored: what the camera's own step is weighed by. Zero for the sky.
float inverse_depth(float z, float inv_length, float d) {
    return d >= SKY ? 0.0 : rcp(z + d * inv_length);
}

float filtered(uint2 p, float z, float3 n, bool wet, float center, float inv_length) {
    float sum = inverse_depth(z, inv_length, center);
    float count = 1.0;
    [loop] for (int y = -2; y <= 2; ++y) {
        [loop] for (int x = -2; x <= 2; ++x) {
            uint2 q = uint2(int2(p) + int2(x, y));
            if (any(q >= extent) || (x == 0 && y == 0)) continue;
            float d = ray_distance(q, wet);
            if (d == 0.0) continue;
            float4 other = normal_roughness[q];
            if (other.a >= 0.65 || dot(n, other.xyz) < 0.95) continue;
            bool other_wet;
            float depth = surface_z(q, other_wet);
            if (other_wet == wet && abs(depth - z) <= 0.02 * z) {
                sum += inverse_depth(z, inv_length, d);
                count += 1.0;
            }
        }
    }
    return sum / count;
}

// Where the point `ray / k` of the camera's space was in the picture before, less where it is: in pixels.
bool moved(float3 ray, float k, float2 ndc, out float2 pixels) {
    float4 v = float4(ray, k);
    float3 before = float3(dot(old_right, v), dot(old_up, v), dot(old_forward, v));
    pixels = 0.0;
    if (!(before.z > 0.0001)) return false;
    pixels = (before.xy * old_lens / before.z - ndc) * float2(0.5, -0.5) * float2(extent);
    return all(isfinite(pixels));
}

float2 reflected(uint2 p, float2 surface) {
    if ((sources & 8u) == 0u) return surface;
    float4 nr = normal_roughness[p];
    if (!all(isfinite(nr)) || nr.a >= 0.65 || dot(nr.xyz, nr.xyz) < 0.5) return surface;
    bool wet;
    float z = surface_z(p, wet);
    if (!(z > 0.0) || !isfinite(z) || (sources & (wet ? 2u : 1u)) == 0u) return surface;
    float d = ray_near(p, wet);
    if (d == 0.0) return surface;
    float2 ndc = (float2(p) + 0.5) / float2(extent) * float2(2, -2) + float2(-1, 1);
    float3 ray = float3(ndc / lens, 1.0);
    float keep = saturate((nr.a - 0.45) / 0.20);
    // The title's vectors on water are the ground's below it. Elsewhere they tell what moved by itself.
    if (!wet) {
        float2 still;
        if (!moved(ray, rcp(z), ndc, still)) return surface;
        keep = max(keep, smoothstep(0.75, 1.25, length(still - surface * pixel_scale)));
        if (keep >= 1.0) return surface;
    }
    float2 pixels;
    if (!moved(ray, filtered(p, z, nr.xyz, wet, d, rsqrt(dot(ray, ray))), ndc, pixels)) return surface;
    float2 mv = pixels / pixel_scale;
    return all(isfinite(mv)) && all(abs(mv) <= SKY) ? lerp(mv, surface, keep) : surface;
}

[RootSignature("RootConstants(num32BitConstants=28, b0), DescriptorTable(SRV(t0, numDescriptors=7), UAV(u0, numDescriptors=1))")]
[numthreads(8, 8, 1)]
void larp_rr_motion(uint3 id : SV_DispatchThreadID) {
    if (any(id.xy >= extent)) return;
    float2 surface = surface_motion[id.xy];
    result[id.xy] = all(isfinite(surface)) && all(abs(surface) <= SKY) ? reflected(id.xy, surface) : 0.0;
}
"#;

/// On with the hit distance it is made from; `LARP_RR_SPECULAR_MOTION=0` turns it off.
pub(crate) fn wanted() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| !matches!(std::env::var("LARP_RR_SPECULAR_MOTION").as_deref().map(str::trim), Ok("0" | "off")))
        && crate::rrhit::wanted()
}

static MADE: OnceLock<Option<Pass>> = OnceLock::new();

/// Makes the pass; asked on a thread of the decode pass's making.
pub(crate) fn make() {
    MADE.get_or_init(|| match crate::rrdecode::make_pass(SOURCE, s!("larp_rr_motion")) {
        Ok(pass) => Some(pass),
        Err(e) => {
            tracing::warn!(error = %e, "DLSS Ray Reconstruction: no pass for the reflections' motion (it takes the surfaces')");
            None
        }
    });
}

pub(crate) struct Inputs<'a> {
    /// The upscaling context, and the count of its dispatches.
    pub(crate) of: usize,
    pub(crate) dispatch: u64,
    pub(crate) reset: bool,
    pub(crate) view: View,
    pub(crate) vectors: &'a ID3D12Resource,
    pub(crate) scale: [f32; 2],
}

/// The camera of a context's last dispatch.
struct Before(usize, u64, View);

static BEFORE: Mutex<Option<Before>> = Mutex::new(None);

/// The camera of the dispatch right before this one, which takes its place.
fn before(kept: &mut Option<Before>, of: usize, dispatch: u64, reset: bool, view: View) -> Option<View> {
    let old = kept.replace(Before(of, dispatch, view))?;
    (!reset && old.0 == of && old.1.checked_add(1) == Some(dispatch)).then_some(old.2)
}

/// The rows of `old_right`, `old_up` and `old_forward`. The two positions are subtracted first: in the
/// world they are thousands of metres, and a step between frames is millimetres.
fn relative(now: &View, old: &View) -> [[f32; 4]; 3] {
    std::array::from_fn(|i| {
        std::array::from_fn(|j| {
            let of = |k: usize| if j == 3 { now.to_world[3][k] - old.to_world[3][k] } else { now.to_world[j][k] };
            (0..3).map(|k| old.to_world[i][k] * of(k)).sum::<f64>() as f32
        })
    })
}

fn vector_format(desc: &D3D12_RESOURCE_DESC, size: [u32; 2]) -> Option<DXGI_FORMAT> {
    let readable = desc.Dimension == D3D12_RESOURCE_DIMENSION_TEXTURE2D
        && desc.DepthOrArraySize == 1
        && desc.SampleDesc.Count == 1
        && (desc.Flags & D3D12_RESOURCE_FLAG_DENY_SHADER_RESOURCE) == D3D12_RESOURCE_FLAG_NONE
        && desc.Width >= u64::from(size[0])
        && desc.Height >= size[1];
    match desc.Format {
        DXGI_FORMAT_R16G16_TYPELESS | DXGI_FORMAT_R16G16_FLOAT if readable => Some(DXGI_FORMAT_R16G16_FLOAT),
        DXGI_FORMAT_R32G32_TYPELESS | DXGI_FORMAT_R32G32_FLOAT if readable => Some(DXGI_FORMAT_R32G32_FLOAT),
        _ => None,
    }
}

/// Records the pass for a `size` scene into `outputs.motion`, behind the decode of the other guides. Leaves the
/// list's heaps, root signature and pipeline changed, as that does. Whether there is such a guide this frame.
pub(crate) fn record(
    list: &HostList,
    inputs: Inputs<'_>,
    size: [u32; 2],
    outputs: &Outputs,
    depth: Option<(&ID3D12Resource, DXGI_FORMAT)>,
    hit: Option<&Snapshot>,
    water: Option<&crate::rrwater::Water>,
) -> bool {
    if !wanted() {
        return false;
    }
    let old = {
        let mut kept = BEFORE.lock().unwrap_or_else(|e| e.into_inner());
        before(&mut kept, inputs.of, inputs.dispatch, inputs.reset, inputs.view)
    };
    let wet_hit = water.and_then(|w| crate::rrhit::newest_of(Rays::Water, w.frame));
    let (Some(Some(pass)), Some(depth), Some(host)) = (MADE.get(), depth, crate::host::host()) else { return false };
    if hit.is_none() && wet_hit.is_none() {
        return false;
    }
    // SAFETY: a live texture's description.
    let Some(vectors) = vector_format(&unsafe { inputs.vectors.GetDesc() }, size) else { return false };
    let Ok(heap) = heap(&host.device) else { return false };
    let mut words = [0u32; WORDS];
    words[..2].copy_from_slice(&size);
    words[2] = u32::from(hit.is_some())
        | u32::from(wet_hit.is_some()) << 1
        | u32::from(water.is_some()) << 2
        | u32::from(old.is_some()) << 3;
    words[4..6].copy_from_slice(&hit.map_or([0; 2], |h| h.size));
    words[6..8].copy_from_slice(&wet_hit.as_ref().map_or([0; 2], |h| h.size));
    if let Some(old) = &old {
        let now = &inputs.view.to_clip;
        let floats = [
            inputs.scale.map(|s| if s == 0.0 { 1.0 } else { s }),
            [now[2][2] as f32, now[3][2] as f32],
            [now[0][0] as f32, now[1][1] as f32],
            [old.to_clip[0][0] as f32, old.to_clip[1][1] as f32],
        ];
        let rows = relative(&inputs.view, old);
        for (word, value) in words[8..].iter_mut().zip(floats.as_flattened().iter().chain(rows.as_flattened())) {
            *word = value.to_bits();
        }
    }
    let kept = water.map(|w| &w.kept);
    let read = [
        (Some(&outputs.normal_roughness), DXGI_FORMAT_R16G16B16A16_FLOAT),
        (Some(depth.0), depth.1),
        (Some(inputs.vectors), vectors),
        (hit.map(|h| &h.texture), DXGI_FORMAT_R16G16B16A16_FLOAT),
        (kept.map(|k| &k.surface), crate::rrwater::SURFACE),
        (kept.map(|k| &k.depth), crate::rrwater::DEPTH),
        (wet_hit.as_ref().map(|h| &h.texture), DXGI_FORMAT_R16G16_FLOAT),
    ];
    let l = &list.list;
    // SAFETY: an open list; views of live textures (null ones read zero) in a heap no frame in flight reads;
    // the output goes from its rest to unordered access and back around the dispatch.
    unsafe {
        let step = host.device.GetDescriptorHandleIncrementSize(D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV) as usize;
        let start = heap.GetCPUDescriptorHandleForHeapStart().ptr;
        let at = |i: usize| D3D12_CPU_DESCRIPTOR_HANDLE { ptr: start + i * step };
        for (i, (texture, format)) in read.into_iter().enumerate() {
            let desc = D3D12_SHADER_RESOURCE_VIEW_DESC {
                Format: format,
                ViewDimension: D3D12_SRV_DIMENSION_TEXTURE2D,
                Shader4ComponentMapping: D3D12_DEFAULT_SHADER_4_COMPONENT_MAPPING,
                Anonymous: D3D12_SHADER_RESOURCE_VIEW_DESC_0 {
                    Texture2D: D3D12_TEX2D_SRV { MipLevels: 1, ..Default::default() },
                },
            };
            host.device.CreateShaderResourceView(texture, Some(&desc), at(i));
        }
        let desc = D3D12_UNORDERED_ACCESS_VIEW_DESC {
            Format: DXGI_FORMAT_R16G16_FLOAT,
            ViewDimension: D3D12_UAV_DIMENSION_TEXTURE2D,
            Anonymous: D3D12_UNORDERED_ACCESS_VIEW_DESC_0 { Texture2D: D3D12_TEX2D_UAV::default() },
        };
        host.device.CreateUnorderedAccessView(&outputs.motion, None::<&ID3D12Resource>, Some(&desc), at(7));
        let rest = crate::rrdecode::READ;
        let uav = D3D12_RESOURCE_STATE_UNORDERED_ACCESS;
        l.ResourceBarrier(&[crate::host::transition(&outputs.motion, rest, uav)]);
        l.SetDescriptorHeaps(&[Some(heap.clone())]);
        l.SetComputeRootSignature(&pass.root);
        l.SetPipelineState(&pass.pso);
        l.SetComputeRoot32BitConstants(0, WORDS as u32, words.as_ptr().cast(), 0);
        l.SetComputeRootDescriptorTable(1, heap.GetGPUDescriptorHandleForHeapStart());
        l.Dispatch(size[0].div_ceil(GROUP), size[1].div_ceil(GROUP), 1);
        l.ResourceBarrier(&[crate::host::transition(&outputs.motion, uav, rest)]);
    }
    list.keep(inputs.vectors);
    said(hit.is_some(), water.is_some(), wet_hit.is_some());
    if let Some(h) = wet_hit {
        list.keep(&h.texture);
        list.hold(Box::new(h.lease));
    }
    true
}

/// Once for each mix of sources, so that a run's log tells what the guide was made from.
fn said(scene: bool, water: bool, water_rays: bool) {
    static SAID: AtomicUsize = AtomicUsize::new(0);
    let bit = 1 << (usize::from(scene) | usize::from(water) << 1 | usize::from(water_rays) << 2);
    if SAID.fetch_or(bit, Relaxed) & bit == 0 {
        tracing::info!(
            scene,
            water,
            water_rays,
            "DLSS Ray Reconstruction: the reflections' own motion joins the guides (LARP_RR_SPECULAR_MOTION)"
        );
    }
}

fn heap(device: &ID3D12Device) -> windows::core::Result<ID3D12DescriptorHeap> {
    struct Heaps(Vec<ID3D12DescriptorHeap>);
    // SAFETY: D3D12 objects are free-threaded.
    unsafe impl Send for Heaps {}
    static MADE: Mutex<Heaps> = Mutex::new(Heaps(Vec::new()));
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let mut heaps = MADE.lock().unwrap_or_else(|e| e.into_inner());
    while heaps.0.len() < HEAPS {
        // SAFETY: plain creation.
        heaps.0.push(unsafe {
            device.CreateDescriptorHeap(&D3D12_DESCRIPTOR_HEAP_DESC {
                Type: D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV,
                NumDescriptors: VIEWS,
                Flags: D3D12_DESCRIPTOR_HEAP_FLAG_SHADER_VISIBLE,
                NodeMask: 0,
            })
        }?);
    }
    Ok(heaps.0[NEXT.fetch_add(1, Relaxed) % HEAPS].clone())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_motion_shader_compiles() {
        if let Err(e) = crate::host::compile(SOURCE, s!("larp_rr_motion"), s!("cs_5_1")) {
            panic!("{e}");
        }
    }

    /// A camera at `x` far out in the world, turned by `yaw` to the right.
    fn eye(x: f64, yaw: f64) -> View {
        let (s, c) = yaw.sin_cos();
        let to_world = [[c, 0., -s, 0.], [0., 1., 0., 0.], [s, 0., c, 0.], [5000. + x, 30., -8000., 1.]];
        let none = [[0.; 4]; 4];
        View { to_world, from_world: none, to_clip: none, from_clip: none, near: 0.1, far: 1e4, fov: 1., aspect: 1. }
    }

    /// How far the middle pixel of a picture 200 wide moved, for a mirror 2 m ahead and a ray that went on `travel`.
    fn shift(now: f64, yaw: f64, travel: f32) -> f32 {
        let k = if travel == 65504. { 0. } else { 1. / (2. + travel) };
        let [x, _, z] = relative(&eye(now, yaw), &eye(0., 0.)).map(|row| row[2] + row[3] * k);
        100. * x / z
    }

    #[test]
    fn a_mirrored_point_moves_as_one_behind_the_mirror() {
        assert_eq!(shift(0., 0., 3.), 0.);
        assert!((shift(1., 0., 0.) - 50.).abs() < 1e-4);
        assert!((shift(1., 0., 3.) - 20.).abs() < 1e-4);
        // The sky does not move with a step, and a turn moves everything alike.
        assert_eq!(shift(1., 0., 65504.), 0.);
        for travel in [0., 10., 65504.] {
            assert!((shift(0., std::f64::consts::FRAC_PI_4, travel) - 100.).abs() < 0.001);
        }
        // A millimetre, thousands of metres from the origin.
        assert!((shift(0.001, 0., 0.) - 0.05).abs() < 1e-4);
    }

    #[test]
    fn a_camera_counts_only_for_the_next_dispatch_of_its_context() {
        let mut kept = None;
        let mut seen = |of, dispatch, reset| before(&mut kept, of, dispatch, reset, eye(0., 0.)).is_some();
        assert!(!seen(1, 4, false));
        assert!(seen(1, 5, false));
        assert!(!seen(1, 7, false), "one was left out");
        assert!(!seen(1, 8, true), "a cut");
        assert!(seen(1, 9, false));
        assert!(!seen(2, 10, false), "another context's");
    }
}
