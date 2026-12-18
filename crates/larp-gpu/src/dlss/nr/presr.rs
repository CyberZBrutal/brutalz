//! brutalz: DLSS 5 neural rendering before the upscaler ("Pre-SR"). In place of the present's pass (`super::present`, on the
//! finished picture), the model runs at the title's DLSS Super Resolution
//! dispatch, on the scene at its render size, before it is upscaled: the
//! upscaler takes a copy of the title's colour with the model's change laid
//! on it (`presr.hlsl`), and makes the output picture from that.
//!
//! All on the title's list, before the upscaler's evaluation: the scene's
//! exposure is measured (the colour there is linear HDR light before the
//! title's tone mapping), the proxy is made from it, the model is evaluated
//! with the upscaler's own depth and motion vectors, and the resolve writes
//! the copy. The list holds everything it names until it has run.
//!
//! Not with Ray Reconstruction (its dispatch takes the title's colour as it
//! is) nor with FSR or XeSS.

use super::*;
use crate::host::HostList;
use std::ffi::c_void;

const PRESR_SHADER: &str = include_str!("presr.hlsl");

/// The copy the upscaler takes: linear HDR light, any card stores it.
const COPY_FORMAT: DXGI_FORMAT = windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT_R16G16B16A16_FLOAT;
/// The exposure, 1x1: e, the scene's mean, this frame's wanted e.
const EXPOSURE_FORMAT: DXGI_FORMAT = windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT_R32G32B32A32_FLOAT;

/// Rest states between the title's lists.
const READ: D3D12_RESOURCE_STATES = D3D12_RESOURCE_STATE_NON_PIXEL_SHADER_RESOURCE;
const WRITE: D3D12_RESOURCE_STATES = D3D12_RESOURCE_STATE_UNORDERED_ACCESS;

/// Views a dispatch takes: four read, one written.
const VIEWS_PER_DISPATCH: u32 = 5;
/// A frame's dispatches: the measure, then an encode and a resolve for
/// each pass.
const VIEWS_PER_FRAME: u32 = VIEWS_PER_DISPATCH * (1 + 2 * MAX_PASSES);
/// Frames whose views are kept before they are written again: more than
/// the title ever has in flight.
const VIEW_RING: u32 = 64;

/// `neural_rendering_mode`: 0 final, 1 pre-sr (the default), 2 pre-post hybrid.
static MODE: AtomicU32 = AtomicU32::new(PRE_SR);
const PRE_SR: u32 = 1;
static PRE_GIVEN_UP: OnceLock<String> = OnceLock::new();
static PRE_EVALUATED: AtomicU64 = AtomicU64::new(0);

/// `neural_rendering_mode`: 0 on the finished picture, 1 before the
/// upscaler, 2 both (Pre Post NR Hybrid: the passes before the upscaler,
/// then one more on the finished picture). Pre-SR unless asked.
pub fn ask_mode(mode: Option<f64>) {
    let mode = mode.filter(|v| v.is_finite()).map_or(PRE_SR, |v| v.round().clamp(0.0, 2.0) as u32);
    MODE.store(mode, Relaxed);
}

/// Whether Pre-SR can run: DLSS Super Resolution is the upscaler (not Ray
/// Reconstruction, FSR or XeSS) and Pre-SR has not failed in this run.
fn pre_sr_can() -> bool {
    crate::dlss::effective_upscaler() == crate::dlss::DLSS && PRE_GIVEN_UP.get().is_none()
}

/// What runs for what is asked: Pre-SR where it can, else Final, so the
/// default leaves no one without DLSS 5.
fn mode_for(asked: u32, can: impl FnOnce() -> bool) -> u32 {
    if asked == PRE_SR && !can() { 0 } else { asked }
}

fn mode() -> u32 {
    mode_for(MODE.load(Relaxed), pre_sr_can)
}

/// Pre-SR is asked and Final runs in its place: said after Final's status.
pub(super) fn fallback_note() -> &'static str {
    if MODE.load(Relaxed) != PRE_SR || pre_sr_can() {
        ""
    } else if PRE_GIVEN_UP.get().is_some() {
        " As Final: Pre-SR failed (see the log)."
    } else {
        " As Final: Pre-SR needs DLSS without Ray Reconstruction."
    }
}

