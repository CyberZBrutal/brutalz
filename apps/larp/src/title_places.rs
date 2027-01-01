//! Where the title (Series X 1.0.2.1) has the code and the numbers that [`crate::phone_exposure`], [`crate::near_detail`] and
//! [`crate::world_light`] go by.
//!
//! From Mandy by OreoFR and its contributors (GPL-3.0-or-later; `01b160811`, `crates/leonida-game/src/hooks.rs`), the entries these
//! three need. See CREDITS.md.

use larp_core::title_code::Code;

pub const BUILD: &str = "b99f876b74d4a77f03af5f878223b27bd647b5c35a79d5decd9f716504239e93";

/// A title function to detour.
#[derive(Debug, Clone, Copy)]
pub struct Function {
    /// Its offset in the image.
    pub rva: usize,
    /// Its first whole instructions, five bytes or more: what the detour's
    /// jump displaces. None is a relative branch or a branch's target.
    pub entry: Code,
    /// Offsets in `entry` of the 32-bit displacements of RIP-relative
    /// operands.
    pub rip_relative: &'static [usize],
}

impl Function {
    /// Whether the code at its place in the image mapped at `base` is the one expected.
    ///
    /// # Safety
    /// The image is mapped at `base` and the function lies inside it.
    pub unsafe fn stands(&self, base: usize) -> bool {
        // SAFETY: this function's contract.
        unsafe { self.entry.read(base + self.rva) }.is_some()
    }
}

/// A direct call (`call rel32`) in title code: where it is and what it calls.
#[derive(Debug, Clone, Copy)]
pub struct CallSite {
    pub rva: usize,
    pub target: usize,
}

impl CallSite {
    /// Its five bytes: a call that names its target from where it stands.
    pub const fn bytes(&self) -> [u8; 5] {
        let [a, b, c, d] = (self.target as i32 - (self.rva as i32 + 5)).to_le_bytes();
        [0xE8, a, b, c, d]
    }

    /// The five bytes of a jump there in place of the call.
    pub const fn jump_bytes(&self) -> [u8; 5] {
        let [_, a, b, c, d] = self.bytes();
        [0xE9, a, b, c, d]
    }

    /// Whether that call is at its place in the image mapped at `base`.
    ///
    /// # Safety
    /// The image is mapped at `base` and the call lies inside it.
    pub unsafe fn stands(&self, base: usize) -> bool {
        // SAFETY: this function's contract.
        unsafe { std::slice::from_raw_parts((base + self.rva) as *const u8, 5) == self.bytes() }
    }
}

/// The title's table of its global illumination's quality levels, Low to Ultra, a row each. Read at every frame reset.
#[derive(Debug, Clone, Copy)]
pub struct GiLevels {
    /// Where the first row is.
    pub table: usize,
}

impl GiLevels {
    /// A row's bytes, and the table's.
    pub const ROW: usize = 0x100;
    #[cfg(test)]
    pub const SIZE: usize = Self::ROW * 4;
    /// The last row.
    pub const ULTRA: usize = 3;
}

/// The light that bounces in the world, which the title keeps in grids of probes around the camera, one
/// around the other (`apps/larp` `world_light.rs`).
#[derive(Debug, Clone, Copy)]
pub struct WorldLight {
    /// Makes the grids' textures and buffers for a quality level of the global illumination
    /// `(level)`: once at the renderer's start and again at every frame reset, each from the object
    /// its slot holds, and empty. No size of the picture is among what it reads.
    pub make: Function,
    /// In it, the three reads of the level's row ([`GiLevels::table`], [`WorldLight::ROW_READS`]):
    /// `mov edx, [rax+..]; mov cl, [rax+..]; mov eax, [rax+..]`. Compared, not changed.
    pub reads: Function,
    /// How many entries are in a list the title makes once, at its start: one buffer is as long.
    pub listed: usize,
    /// How many grids there are. Read while they are made, and only then set to the level's: a
    /// change of their number sizes them by the one before.
    pub grids: usize,
    /// The first and the last of the slots it fills (a pointer each, 0 where nothing is).
    pub slots: [usize; 2],
}

