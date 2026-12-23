//! The water's surface for DLSS Ray Reconstruction's guides (`crate::rrdecode`). The title draws water
//! after its G-buffer, so without this a pixel of water has the ground below in the guides, or nothing,
//! and keeps the noise of its reflections: at night, city lights on water flicker.
//!
//! The title's textures are read right after the dispatch that reads them itself, its water ray prepass:
//! later in the frame their memory may be another texture's and their layout one no shader can read. What
//! it read is kept in a ring of textures of ours ([`crate::rrhit::RingState`]), for the decode of the same
//! frame, which takes it once: one of a frame without water finds none. Only water of the
//! size of the view that is upscaled is kept, and none of a frame in which two such views have water. The
//! title prepares water at most once a frame, and only with water in view.
//!
//! From VODKA v0.9.0 (`rr/water.rs`), which had the idea from larp-more-better's water guide.

use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering::Relaxed};
use std::sync::{Arc, Mutex, OnceLock};

use windows::Win32::Graphics::Direct3D12::*;
use windows::Win32::Graphics::Dxgi::Common::*;
use windows::core::s;

use crate::host::HostList;
use crate::object::This;
use crate::rrhit::{AcquireStep, Acquired, REST, RING, RingState};

/// The title's water ray prepass, without and with screen-space hits.
const PREPASS: [&str; 2] = ["049459e0c78e0d50", "11276d0c8bbe180a"];
/// Its surface (normal and roughness, packed as the G-buffer's normals but for the order) and its
/// depth: in the second root table, dwords in.
pub(crate) const VIEWS: (usize, [u64; 2]) = (1, [72, 24]);

pub(crate) const SURFACE: DXGI_FORMAT = DXGI_FORMAT_R8G8B8A8_UNORM;
pub(crate) const DEPTH: DXGI_FORMAT = DXGI_FORMAT_R32_FLOAT;

/// A side of the square of pixels a thread group copies.
const GROUP: u32 = 8;
/// Descriptor heaps in turn, one per copy.
const HEAPS: usize = 16;

const SOURCE: &str = r#"
cbuffer Constants : register(b0) { uint width; uint height; };
Texture2D<float4> surface_in : register(t0);
Texture2D<float> depth_in : register(t1);
RWTexture2D<unorm float4> surface_out : register(u0);
RWTexture2D<float> depth_out : register(u1);

[RootSignature("RootConstants(num32BitConstants=2, b0), DescriptorTable(SRV(t0, numDescriptors=2), UAV(u0, numDescriptors=2))")]
[numthreads(8, 8, 1)]
void larp_rr_water(uint3 id : SV_DispatchThreadID)
{
    if (id.x < width && id.y < height)
    {
        surface_out[id.xy] = surface_in[id.xy];
        depth_out[id.xy] = depth_in[id.xy];
    }
}
"#;

#[derive(Clone)]
pub(crate) struct Kept {
    pub(crate) surface: ID3D12Resource,
    pub(crate) depth: ID3D12Resource,
}
// SAFETY: D3D12 objects are free-threaded.
unsafe impl Send for Kept {}
// SAFETY: as above.
unsafe impl Send for RingState<Kept> {}

/// This frame's water, for one decode: the lease keeps it from being written again until the list
/// that reads it has run.
pub(crate) struct Water {
    pub(crate) kept: Kept,
    pub(crate) lease: Arc<()>,
    /// The title's frame it is of.
    pub(crate) frame: u64,
}

static RINGS: Mutex<RingState<Kept>> = Mutex::new(RingState::new());
/// The frame (plus one) of the water no decode has taken yet; 0: none is waiting.
static WAITING: AtomicU64 = AtomicU64::new(0);

/// Water kept in frame `frame`: whether the one before is still waiting in the same frame, and so is
/// of another view.
fn second_view(waiting: &AtomicU64, frame: u64) -> bool {
    waiting.swap(frame + 1, Relaxed) == frame + 1
}