/// DLSS 5 is to run before the upscaler (Pre-SR or the hybrid).
pub fn pre_sr_asked() -> bool {
    mode() >= 1
}

/// DLSS 5 is to run on the finished picture (Final, the hybrid, or Pre-SR
/// where it cannot run).
pub fn final_asked() -> bool {
    mode() != 1
}

/// Both: the Pre Post NR Hybrid.
pub fn hybrid_asked() -> bool {
    MODE.load(Relaxed) == 2
}

/// For F10, while Pre-SR is asked.
pub(super) fn status(applied: f32) -> String {
    if let Some(why) = PRE_GIVEN_UP.get() {
        return failure_status(&format!("Pre-SR: {why}"));
    }
    if applied == 0.0 {
        return "Pre-SR: waiting for DLSS Super Resolution (not with Ray Reconstruction, FSR or XeSS).".into();
    }
    let after = if hybrid_asked() { ", then one pass at the output size" } else { "" };
    format!("Pre-SR active at {} of the render size{}{after}.", scale_name(applied), passes_name(passes()))
}

/// What the upscaler's dispatch hands Pre-SR: the title's resources, as
/// its host copies, in the states the upscaler reads them in.
pub(crate) struct PreSrInputs<'a> {
    pub(crate) color: &'a ID3D12Resource,
    pub(crate) depth: &'a ID3D12Resource,
    pub(crate) vectors: &'a ID3D12Resource,
    pub(crate) render: [u32; 2],
    pub(crate) vectors_size: [u32; 2],
    pub(crate) vectors_scale: [f32; 2],
    pub(crate) depth_inverted: bool,
    pub(crate) reset: bool,
}

/// A pass's textures, each at rest in the state named.
#[derive(Clone)]
struct PreLink {
    /// READ.
    proxy: ID3D12Resource,
    /// WRITE.
    model: ID3D12Resource,
    /// READ: what the next pass is shown; the last pass's, what the
    /// upscaler takes.
    copy: ID3D12Resource,
}