impl WorldLight {
    /// What it reads of a level's row: the texels of a probe, whether there is a volume (a byte)
    /// and the number of grids.
    pub const ROW_READS: [usize; 3] = [0xF0, 0xF4, 0xF8];
}

/// The modifier of the picture a script sets, and the request to the automatic exposure that comes with it
/// (`apps/larp` `phone_exposure.rs`).
#[derive(Debug, Clone, Copy)]
pub struct PhoneExposure {
    /// Sets the modifier with this name's hash `(hash)`, and clears it `()`: the entry a detour moves of
    /// each, then the whole of it, whose last instruction is a jump to the request.
    pub set: Function,
    pub set_code: Function,
    pub clear: Function,
    pub clear_code: Function,
    /// Stores its argument in the counter.
    pub request: Function,
    /// Where the exposure reads the counter, and where it takes one from it. Compared, not changed.
    pub reads: Function,
    pub counts_down: Function,
    /// For how many frames yet the exposure takes its target at once (a dword).
    pub counter: usize,
    /// The modifier a script has set, by its place among the title's (an `i32`, -1 for none).
    pub modifier: usize,
}

impl PhoneExposure {
    /// The hash of the phone's modifier, `spotmeter_phone`.
    pub const PHONE: u32 = 0x89FC_4A95;
    /// What both functions ask for.
    pub const REQUEST: u32 = 3;

    /// All the code relied on, the two entries within.
    pub fn code(&self) -> [Function; 5] {
        [self.set_code, self.clear_code, self.request, self.reads, self.counts_down]
    }
}

/// The far corners of the view from which the title finds the area it keeps objects in full detail in
/// (`apps/larp` `near_detail.rs`).
#[derive(Debug, Clone, Copy)]
pub struct ViewCorners {
    /// `(view, x, y, near, far)`: where a point of the screen, in pixels, lies in the world on the view's near
    /// and far planes, a point of four `f32` each. The whole function, a leaf; compared, not changed.
    pub corner: Function,
    /// The calls for that area: four of a view with a lens, then four of one without.
    pub calls: [CallSite; 8],
}

impl ViewCorners {
    /// In a view, three matrices of 16 `f32`, for points written as rows: the world as the camera sees it, the lens,
    /// and the picture's place in pixels.
    pub const CAMERA: usize = 0x40;
    pub const LENS: usize = 0x80;
    pub const SCREEN: usize = 0x200;
}

/// The time-of-day values the title makes its post-processing settings from, once a frame (`apps/larp`
/// `picture_values.rs`): an array of `f32`, one a variable, by the variable's index in a table of them (24 bytes a
/// variable: its index, the hash of its name, its default, and more).
#[derive(Debug, Clone, Copy)]
pub struct PictureValues {
    /// The one call of the function that makes the settings, and the function.
    pub build_call: usize,
    pub builder: usize,
    /// The frame's values, and the table of the variables.
    pub values: usize,
    pub table: usize,
    /// The index of the permanent vignette's intensity.
    pub vignette: usize,
    /// The screen gradient's, as (first index, how many): the colours from top to bottom, their factors, the colours from
    /// left to right, their factors. All are 1 by default, which is no shade.
    pub gradient: [(usize, usize); 4],
    /// The index of the stops added to the exposure, 0 by default.
    pub exposure_tweak: usize,
}

impl PictureValues {
    /// How many variables the gradient has.
    pub const EDGES: usize = 30;