/// The frame of the water a decode in frame `now` takes, once: that of its own frame, or of the one
/// before if the frame counter moved between the two (it does so apart from what is recorded).
fn taken_by(waiting: &AtomicU64, now: u64) -> Option<u64> {
    let frame = waiting.swap(0, Relaxed).checked_sub(1)?;
    (now.wrapping_sub(frame) <= 1).then_some(frame)
}

pub(crate) fn is_prepass(hash: &str) -> bool {
    PREPASS.contains(&hash)
}

/// Where the prepass writes the water's rays, which come back with the distance they went: in the
/// second root table, dwords in.
pub(crate) const RAYS: (usize, u64) = (1, 120);
/// The title's temporal filters of the water's reflections.
const RESOLVES: [&str; 2] = ["9a33a94e28209a2f", "441c0b3940ddfa2d"];

pub(crate) fn is_resolve(hash: &str) -> bool {
    RESOLVES.contains(&hash)
}

/// The texture the prepass last wrote rays to, and in what frame.
static RAYS_IN: Mutex<Option<(u64, usize)>> = Mutex::new(None);

pub(crate) fn note_rays(texture: Option<usize>) {
    *RAYS_IN.lock().unwrap_or_else(|e| e.into_inner()) = texture.map(|t| (crate::frame::current(), t));
}

/// The frame the rays in `texture` are of, if it has the water's of now.
pub(crate) fn rays_in(texture: usize) -> Option<u64> {
    let (frame, noted) = (*RAYS_IN.lock().unwrap_or_else(|e| e.into_inner()))?;
    (noted == texture && crate::frame::current().wrapping_sub(frame) <= 1).then_some(frame)
}

/// `LARP_RR_WATER=0` leaves the water out of the guides.
pub(crate) fn wanted() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| !matches!(std::env::var("LARP_RR_WATER").as_deref().map(str::trim), Ok("0" | "off")))
}

static MADE: OnceLock<Option<crate::rrdecode::Pass>> = OnceLock::new();

/// Makes the pass; asked on a thread of the decode pass's making.
pub(crate) fn make() {
    MADE.get_or_init(|| match crate::rrdecode::make_pass(SOURCE, s!("larp_rr_water")) {
        Ok(pass) => Some(pass),
        Err(e) => {
            tracing::warn!(error = %e, "DLSS Ray Reconstruction: no pass for the water's surface (left out of the guides)");
            None
        }
    });
}

fn said_once(why: &str) {
    static SAID: AtomicBool = AtomicBool::new(false);
    if !SAID.swap(true, Relaxed) {
        tracing::info!("DLSS Ray Reconstruction: a view's water is left out of the guides: {why} (said once)");
    }
}

fn texture(device: &ID3D12Device, size: [u32; 2], format: DXGI_FORMAT) -> Option<ID3D12Resource> {
    let desc = D3D12_RESOURCE_DESC {
        Dimension: D3D12_RESOURCE_DIMENSION_TEXTURE2D,
        Width: u64::from(size[0]),
        Height: size[1],
        DepthOrArraySize: 1,
        MipLevels: 1,
        Format: format,
        SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
        Flags: D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS,
        ..Default::default()
    };
    let heap = D3D12_HEAP_PROPERTIES { Type: D3D12_HEAP_TYPE_DEFAULT, ..Default::default() };
    let mut made: Option<ID3D12Resource> = None;
    // SAFETY: plain creation into our own out value.
    unsafe { device.CreateCommittedResource(&heap, D3D12_HEAP_FLAG_NONE, &desc, REST, None, &mut made) }.ok()?;
    let made = made?;
    crate::hostmem::committed(crate::hostmem::Pool::Sharpen, &heap, &made);
    Some(made)
}