/// Our textures, each at rest in the state named.
#[derive(Clone)]
struct Textures {
    /// Each pass's, in order.
    links: Vec<PreLink>,
    /// READ, written in turn.
    exposure: [ID3D12Resource; 2],
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct Made {
    render: [u32; 2],
    work: [u32; 2],
    copy: [u32; 2],
    passes: u32,
}

struct PrePass {
    root: ID3D12RootSignature,
    pipeline: ID3D12PipelineState,
    views: ID3D12DescriptorHeap,
    cpu: usize,
    gpu: u64,
    step: u32,
}

/// The shader's constants, as its `Params`.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
struct PreConstants {
    mode: u32,
    reset: u32,
    src: [u32; 2],
    work: [u32; 2],
    strength: f32,
    max_ratio: f32,
}

const PRE_CONSTANT_WORDS: u32 = (size_of::<PreConstants>() / 4) as u32;

impl PrePass {
    fn new(device: &ID3D12Device) -> Result<PrePass, String> {
        let ranges = [
            D3D12_DESCRIPTOR_RANGE {
                RangeType: D3D12_DESCRIPTOR_RANGE_TYPE_SRV,
                NumDescriptors: 4,
                BaseShaderRegister: 0,
                RegisterSpace: 0,
                OffsetInDescriptorsFromTableStart: 0,
            },
            D3D12_DESCRIPTOR_RANGE {
                RangeType: D3D12_DESCRIPTOR_RANGE_TYPE_UAV,
                NumDescriptors: 1,
                BaseShaderRegister: 0,
                RegisterSpace: 0,
                OffsetInDescriptorsFromTableStart: 4,
            },
        ];
        let params = [
            D3D12_ROOT_PARAMETER {
                ParameterType: D3D12_ROOT_PARAMETER_TYPE_32BIT_CONSTANTS,
                Anonymous: D3D12_ROOT_PARAMETER_0 {
                    Constants: D3D12_ROOT_CONSTANTS {
                        ShaderRegister: 0,
                        RegisterSpace: 0,
                        Num32BitValues: PRE_CONSTANT_WORDS,
                    },
                },
                ShaderVisibility: D3D12_SHADER_VISIBILITY_ALL,
            },
            D3D12_ROOT_PARAMETER {
                ParameterType: D3D12_ROOT_PARAMETER_TYPE_DESCRIPTOR_TABLE,
                Anonymous: D3D12_ROOT_PARAMETER_0 {
                    DescriptorTable: D3D12_ROOT_DESCRIPTOR_TABLE {
                        NumDescriptorRanges: ranges.len() as u32,
                        pDescriptorRanges: ranges.as_ptr(),
                    },
                },
                ShaderVisibility: D3D12_SHADER_VISIBILITY_ALL,
            },
        ];
        let sampler = D3D12_STATIC_SAMPLER_DESC {
            Filter: D3D12_FILTER_MIN_MAG_MIP_LINEAR,
            AddressU: D3D12_TEXTURE_ADDRESS_MODE_CLAMP,
            AddressV: D3D12_TEXTURE_ADDRESS_MODE_CLAMP,
            AddressW: D3D12_TEXTURE_ADDRESS_MODE_CLAMP,
            MaxLOD: f32::MAX,
            ShaderRegister: 0,
            RegisterSpace: 0,
            ShaderVisibility: D3D12_SHADER_VISIBILITY_ALL,
            ..Default::default()
        };
        let desc = D3D12_ROOT_SIGNATURE_DESC {
            NumParameters: params.len() as u32,
            pParameters: params.as_ptr(),
            NumStaticSamplers: 1,
            pStaticSamplers: &sampler,
            Flags: D3D12_ROOT_SIGNATURE_FLAG_NONE,
        };
        let code = crate::host::compile(PRESR_SHADER, windows::core::s!("main"), windows::core::s!("cs_5_1"))
            .map_err(|e| format!("its shader did not compile ({e})"))?;
        let kind = D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV;
        // SAFETY: the descriptions point at live parameters, ranges, sampler
        // and code; the blob's bytes are used before it is dropped.
        unsafe {
            let mut blob: Option<windows::Win32::Graphics::Direct3D::ID3DBlob> = None;
            D3D12SerializeRootSignature(&desc, D3D_ROOT_SIGNATURE_VERSION_1, &mut blob, None)
                .map_err(|e| format!("its root signature was refused ({e})"))?;
            let blob = blob.ok_or("no root signature blob")?;
            let bytes = std::slice::from_raw_parts(blob.GetBufferPointer().cast::<u8>(), blob.GetBufferSize());
            let root: ID3D12RootSignature =
                device.CreateRootSignature(0, bytes).map_err(|e| format!("its root signature was not made ({e})"))?;
            let pipeline: ID3D12PipelineState = device
                .CreateComputePipelineState(&D3D12_COMPUTE_PIPELINE_STATE_DESC {
                    pRootSignature: std::mem::transmute_copy(&root),
                    CS: D3D12_SHADER_BYTECODE { pShaderBytecode: code.as_ptr().cast(), BytecodeLength: code.len() },
                    ..Default::default()
                })
                .map_err(|e| format!("its pipeline was not made ({e})"))?;
            let views: ID3D12DescriptorHeap = device
                .CreateDescriptorHeap(&D3D12_DESCRIPTOR_HEAP_DESC {
                    Type: kind,
                    NumDescriptors: VIEWS_PER_FRAME * VIEW_RING,
                    Flags: D3D12_DESCRIPTOR_HEAP_FLAG_SHADER_VISIBLE,
                    NodeMask: 0,
                })
                .map_err(|e| format!("its descriptor heap was not made ({e})"))?;
            Ok(PrePass {
                cpu: views.GetCPUDescriptorHandleForHeapStart().ptr,
                gpu: views.GetGPUDescriptorHandleForHeapStart().ptr,
                step: device.GetDescriptorHandleIncrementSize(kind),
                root,
                pipeline,
                views,
            })
        }
    }