    /// The gradient's indices, in order.
    pub fn edges(&self) -> impl Iterator<Item = usize> + '_ {
        self.gradient.iter().flat_map(|&(first, count)| first..first + count)
    }

    /// Why what `read(offset, len)` gives is not what this table was made from (the call, every variable's index and
    /// default, the names that are known), or `None` when all of it is as expected.
    pub fn mismatch(&self, read: impl Fn(usize, usize) -> Vec<u8>) -> Option<String> {
        let call = CallSite { rva: self.build_call, target: self.builder }.bytes();
        let found = read(self.build_call, 5);
        if found != call {
            return Some(format!("title+{:#x} is not the call of title+{:#x}", self.build_call, self.builder));
        }
        let entry = |index: usize| {
            let bytes = read(self.table + 24 * index, 12);
            let word = |at: usize| u32::from_le_bytes([bytes[at], bytes[at + 1], bytes[at + 2], bytes[at + 3]]);
            (word(0) as usize, word(4), f32::from_bits(word(8)))
        };
        let ones = self.edges().chain([self.vignette]).map(|index| (index, 1.0));
        for (index, default) in ones.chain([(self.exposure_tweak, 0.0)]) {
            let (own, _, has) = entry(index);
            if own != index || has != default {
                return Some(format!("variable {index:#x} is {own:#x} with the default {has}, not itself with {default}"));
            }
        }
        let [vertical, _, horizontal, _] = self.gradient.map(|(first, _)| first);
        let named = [
            (self.vignette, "postfx_vignette_intensity"),
            (vertical, "postfx_grad_top_col_r"),
            (vertical + 8, "postfx_grad_bottom_col_b"),
            (horizontal, "postfx_grad_left_col_r"),
            (horizontal + 8, "postfx_grad_right_col_b"),
            (self.exposure_tweak, "postfx_exposure_tweak"),
        ];
        named
            .into_iter()
            .find(|&(index, name)| entry(index).1 != name_hash(name))
            .map(|(index, name)| format!("variable {index:#x} is not {name}"))
    }
}

/// The title's hash of a name.
fn name_hash(name: &str) -> u32 {
    let mut hash = 0u32;
    for byte in name.bytes() {
        hash = hash.wrapping_add(u32::from(byte));
        hash = hash.wrapping_add(hash << 10);
        hash ^= hash >> 6;
    }
    hash = hash.wrapping_add(hash << 3);
    hash ^= hash >> 11;
    hash.wrapping_add(hash << 15)
}

const PICTURE_VALUES: PictureValues = PictureValues {
    build_call: 0x162_DDA4,
    builder: 0x162_DDB0,
    values: 0xAB4_8D40,
    table: 0x65D_9A20,
    vignette: 0x2E5,
    gradient: [(0x2AF, 9), (0x2BB, 6), (0x2C5, 9), (0x2D1, 6)],
    exposure_tweak: 0x31B,
};

pub fn picture_values(blake3_hex: &str) -> Option<PictureValues> {
    blake3_hex.eq_ignore_ascii_case(BUILD).then_some(PICTURE_VALUES)
}

const GI_LEVELS: GiLevels = GiLevels { table: 0x6B4_D760 };

pub fn gi_levels(blake3_hex: &str) -> Option<GiLevels> {
    blake3_hex.eq_ignore_ascii_case(BUILD).then_some(GI_LEVELS)
}

const WORLD_LIGHT: WorldLight = WorldLight {
    // push rbp, r15, r14, r13.
    make: Function { rva: 0xCD_3B40, entry: Code::new(7, 0x7649_8d36_de9c_bcc9), rip_relative: &[] },
    reads: Function { rva: 0xCD_3B72, entry: Code::new(18, 0xa258_3f30_ae32_3493), rip_relative: &[] },
    listed: 0x842_0A54,
    grids: 0x6B4_DD78,
    slots: [0x876_C7B0, 0x876_C6C0],
};

pub fn world_light(blake3_hex: &str) -> Option<WorldLight> {
    blake3_hex.eq_ignore_ascii_case(BUILD).then_some(WORLD_LIGHT)
}

const PHONE_EXPOSURE: PhoneExposure = PhoneExposure {
    // sub rsp, 28h; mov edx, ecx.
    set: Function { rva: 0x3C2_3680, entry: Code::new(6, 0xefdb_b573_1c04_c2bb), rip_relative: &[] },
    set_code: Function { rva: 0x3C2_3680, entry: Code::new(48, 0x2ed4_31b6_379c_cea2), rip_relative: &[] },
    // movabs rax, [no modifier, at full strength].
    clear: Function { rva: 0x3C3_5F40, entry: Code::new(10, 0x8c71_a71c_420f_3054), rip_relative: &[] },
    clear_code: Function { rva: 0x3C3_5F40, entry: Code::new(44, 0xac2b_57c5_5cde_c7c1), rip_relative: &[] },
    request: Function { rva: 0x5B7_D8F0, entry: Code::new(7, 0x6479_7bed_5051_5227), rip_relative: &[] },
    reads: Function { rva: 0x555_30D8, entry: Code::new(7, 0x5df9_e1dd_e59b_798d), rip_relative: &[] },
    counts_down: Function { rva: 0x555_322F, entry: Code::new(10, 0xa51e_16b5_647b_2f19), rip_relative: &[] },
    counter: 0x765_9800,
    modifier: 0xAB4_BB04,
};