/// The size of the prepass' surface and depth, and the format to read the depth with.
fn readable(surface: &D3D12_RESOURCE_DESC, depth: &D3D12_RESOURCE_DESC) -> Option<([u32; 2], DXGI_FORMAT)> {
    let plain = |d: &D3D12_RESOURCE_DESC| {
        d.Dimension == D3D12_RESOURCE_DIMENSION_TEXTURE2D
            && d.DepthOrArraySize == 1
            && d.SampleDesc.Count == 1
            && (d.Flags & D3D12_RESOURCE_FLAG_DENY_SHADER_RESOURCE) == D3D12_RESOURCE_FLAG_NONE
    };
    let colour = matches!(surface.Format, DXGI_FORMAT_R8G8B8A8_TYPELESS | DXGI_FORMAT_R8G8B8A8_UNORM);
    let same = (surface.Width, surface.Height) == (depth.Width, depth.Height);
    let size = [u32::try_from(surface.Width).ok()?, surface.Height];
    (plain(surface) && plain(depth) && colour && same)
        .then(|| crate::rrdecode::depth_view_format(depth.Format))
        .flatten()
        .map(|format| (size, format))
}

/// Right after the title's water ray prepass was recorded into `list` with these title textures bound:
/// records the copy of what it read. Whether it did, and so left the list in a state of its own.
pub(crate) fn keep(list: &HostList, [surface, depth]: [usize; 2]) -> bool {
    match record(list, surface as This, depth as This) {
        Ok(recorded) => recorded,
        Err(why) => {
            said_once(&why);
            false
        }
    }
}