    /// Records one dispatch over `groups_of` pixels: `read` as t0 to t3
    /// (none: a null view), `target` as u0.
    ///
    /// # Safety
    /// An open list; the resources live and in the states the views ask
    /// for until the list has run; no list still to run uses the slot.
    unsafe fn dispatch(
        &self,
        device: &ID3D12Device,
        list: &ID3D12GraphicsCommandList,
        slot: u32,
        read: [Option<(&ID3D12Resource, DXGI_FORMAT)>; 4],
        target: (&ID3D12Resource, DXGI_FORMAT),
        constants: &PreConstants,
        groups_of: [u32; 2],
    ) {
        let cpu = |at: u32| D3D12_CPU_DESCRIPTOR_HANDLE { ptr: self.cpu + ((slot + at) * self.step) as usize };
        let srv = |format: DXGI_FORMAT| D3D12_SHADER_RESOURCE_VIEW_DESC {
            Format: format,
            ViewDimension: D3D12_SRV_DIMENSION_TEXTURE2D,
            Shader4ComponentMapping: D3D12_DEFAULT_SHADER_4_COMPONENT_MAPPING,
            Anonymous: D3D12_SHADER_RESOURCE_VIEW_DESC_0 {
                Texture2D: D3D12_TEX2D_SRV { MostDetailedMip: 0, MipLevels: 1, ..Default::default() },
            },
        };
        // SAFETY: the caller's.
        unsafe {
            for (at, view) in read.iter().enumerate() {
                let at = cpu(at as u32);
                match view {
                    Some((resource, format)) => device.CreateShaderResourceView(*resource, Some(&srv(*format)), at),
                    None => device.CreateShaderResourceView(None::<&ID3D12Resource>, Some(&srv(PROXY_FORMAT)), at),
                }
                crate::shows::wrote(at, view.map(|(r, _)| r), "as a view of DLSS 5 Pre-SR's passes");
            }
            let uav = D3D12_UNORDERED_ACCESS_VIEW_DESC {
                Format: target.1,
                ViewDimension: D3D12_UAV_DIMENSION_TEXTURE2D,
                Anonymous: D3D12_UNORDERED_ACCESS_VIEW_DESC_0 { Texture2D: D3D12_TEX2D_UAV { MipSlice: 0, PlaneSlice: 0 } },
            };
            device.CreateUnorderedAccessView(target.0, None::<&ID3D12Resource>, Some(&uav), cpu(4));
            crate::shows::wrote(cpu(4), Some(target.0), "as the target of DLSS 5 Pre-SR's passes");
            list.SetDescriptorHeaps(&[Some(self.views.clone())]);
            list.SetComputeRootSignature(&self.root);
            list.SetPipelineState(&self.pipeline);
            list.SetComputeRoot32BitConstants(0, PRE_CONSTANT_WORDS, (&raw const *constants).cast(), 0);
            list.SetComputeRootDescriptorTable(1, D3D12_GPU_DESCRIPTOR_HANDLE { ptr: self.gpu + u64::from(slot * self.step) });
            list.Dispatch(groups_of[0].div_ceil(8), groups_of[1].div_ceil(8), 1);
        }
    }
}

struct PreSr {
    pass: PrePass,
    made: Option<Made>,
    textures: Option<Textures>,
    /// One for each pass, in order (none until they are made).
    features: Vec<Arc<runtime::Feature>>,
    /// Nothing was evaluated with the features yet, or a frame was missed.
    gap: bool,
    /// Frames recorded: which exposure texture is written, which views slot.
    frames: u64,
    failures: u32,
    resolution: Resolution,
}

// SAFETY: free-threaded host objects, used by whoever holds the lock.
unsafe impl Send for PreSr {}

static PRESR: Mutex<Option<PreSr>> = Mutex::new(None);

/// Lets go of Pre-SR's feature and textures; lists still to run hold what
/// they name.
pub(super) fn release() {
    if let Some(gone) = held(&PRESR).take() {
        drop(gone);
        ACTIVE_SCALE.store(0, Relaxed);
        tracing::info!("DLSS 5 Pre-SR: off; its feature and textures are released");
    }
}

fn pre_give_up(why: String) {
    if PRE_GIVEN_UP.set(why.clone()).is_ok() {
        tracing::warn!("DLSS 5 Pre-SR: off for the rest of the run: {why}");
    }
    ACTIVE_SCALE.store(0, Relaxed);
}

/// At the title's DLSS Super Resolution dispatch: records Pre-SR on the
/// title's list and gives the copy the upscaler takes as its colour, or
/// none (the colour is taken as it is).
pub(crate) fn record(list: &HostList, state: &mut crate::draw::State, i: PreSrInputs) -> Option<*mut c_void> {
    if !pre_sr_asked() || !asked() || epoch() <= PENDING || GIVEN_UP.get().is_some() || PRE_GIVEN_UP.get().is_some() {
        return None;
    }
    let host = crate::host::host()?;
    let _zone = larp_tracy::zone!("neural rendering: Pre-SR");
    let mut guard = held(&PRESR);
    if guard.is_none() {
        match PrePass::new(&host.device) {
            Ok(pass) => {
                *guard = Some(PreSr {
                    pass,
                    made: None,
                    textures: None,
                    features: Vec::new(),
                    gap: true,
                    frames: 0,
                    failures: 0,
                    resolution: Resolution::new(scale()),
                })
            }
            Err(why) => {
                pre_give_up(why);
                return None;
            }
        }
    }
    let s = guard.as_mut()?;
    let applied = s.resolution.update(scale(), Instant::now());
    // SAFETY: a live resource.
    let color_desc = unsafe { i.color.GetDesc() };
    let render = [i.render[0].max(1), i.render[1].max(1)];
    let work = work_size(render, applied);
    let passes = passes() as usize;
    let made = Made { render, work, copy: [color_desc.Width as u32, color_desc.Height], passes: passes as u32 };
    if s.made != Some(made) {
        // Lists still to run hold the old ones.
        s.textures = None;
        s.features = Vec::new();
        s.made = None;
        if !fits_budget(host.video_memory(), made.copy, work, made.passes) {
            pre_give_up("Insufficient local GPU memory for Neural Rendering".to_owned());
            return None;
        }
        let uav = D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS;
        let textures = (|| {
            let links = (0..passes)
                .map(|_| {
                    Ok::<_, String>(PreLink {
                        proxy: texture(host, work, PROXY_FORMAT, uav, READ)?,
                        model: texture(host, work, PROXY_FORMAT, uav, WRITE)?,
                        copy: texture(host, made.copy, COPY_FORMAT, uav, READ)?,
                    })
                })
                .collect::<Result<Vec<_>, String>>()?;
            Ok::<_, String>(Textures {
                links,
                exposure: [
                    texture(host, [1, 1], EXPOSURE_FORMAT, uav, READ)?,
                    texture(host, [1, 1], EXPOSURE_FORMAT, uav, READ)?,
                ],
            })
        })();
        match textures {
            Ok(textures) => {
                s.textures = Some(textures);
                s.made = Some(made);
                s.gap = true;
            }
            Err(why) => {
                pre_give_up(why);
                return None;
            }
        }
    }
    let tuning = Tuning::DEFAULT;
    if s.features.is_empty() {
        let session = match shared_session(host) {
            Ok(session) => session,
            Err(why) => {
                pre_give_up(why);
                return None;
            }
        };
        let mut inners = Vec::with_capacity(passes);
        for _ in 0..passes {
            match runtime::Feature::prepare(&session, |map| configure_creation(map, work, &tuning)) {
                Ok(feature) => inners.push(feature),
                Err(why) => {
                    pre_give_up(why.into());
                    return None;
                }
            }
        }
        let results: Vec<u32> = list.foreign(|| inners.iter_mut().map(|inner| inner.create(&list.list)).collect());
        state.after_foreign(list);
        let inners: Vec<_> = inners.into_iter().map(Arc::new).collect();
        list.hold(Box::new(inners.clone()));
        let refused = results.iter().copied().find(|code| !succeeded(*code));
        if refused.is_some() || inners.iter().any(|inner| !inner.created()) {
            let result = refused.unwrap_or(0);
            pre_give_up(if result == runtime::OUT_OF_DATE { runtime::UPDATE.into() } else { feature_creation_error(result) });
            return None;
        }
        tracing::info!(
            render = format_args!("{}x{}", render[0], render[1]),
            model = format_args!("{}x{}", work[0], work[1]),
            passes,
            colour = format_args!("{}x{} format {}", made.copy[0], made.copy[1], color_desc.Format.0),
            "DLSS 5 Pre-SR: features made (evaluated from the next frame, before DLSS Super Resolution)"
        );
        s.features = inners;
        s.gap = true;
        return None;
    }
    let Some(textures) = s.textures.clone().filter(|t| t.links.len() == passes && s.features.len() == passes) else {
        return None;
    };
    let features = s.features.clone();
    let frame_index = s.frames;
    s.frames += 1;
    let slot = (frame_index % u64::from(VIEW_RING)) as u32 * VIEWS_PER_FRAME;
    let (last, this) = if frame_index % 2 == 0 { (0, 1) } else { (1, 0) };
    let reset = i.reset || s.gap;
    let inputs = crate::dlssfg::NrInputs {
        depth: i.depth.clone(),
        vectors: i.vectors.clone(),
        render,
        vectors_size: i.vectors_size,
        vectors_scale: i.vectors_scale,
        reset,
        depth_inverted: i.depth_inverted,
        serial: 0,
        hold: Box::new(()),
    };
    let frames: Vec<Frame> = textures
        .links
        .iter()
        .map(|link| Frame { proxy: &link.proxy, model: &link.model, inputs: &inputs, size: work, reset })
        .collect();
    let constants = PreConstants {
        mode: 0,
        reset: u32::from(reset),
        src: render,
        work,
        strength: strength(),
        max_ratio: MAX_RATIO.powf(strength()),
    };
    let device = &host.device;
    let t = &textures;
    let colour = (i.color, color_desc.Format);
    let l = &list.list;
    crate::cardzones::own(list, "layer: DLSS 5 Pre-SR");
    // SAFETY: an open list; the title's colour, depth and motion vectors in
    // the state the upscaler reads them in; our textures at rest before
    // and after; the list holds all of them until it has run.
    let results: Vec<u32> = list.foreign(|| unsafe {
        l.ResourceBarrier(&[transition(&t.exposure[this], READ, WRITE)]);
        s.pass.dispatch(
            device,
            l,
            slot,
            [Some(colour), None, None, Some((&t.exposure[last], EXPOSURE_FORMAT))],
            (&t.exposure[this], EXPOSURE_FORMAT),
            &constants,
            [8, 8],
        );
        l.ResourceBarrier(&[transition(&t.exposure[this], WRITE, READ)]);
        let exposure = Some((&t.exposure[this], EXPOSURE_FORMAT));
        let mut results = Vec::with_capacity(passes);
        // Each pass is shown what the pass before it gave (the first, the
        // title's colour), in the scene's own light.
        for (k, link) in t.links.iter().enumerate() {
            let source = match k.checked_sub(1) {
                None => colour,
                Some(j) => (&t.links[j].copy, COPY_FORMAT),
            };
            let at = slot + VIEWS_PER_DISPATCH * (1 + 2 * k as u32);
            l.ResourceBarrier(&[transition(&link.proxy, READ, WRITE)]);
            s.pass.dispatch(
                device,
                l,
                at,
                [Some(source), None, None, exposure],
                (&link.proxy, PROXY_FORMAT),
                &PreConstants { mode: 1, ..constants },
                work,
            );
            l.ResourceBarrier(&[transition(&link.proxy, WRITE, READ)]);
            let evaluated = features[k].evaluate(l, |map| set_evaluation(map, &frames[k], &tuning));
            results.push(evaluated);
            if !succeeded(evaluated) {
                break;
            }
            l.ResourceBarrier(&[transition(&link.model, WRITE, READ), transition(&link.copy, READ, WRITE)]);
            s.pass.dispatch(
                device,
                l,
                at + VIEWS_PER_DISPATCH,
                [Some(source), Some((&link.proxy, PROXY_FORMAT)), Some((&link.model, PROXY_FORMAT)), exposure],
                (&link.copy, COPY_FORMAT),
                &PreConstants { mode: 2, ..constants },
                render,
            );
            l.ResourceBarrier(&[transition(&link.model, READ, WRITE), transition(&link.copy, WRITE, READ)]);
        }
        results
    });
    state.after_foreign(list);
    list.hold(Box::new((features, textures.clone(), i.color.clone(), i.depth.clone(), i.vectors.clone())));
    // The passes that gave a copy, in order: the last of them is upscaled.
    let done = results.iter().take_while(|code| succeeded(**code)).count();
    let given = done.checked_sub(1).map(|k| textures.links[k].copy.as_raw());
    if done == passes {
        s.gap = false;
        s.failures = 0;
        ACTIVE_SCALE.store(applied.to_bits(), Relaxed);
        if PRE_EVALUATED.fetch_add(1, Relaxed) == 0 {
            tracing::info!(
                render = format_args!("{}x{}", render[0], render[1]),
                passes,
                depth = ?frame_region(&frames[0], false),
                motion_vectors = ?frame_region(&frames[0], true),
                "DLSS 5 Pre-SR: the first frame was evaluated"
            );
        }
    } else {
        let evaluated = results.get(done).copied().unwrap_or(0);
        s.gap = true;
        s.failures += 1;
        if s.failures == 1 {
            tracing::warn!(
                result = format_args!("{evaluated:#x}"),
                pass = done + 1,
                "DLSS 5 Pre-SR: NGX refused an evaluation; the upscaler takes what the passes before it gave"
            );
        }
        if evaluated == runtime::OUT_OF_DATE {
            pre_give_up(runtime::UPDATE.into());
        } else if s.failures >= GIVE_UP_AFTER {
            pre_give_up(format!("NGX refused {GIVE_UP_AFTER} evaluations in a row (last {evaluated:#x})"));
        }
    }
    given
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_pre_sr_passes_compile() {
        let code = crate::host::compile(PRESR_SHADER, windows::core::s!("main"), windows::core::s!("cs_5_1"))
            .unwrap_or_else(|e| panic!("Pre-SR's shader failed to compile: {e}"));
        assert!(code.len() > 64, "bytecode unexpectedly tiny");
    }

    #[test]
    fn the_constants_fill_the_root_signature_words() {
        assert_eq!(PRE_CONSTANT_WORDS, 8);
    }

    #[test]
    fn passes_are_one_to_three() {
        for (asked, want) in [(None, 1), (Some(0.0), 1), (Some(2.0), 2), (Some(3.0), 3), (Some(9.0), 3), (Some(f64::NAN), 1)] {
            ask_passes(asked);
            assert_eq!(passes(), want, "{asked:?}");
        }
        ask_passes(None);
        assert_eq!(passes_name(1), "");
        assert_eq!(passes_name(3), ", 3 passes");
        assert_eq!(VIEWS_PER_FRAME, 35);
    }

    #[test]
    fn the_mode_is_pre_sr_unless_asked_and_final_where_it_cannot_run() {
        ask_mode(None);
        assert_eq!(MODE.load(Relaxed), PRE_SR);
        assert_eq!(mode_for(PRE_SR, || true), PRE_SR);
        assert_eq!(mode_for(PRE_SR, || false), 0);
        assert_eq!(mode_for(0, || true), 0);
        assert_eq!(mode_for(2, || false), 2);
        // No upscaler answers in a test: Final, and the status says why.
        assert!(!pre_sr_asked() && final_asked() && !hybrid_asked());
        assert!(fallback_note().contains("Ray Reconstruction"));
        ask_mode(Some(2.0));
        assert!(pre_sr_asked() && final_asked() && hybrid_asked());
        ask_mode(Some(0.0));
        assert!(!pre_sr_asked() && final_asked());
        assert_eq!(fallback_note(), "");
    }
}