pub fn phone_exposure(blake3_hex: &str) -> Option<PhoneExposure> {
    blake3_hex.eq_ignore_ascii_case(BUILD).then_some(PHONE_EXPOSURE)
}

const VIEW_CORNERS: ViewCorners = ViewCorners {
    corner: Function { rva: 0x55C_A220, entry: Code::new(964, 0x50f0_f85c_1e64_7a6c), rip_relative: &[] },
    calls: [
        CallSite { rva: 0xA1_C6C9, target: 0x55C_A220 },
        CallSite { rva: 0xA1_C6E6, target: 0x55C_A220 },
        CallSite { rva: 0xA1_C703, target: 0x55C_A220 },
        CallSite { rva: 0xA1_C720, target: 0x55C_A220 },
        CallSite { rva: 0xA1_C8AB, target: 0x55C_A220 },
        CallSite { rva: 0xA1_C8CD, target: 0x55C_A220 },
        CallSite { rva: 0xA1_C8EF, target: 0x55C_A220 },
        CallSite { rva: 0xA1_C914, target: 0x55C_A220 },
    ],
};

pub fn view_corners(blake3_hex: &str) -> Option<ViewCorners> {
    blake3_hex.eq_ignore_ascii_case(BUILD).then_some(VIEW_CORNERS)
}

/// Moves `f`'s entry aside for `hook`, once its bytes are the ones it names.
///
/// # Safety
/// As [`larp_loader::detour`]; the image of [`BUILD`] is mapped at `base`.
pub unsafe fn detour(base: usize, f: &Function, hook: usize, original: &std::sync::atomic::AtomicUsize) -> Result<(), String> {
    // SAFETY: the caller's.
    let entry = unsafe { f.entry.read(base + f.rva) }.ok_or_else(|| format!("title+{:#x} is not the code this is for", f.rva))?;
    // SAFETY: the caller's.
    unsafe { larp_loader::detour(base + f.rva, &entry, f.rip_relative, hook, original) }.map_err(|e| e.to_string())
}

/// An instruction or a few in title code rewritten in place: the code there
/// (`old`), the bytes written over it (`to`, from its byte `at` on) and what
/// it then is (`new`, the same length).
#[derive(Debug, Clone, Copy)]
pub struct Load {
    pub rva: usize,
    pub old: Code,
    pub at: usize,
    pub to: &'static [u8],
    pub new: Code,
}

/// The title's request to clear its light cache (`apps/larp` `light_cache.rs`).
#[derive(Debug, Clone, Copy)]
pub struct LightCache {
    /// `mov byte [flag], 1`, the request: it writes the byte behind the flag instead, which says that the last frame had a
    /// loading screen.
    pub asks: Load,
    /// `cmp [that byte], bl`, by which each frame's preparation decides whether the cache is cleared. It is only compared.
    pub decides: Function,
}

/// A search in the title's table of what a frame draws that has no end where there is nothing to find (`apps/larp`
/// `list_search.rs`). Every other search of the table ends at a group with a place never used.
#[derive(Debug, Clone, Copy)]
pub struct ListSearch {
    /// The function, whole.
    pub whole: Function,
    /// The jump with which it goes on to the next group (`eax`, counted up right before), and the look it goes back to.
    pub next: usize,
    pub look: usize,
    /// Its own way out, with nothing done.
    pub leave: usize,
}

impl ListSearch {
    /// The jump's five bytes.
    pub const fn jump(&self) -> [u8; 5] {
        CallSite { rva: self.next, target: self.look }.jump_bytes()
    }
}