fn record(list: &HostList, surface: This, depth: This) -> Result<bool, String> {
    let Some(Some(pass)) = MADE.get() else { return Ok(false) };
    // The decode runs on the graphics queue: a write from another could meet its read.
    // SAFETY: a plain query of an open list.
    if unsafe { list.list.GetType() } != D3D12_COMMAND_LIST_TYPE_DIRECT {
        return Err("its rays are prepared on the compute queue".to_owned());
    }
    let host = crate::host::host().ok_or("no host device")?;
    let read = |this: This| {
        if crate::resource::alias_of(this).is_some() {
            return Err("one of its textures is another's memory");
        }
        let copy = crate::resource::host_copy(this).ok_or("one of its textures has no host copy")?;
        let texture = crate::resource::host_resource(this).ok_or("one of its textures has no host copy")?;
        // The title's own dispatch has just read it.
        match list.layout_of_now(&copy, 0) {
            Some(layout) if crate::barriers::holds(layout, crate::barriers::ACCESS_SHADER_RESOURCE) => Ok((copy, texture)),
            _ => Err("one of its textures is in a layout no shader reads"),
        }
    };
    let (surface, depth) = (read(surface)?, read(depth)?);
    // SAFETY: live D3D12 resources, both of them.
    let descs = unsafe { [surface.1.GetDesc(), depth.1.GetDesc()] };
    let (size, depth_format) = readable(&descs[0], &descs[1]).ok_or_else(|| {
        let [s, d] = &descs;
        format!("its surface is {}x{} format {}, its depth {}x{} format {}", s.Width, s.Height, s.Format.0, d.Width, d.Height, d.Format.0)
    })?;
    if crate::dlss::live_sizes().is_none_or(|(render, _)| render != size) {
        return Ok(false);
    }
    let frame = crate::frame::current();
    if second_view(&WAITING, frame) {
        RINGS.lock().unwrap_or_else(|e| e.into_inner()).invalidate_for_frame(frame);
        return Err("two views of its size have water in one frame".to_owned());
    }
    let step = RINGS.lock().unwrap_or_else(|e| e.into_inner()).try_acquire_existing(size, frame);
    let (acquired, unused) = match step {
        AcquireStep::Ready(acquired) => (Some(acquired), Vec::new()),
        AcquireStep::BusyOrStale => (None, Vec::new()),
        AcquireStep::NeedAlloc { generation } => {
            // Made outside the lock.
            let make = |_| Some(Kept { surface: texture(&host.device, size, SURFACE)?, depth: texture(&host.device, size, DEPTH)? });
            let made: Vec<Kept> = (0..RING).map(make).collect::<Option<_>>().ok_or("no texture to keep it in")?;
            RINGS.lock().unwrap_or_else(|e| e.into_inner()).install_and_acquire(size, frame, generation, made)
        }
    };
    drop(unused);
    let Some(Acquired { generation, seq, index, texture: kept, lease, retired }) = acquired else {
        return Ok(false);
    };
    for old in &retired {
        list.keep(&old.surface);
        list.keep(&old.depth);
    }
    list.hold(Box::new(lease));
    let heap = heap(&host.device).map_err(|e| format!("no descriptor heap: {e}"))?;
    let ours = [&kept.surface, &kept.depth];
    let l = &list.list;
    // SAFETY: an open list; views of live textures in a heap no frame in flight reads (taken in turn);
    // ours go from their rest to unordered access and back around the dispatch.
    unsafe {
        let step = host.device.GetDescriptorHandleIncrementSize(D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV) as usize;
        let start = heap.GetCPUDescriptorHandleForHeapStart().ptr;
        let at = |i: usize| D3D12_CPU_DESCRIPTOR_HANDLE { ptr: start + i * step };
        for (i, (from, format)) in [(surface.1, SURFACE), (depth.1, depth_format)].into_iter().enumerate() {
            let desc = D3D12_SHADER_RESOURCE_VIEW_DESC {
                Format: format,
                ViewDimension: D3D12_SRV_DIMENSION_TEXTURE2D,
                Shader4ComponentMapping: D3D12_DEFAULT_SHADER_4_COMPONENT_MAPPING,
                Anonymous: D3D12_SHADER_RESOURCE_VIEW_DESC_0 { Texture2D: D3D12_TEX2D_SRV { MipLevels: 1, ..Default::default() } },
            };
            host.device.CreateShaderResourceView(from, Some(&desc), at(i));
        }
        for (i, (to, format)) in ours.into_iter().zip([SURFACE, DEPTH]).enumerate() {
            let desc = D3D12_UNORDERED_ACCESS_VIEW_DESC {
                Format: format,
                ViewDimension: D3D12_UAV_DIMENSION_TEXTURE2D,
                Anonymous: D3D12_UNORDERED_ACCESS_VIEW_DESC_0 { Texture2D: D3D12_TEX2D_UAV::default() },
            };
            host.device.CreateUnorderedAccessView(to, None::<&ID3D12Resource>, Some(&desc), at(2 + i));
        }
        let uav = D3D12_RESOURCE_STATE_UNORDERED_ACCESS;
        l.ResourceBarrier(&ours.map(|t| crate::host::transition(t, REST, uav)));
        l.SetDescriptorHeaps(&[Some(heap.clone())]);
        l.SetComputeRootSignature(&pass.root);
        l.SetPipelineState(&pass.pso);
        l.SetComputeRoot32BitConstants(0, 2, size.as_ptr().cast(), 0);
        l.SetComputeRootDescriptorTable(1, heap.GetGPUDescriptorHandleForHeapStart());
        l.Dispatch(size[0].div_ceil(GROUP), size[1].div_ceil(GROUP), 1);
        l.ResourceBarrier(&ours.map(|t| crate::host::transition(t, uav, REST)));
    }
    for texture in ours {
        list.keep(texture);
    }
    list.hold(Box::new((surface.0, depth.0)));
    RINGS.lock().unwrap_or_else(|e| e.into_inner()).publish(generation, seq, index, frame);
    static SAID: AtomicBool = AtomicBool::new(false);
    if !SAID.swap(true, Relaxed) {
        tracing::info!(?size, "DLSS Ray Reconstruction: the water's surface joins the guides (LARP_RR_WATER)");
    }
    Ok(true)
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
                NumDescriptors: 4,
                Flags: D3D12_DESCRIPTOR_HEAP_FLAG_SHADER_VISIBLE,
                NodeMask: 0,
            })
        }?);
    }
    Ok(heaps.0[NEXT.fetch_add(1, Relaxed) % HEAPS].clone())
}