/// One of the title's two small pools of slots (`apps/larp` `slot_pools.rs`): a 64-bit word with a bit for each free
/// slot, and the slots.
#[derive(Debug, Clone, Copy)]
pub struct SlotPool {
    /// Takes the lowest free slot: no arguments, its address. The entry is what a replacement writes over.
    pub take: Function,
    /// The whole of it.
    pub whole: Code,
    /// Gives a slot back: its address. As above.
    pub give: Function,
    pub give_whole: Code,
    /// Offsets in the image: the word, and the first slot.
    pub free: usize,
    pub slots: usize,
    pub stride: usize,
    pub count: u32,
}

/// The title's pool of jobs it hands to its workers, where it is found empty and where a job goes back (`apps/larp`
/// `spare_jobs.rs`).
#[derive(Debug, Clone, Copy)]
pub struct SpareJobs {
    /// From the look at the pool's head to the end of the wait for a job. (Not a function: only compared.)
    pub taking: Function,
    /// The wait's first instruction, `mov [rsp + 0x28], r14`: the pool in `r12`, the request in `rsi`.
    pub empty: Function,
    /// Where the title goes on with its job in `rbx`.
    pub taken: usize,
    /// What gives a job (`rsi`) back to the pool. (Not a function: only compared.)
    pub giving: Function,
    /// Its first instruction, the load of the pool into `rcx`.
    pub give: Function,
    /// Where the title goes on once it is back.
    pub given: usize,
    /// The offset in the image of the pool's address.
    pub pool: usize,
}

impl SpareJobs {
    /// In a request's flags (at 8): the caller wants the job's number in the pool as well.
    pub const NUMBERED: u8 = 0x10;
    /// The bytes of a job, and where the pool has them.
    pub const JOB: usize = 0x130;
    pub const STRIDE: usize = 8;
}

/// A hit nobody survives, and the part of an object it needs without a look at whether it is there (`apps/larp`
/// `missing_part.rs`).
#[derive(Debug, Clone, Copy)]
pub struct MissingPart {
    /// `(object, flag, hit)`, no result.
    pub hit: Function,
    /// `(what was kept for it)`, no result: work put off, which looks for the part itself and then calls `hit`.
    pub put_off: Function,
    /// `(number) -> part`, or null; whole.
    pub part: Function,
    /// Asks for a part to be made: `(maker, object, kind, part, 1, 1, 1, 1, 5)`, no result.
    pub ask: Function,
    /// The pointer to the maker, as `hit` loads it.
    pub maker: Loaded,
}

/// A global of the title that holds a pointer, and an instruction that loads it: a `mov` of seven bytes, the distance to the
/// global from its fourth on. It is compared before the global is read.
#[derive(Debug, Clone, Copy)]
pub struct Loaded {
    pub at: usize,
    pub by: usize,
}

impl Loaded {
    /// Where the distance is in the image, and what it is.
    pub const fn distance(&self) -> (usize, [u8; 4]) {
        (self.by + 3, (self.at.wrapping_sub(self.by + 7) as u32).to_le_bytes())
    }
}

const SCRIPT_RATE: CallSite = CallSite { rva: 0x3E8_7E6E, target: 0x3EA_F5D0 };

pub fn script_rate(blake3_hex: &str) -> Option<CallSite> {
    blake3_hex.eq_ignore_ascii_case(BUILD).then_some(SCRIPT_RATE)
}

const LIGHT_CACHE: LightCache = LightCache {
    asks: Load { rva: 0x570_97D1, old: Code::new(7, 0x2c37_9464_c069_6781), at: 2, to: &[0x01], new: Code::new(7, 0x7bb7_3532_1d9d_e0ea) },
    decides: Function { rva: 0x22_CCDE, entry: Code::new(6, 0x889c_87ab_40a7_9a60), rip_relative: &[] },
};

pub fn light_cache(blake3_hex: &str) -> Option<LightCache> {
    blake3_hex.eq_ignore_ascii_case(BUILD).then_some(LIGHT_CACHE)
}

const GLASS_UNDER_WATER: Load = Load {
    rva: 0x20_5046,
    old: Code::new(14, 0xdba7_ada7_27c1_f448),
    at: 0,
    // lea eax, [rsi-0Bh]; and al, 0DFh; or al, dil: 0 for kinds 0Bh and 2Bh with dil 0.
    to: &[0x8D, 0x46, 0xF5, 0x24, 0xDF, 0x40, 0x08, 0xF8],
    new: Code::new(14, 0xa8d8_12dd_d2f0_c78f),
};

pub fn glass_under_water(blake3_hex: &str) -> Option<Load> {
    blake3_hex.eq_ignore_ascii_case(BUILD).then_some(GLASS_UNDER_WATER)
}

const LIST_SEARCH: ListSearch = ListSearch {
    whole: Function { rva: 0x50E_B750, entry: Code::new(881, 0x857e_ebfd_91af_0300), rip_relative: &[] },
    next: 0x50E_B9D3,
    look: 0x50E_B80F,
    leave: 0x50E_B910,
};

pub fn list_search(blake3_hex: &str) -> Option<ListSearch> {
    blake3_hex.eq_ignore_ascii_case(BUILD).then_some(LIST_SEARCH)
}

/// The two of the build in [`hooks`] (a constant: a replacement has no other way to know which pool it stands for): the
/// events the batches of jobs are waited for with, and locks. The title's set-up frees 40 and 16 of them.
pub const SLOT_POOLS: [SlotPool; 2] = [
    SlotPool {
        // mov rax, [rip + ...].
        take: Function { rva: 0x55D_43A0, entry: Code::new(7, 0x07c2_6fc7_512e_9dea), rip_relative: &[3] },
        whole: Code::new(48, 0xef36_c9a9_4fd7_0874),
        // lea rax, [rip + ...].
        give: Function { rva: 0x503_0CD0, entry: Code::new(7, 0x2cda_9ea7_3ca8_76bd), rip_relative: &[3] },
        give_whole: Code::new(31, 0x1d0f_8259_0675_a75f),
        free: 0x9FE_5F00,
        slots: 0x9FE_5BC0,
        stride: 8,
        count: 40,
    },
    SlotPool {
        take: Function { rva: 0xAD_5DB0, entry: Code::new(7, 0xd0c4_8284_7f5b_b83f), rip_relative: &[3] },
        whole: Code::new(55, 0xccfd_5ed6_4f72_9824),
        give: Function { rva: 0x44_8320, entry: Code::new(7, 0xc71b_ca11_bfc1_6d76), rip_relative: &[3] },
        give_whole: Code::new(37, 0x72f6_2cac_8b61_b570),
        free: 0x9FE_5F08,
        slots: 0x9FE_5D00,
        stride: 0x20,
        count: 16,
    },
];

pub fn slot_pools(blake3_hex: &str) -> Option<[SlotPool; 2]> {
    blake3_hex.eq_ignore_ascii_case(BUILD).then_some(SLOT_POOLS)
}

/// [`SpareJobs`] of build 1.0.2.1.
pub const SPARE_JOBS: SpareJobs = SpareJobs {
    taking: Function { rva: 0x5_4907, entry: Code::new(318, 0x5c43_1f12_c146_c554), rip_relative: &[] },
    empty: Function { rva: 0x5_4982, entry: Code::new(5, 0x47bc_5304_92b6_955a), rip_relative: &[] },
    taken: 0x5_4A45,
    giving: Function { rva: 0x256_FD63, entry: Code::new(146, 0xc6fa_acce_a9ba_8bfa), rip_relative: &[] },
    give: Function { rva: 0x256_FD63, entry: Code::new(7, 0xa836_f32e_8666_918a), rip_relative: &[3] },
    given: 0x256_FDF5,
    pool: 0x764_A8F0,
};

pub fn spare_jobs(blake3_hex: &str) -> Option<SpareJobs> {
    blake3_hex.eq_ignore_ascii_case(BUILD).then_some(SPARE_JOBS)
}