/// This frame's water for a view of `size`, if the title prepared any.
pub(crate) fn newest(size: [u32; 2]) -> Option<Water> {
    if !wanted() {
        return None;
    }
    let frame = taken_by(&WAITING, crate::frame::current())?;
    let rings = RINGS.lock().unwrap_or_else(|e| e.into_inner());
    let (kept, _, lease) = rings.newest_for_frame(frame).filter(|(_, kept, _)| *kept == size)?;
    Some(Water { kept, lease, frame })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_water_shader_compiles() {
        if let Err(e) = crate::host::compile(SOURCE, s!("larp_rr_water"), s!("cs_5_1")) {
            panic!("{e}");
        }
    }

    #[test]
    fn water_is_read_only_in_shapes_the_pass_knows() {
        let desc = |format: i32, size: [u32; 2]| D3D12_RESOURCE_DESC {
            Dimension: D3D12_RESOURCE_DIMENSION_TEXTURE2D,
            Width: u64::from(size[0]),
            Height: size[1],
            DepthOrArraySize: 1,
            MipLevels: 1,
            Format: DXGI_FORMAT(format),
            SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
            ..Default::default()
        };
        let size = [2224, 1248];
        // As the title makes them.
        assert_eq!(readable(&desc(28, size), &desc(39, size)), Some((size, DXGI_FORMAT_R32_FLOAT)));
        assert_eq!(readable(&desc(27, size), &desc(19, size)), Some((size, DXGI_FORMAT_R32_FLOAT_X8X24_TYPELESS)));
        // Another size of either, or a surface that is no packed colour.
        assert_eq!(readable(&desc(28, size), &desc(39, [1112, 624])), None);
        assert_eq!(readable(&desc(10, size), &desc(39, size)), None);
        for bad in [
            D3D12_RESOURCE_DESC { DepthOrArraySize: 2, ..desc(39, size) },
            D3D12_RESOURCE_DESC { SampleDesc: DXGI_SAMPLE_DESC { Count: 4, Quality: 0 }, ..desc(39, size) },
            D3D12_RESOURCE_DESC { Flags: D3D12_RESOURCE_FLAG_DENY_SHADER_RESOURCE, ..desc(39, size) },
        ] {
            assert_eq!(readable(&desc(28, size), &bad), None);
        }
    }

    #[test]
    fn a_decode_takes_the_water_waiting_for_it_once() {
        let waiting = AtomicU64::new(0);
        assert_eq!(taken_by(&waiting, 0), None);
        for frame in 5..9 {
            assert!(!second_view(&waiting, frame));
            // The counter may have moved on by the decode.
            assert_eq!(taken_by(&waiting, frame + frame % 2), Some(frame));
            assert_eq!(taken_by(&waiting, frame + 1), None, "a frame without water has none");
        }
        // Left over from a frame that was not upscaled: too old, and not a second view later.
        assert!(!second_view(&waiting, 20));
        assert!(!second_view(&waiting, 21));
        assert_eq!(taken_by(&waiting, 23), None);
        // Two in one frame.
        assert!(!second_view(&waiting, 30));
        assert!(second_view(&waiting, 30));
    }

    #[test]
    fn rays_are_known_by_their_texture_and_frame() {
        assert!(RESOLVES.iter().all(|h| is_resolve(h) && !is_prepass(h)));
        note_rays(Some(7));
        assert!(rays_in(7).is_some() && rays_in(8).is_none());
        note_rays(None);
        assert_eq!(rays_in(7), None);
    }

    #[test]
    fn only_the_water_prepasses_are_told() {
        assert!(PREPASS.iter().all(|h| is_prepass(h)));
        assert!(!is_prepass(crate::rrhit::RESOLVE) && !is_prepass("049459e0"));
    }
}