const MISSING_PART: MissingPart = MissingPart {
    // push r15; push r14; push r12.
    hit: Function { rva: 0x2B8_31E0, entry: Code::new(6, 0xfe94_e844_7ef0_8eb7), rip_relative: &[] },
    // push r15; push r14; push rsi.
    put_off: Function { rva: 0x3BB_31A0, entry: Code::new(5, 0x32e7_a4b4_3d7f_319c), rip_relative: &[] },
    part: Function { rva: 0x504_9640, entry: Code::new(101, 0x7095_d7ef_7fa0_c13e), rip_relative: &[] },
    ask: Function { rva: 0x52_A0C0, entry: Code::new(19, 0x6b6b_f828_8b85_4d55), rip_relative: &[] },
    maker: Loaded { at: 0xAB5_6E30, by: 0x2B8_364F },
};

pub fn missing_part(blake3_hex: &str) -> Option<MissingPart> {
    blake3_hex.eq_ignore_ascii_case(BUILD).then_some(MISSING_PART)
}

/// Code as it must stand before it is changed: its bytes, or their hash.
pub trait Expected {
    /// # Safety
    /// As many bytes as the code has can be read at `at`.
    unsafe fn standing(&self, at: usize) -> Option<Vec<u8>>;
}

impl Expected for Code {
    unsafe fn standing(&self, at: usize) -> Option<Vec<u8>> {
        // SAFETY: the caller's.
        unsafe { self.read(at) }
    }
}

impl<const N: usize> Expected for [u8; N] {
    unsafe fn standing(&self, at: usize) -> Option<Vec<u8>> {
        // SAFETY: the caller's.
        (unsafe { std::slice::from_raw_parts(at as *const u8, N) } == self).then(|| self.to_vec())
    }
}

fn other(at: usize) -> String {
    format!("{at:#x} is not the code this is for")
}

/// [`larp_loader::patch`], by [`Expected`].
///
/// # Safety
/// As there.
pub unsafe fn patch(target: usize, old: &impl Expected, new: &[u8]) -> Result<(), String> {
    // SAFETY: the caller's.
    let was = unsafe { old.standing(target) }.ok_or_else(|| other(target))?;
    // SAFETY: the caller's.
    unsafe { larp_loader::patch(target, &was, new) }.map_err(|e| e.to_string())
}

/// Writes `with` over the bytes from `at` on of the code `old`.
///
/// # Safety
/// As [`larp_loader::patch`].
pub unsafe fn patch_part(target: usize, old: &impl Expected, at: usize, with: &[u8]) -> Result<(), String> {
    // SAFETY: the caller's.
    let was = unsafe { old.standing(target) }.ok_or_else(|| other(target))?;
    let mut new = was.clone();
    new.get_mut(at..at + with.len()).ok_or("longer than the code it is for")?.copy_from_slice(with);
    // SAFETY: the caller's.
    unsafe { larp_loader::patch(target, &was, &new) }.map_err(|e| e.to_string())
}

/// [`larp_loader::replace`], by [`Expected`].
///
/// # Safety
/// As there.
pub unsafe fn replace(target: usize, entry: &impl Expected, hook: usize) -> Result<(), String> {
    // SAFETY: the caller's.
    let was = unsafe { entry.standing(target) }.ok_or_else(|| other(target))?;
    // SAFETY: the caller's.
    unsafe { larp_loader::replace(target, &was, hook) }.map_err(|e| e.to_string())
}

/// [`larp_loader::call_stub`], by [`Expected`].
///
/// # Safety
/// As there.
pub unsafe fn call_stub(target: usize, old: &impl Expected, stub: &[u8]) -> Result<(), String> {
    // SAFETY: the caller's.
    let was = unsafe { old.standing(target) }.ok_or_else(|| other(target))?;
    // SAFETY: the caller's.
    unsafe { larp_loader::call_stub(target, &was, stub) }.map_err(|e| e.to_string())
}

/// The stub for [`call_stub`] that goes on into `code`: a jump by the address behind it.
pub fn jump_to(code: usize) -> [u8; 14] {
    let mut stub = [0xFF, 0x25, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
    stub[6..].copy_from_slice(&code.to_le_bytes());
    stub
}
