//! Small repairs of the title's own code (Series X 1.0.2.1), most of them for what it counts in frames where it means time: a
//! console draws thirty a second, a PC more. Each is on by default and has a switch; `0` or `off` leaves the title's code.
//! Nothing is written unless the code it is for stands there, compared by [`Code`].
//!
//! | Switch | What the title does |
//! |---|---|
//! | `LARP_WATER_CLOCK` | small water (the shore, pools) goes on by a thirtieth of a second in every frame: twice as fast at 60 |
//! | `LARP_PHOTO_FLASH` | the phone's photo is taken a fixed number of frames after the press, with its white flash still on it |
//! | `LARP_FIRST_MOVE` | a thing just made counts as having moved across the map, so its ray-traced sun shadow stays as dots |
//! | `LARP_TREES_STAY` | at tree quality high and ultra a tree is gone before its flat stand-in is there |
//! | `LARP_MANY_DOORS` | more than 255 doors and windows in sight are counted in a byte, and the picture stands still for good |
//! | `LARP_NO_MODEL` | asked whether "no model" is loaded, it reads 16 GB behind its table and ends |
//! | `LARP_NAMED_ROOM` | ends when a 40,001st thing is wanted by its name; there is room for 60,000 here |
//!
//! From Mandy by OreoFR and its contributors (GPL-3.0-or-later; `01b160811`: `apps/leonida/src/` `water_clock.rs`,
//! `photo_flash.rs`, `first_move.rs`, `trees.rs`, `many_doors.rs`, `no_model.rs` and `named_room.rs`), put into one file; the
//! water's three calls are Xiaohu 4.2.0's (larpxiaohu, `2cd9da2`, GPL-3.0-or-later) first. See CREDITS.md.

use std::sync::Mutex;
use std::sync::atomic::{AtomicU32, AtomicUsize, Ordering::Relaxed};
use std::time::Instant;

use larp_core::title_code::Code;

const BUILD: &str = "b99f876b74d4a77f03af5f878223b27bd647b5c35a79d5decd9f716504239e93";

type At = (usize, Code);

/// A direct call in the title's code: where it is and what it calls.
#[derive(Clone, Copy)]
struct CallSite {
    rva: usize,
    target: usize,
}

impl CallSite {
    const fn bytes(&self) -> [u8; 5] {
        let [a, b, c, d] = (self.target as i32 - (self.rva as i32 + 5)).to_le_bytes();
        [0xE8, a, b, c, d]
    }

    /// # Safety
    /// The image of [`BUILD`] is mapped at `base`, no title code runs yet, and `hook` takes what the function called takes.
    unsafe fn goes_to(&self, base: usize, hook: usize) -> Result<(), String> {
        // SAFETY: the caller's; the call is compared first.
        unsafe { larp_loader::call_site(base + self.rva, &self.bytes(), hook) }.map_err(|e| e.to_string())
    }
}

/// The bytes at `at`, if they are the ones it names.
///
/// # Safety
/// The image of [`BUILD`] is mapped at `base`.
unsafe fn there(base: usize, (rva, code): &At) -> Result<Vec<u8>, String> {
    // SAFETY: the caller's: code of this image, only read.
    unsafe { code.read(base + rva) }.ok_or_else(|| format!("title+{rva:#x} is not the code this is for"))
}

/// # Safety
/// As [`there`]; `new` is as long, whole instructions, and no title code runs yet.
unsafe fn write(base: usize, at: &At, new: &[u8]) -> Result<(), String> {
    // SAFETY: the caller's.
    unsafe { larp_loader::patch(base + at.0, &there(base, at)?, new) }.map_err(|e| e.to_string())
}

// ---- Water --------------------------------------------------------------------------------------------------------------

/// Where a frame's small waters are done; and where one's first pass and its second are given the time.
const WATERS: CallSite = CallSite { rva: 0x262_66F3, target: 0x2E7_86F0 };
const WATER_FIRST: CallSite = CallSite { rva: 0xAA_2A63, target: 0x88_D4F0 };
const WATER_SECOND: CallSite = CallSite { rva: 0xAA_2A9A, target: 0xAA_2D40 };

/// The title's step in seconds, the most there is: below 30 frames a second, and after a pause, water is as slow as the
/// console's. And the least: two frames that begin at once.
const THIRTIETH: f32 = 1.0 / 30.0;
const LEAST: f32 = 0.001;

/// The step of the frame at hand (the bits of an `f32`). Its waters are recorded by the thread that set it.
static STEP: AtomicU32 = AtomicU32::new(THIRTIETH.to_bits());
static WATERS_ARE: AtomicUsize = AtomicUsize::new(0);
static FIRST_IS: AtomicUsize = AtomicUsize::new(0);
static SECOND_IS: AtomicUsize = AtomicUsize::new(0);

/// How far the water goes on `now`, if it was last done at `before`.
fn step(before: Option<Instant>, now: Instant) -> f32 {
    before.map_or(THIRTIETH, |at| now.saturating_duration_since(at).as_secs_f32()).clamp(LEAST, THIRTIETH)
}

extern "system" fn waters(waters: usize, list: usize) {
    static LAST: Mutex<Option<Instant>> = Mutex::new(None);
    let now = Instant::now();
    let before = LAST.lock().unwrap_or_else(|e| e.into_inner()).replace(now);
    STEP.store(step(before, now).to_bits(), Relaxed);
    // SAFETY: the function this stands in for, with its arguments.
    unsafe { std::mem::transmute::<usize, extern "system" fn(usize, usize)>(WATERS_ARE.load(Relaxed))(waters, list) }
}

/// The first pass's fourth argument is the time.
#[unsafe(naked)]
extern "system" fn first_pass() {
    core::arch::naked_asm!("movss xmm3, dword ptr [rip + {step}]", "jmp qword ptr [rip + {first}]", step = sym STEP, first = sym FIRST_IS)
}

/// The second's is where the time stands, a number of the caller's own.
#[unsafe(naked)]
extern "system" fn second_pass() {
    core::arch::naked_asm!(
        "mov eax, dword ptr [rip + {step}]",
        "mov dword ptr [r9], eax",
        "jmp qword ptr [rip + {second}]",
        step = sym STEP,
        second = sym SECOND_IS,
    )
}

unsafe fn water_clock(base: usize) -> Result<(), String> {
    // (The frame's first: without it the other two hand on the title's own thirtieth.)
    for (site, is, hook) in [
        (WATERS, &WATERS_ARE, waters as *const () as usize),
        (WATER_FIRST, &FIRST_IS, first_pass as *const () as usize),
        (WATER_SECOND, &SECOND_IS, second_pass as *const () as usize),
    ] {
        is.store(base + site.target, Relaxed);
        // SAFETY: the caller's; each hook goes on to the function called with its arguments, but for the time.
        unsafe { site.goes_to(base, hook) }?;
    }
    Ok(())
}

// ---- The phone's photo --------------------------------------------------------------------------------------------------

/// The load of the flash's colour from the pass's state (`rdi`), whose fourth float at [`FLASH_ALPHA`] is its alpha; and the
/// copy that takes the photo, with that state in `rdi` still.
const FLASH: At = (0x17C_1AA2, Code::new(8, 0xf3a0_5ae2_5ae3_54d9));
const PHOTO: CallSite = CallSite { rva: 0x17C_1B25, target: 0x28C_04D0 };
const FLASH_ALPHA: usize = 0x1_0FEC;
/// An alpha of about one level of 255; and a second at 240 frames a second, after which the copy runs all the same.
const FADED: f32 = 0.004;
const MOST_FRAMES: u32 = 240;

static PHOTO_IS: AtomicUsize = AtomicUsize::new(0);
static LEFT_OUT: AtomicU32 = AtomicU32::new(0);

/// Leaves the copy out while the flash is drawn: the title asks again each frame until it has run. (Floats of one sign compare
/// as their bits.)
#[unsafe(naked)]
unsafe extern "system" fn once_faded() {
    core::arch::naked_asm!(
        "cmp dword ptr [rdi + {alpha}], {faded}",
        "jle 2f",
        "lock inc dword ptr [rip + {left_out}]",
        "cmp dword ptr [rip + {left_out}], {most}",
        "ja 2f",
        "ret",
        "2:",
        "mov dword ptr [rip + {left_out}], 0",
        "jmp qword ptr [rip + {photo}]",
        alpha = const FLASH_ALPHA,
        faded = const FADED.to_bits(),
        most = const MOST_FRAMES,
        left_out = sym LEFT_OUT,
        photo = sym PHOTO_IS,
    )
}

unsafe fn photo_flash(base: usize) -> Result<(), String> {
    // SAFETY: the caller's.
    unsafe { there(base, &FLASH) }?;
    PHOTO_IS.store(base + PHOTO.target, Relaxed);
    // SAFETY: the caller's; it returns, or goes on into the function called with every argument as it was.
    unsafe { PHOTO.goes_to(base, once_faded as *const () as usize) }
}

// ---- A thing's first move -----------------------------------------------------------------------------------------------

/// `mov [rdi+0F4h], eax`: the way a drawable came since the last time, packed into 32 bits.
const WAY_STORED: At = (0x8_FBD8, Code::new(6, 0xf436_f8a6_1824_9ffd));
/// Where the way begins to be 64 metres: its exponent is the top five bits, over 24, and its largest part has nine bits.
const FAR: u32 = 22 << 27;

/// Called in the store's place: `eax` the way, `rdi` the drawable, `rsi` its old matrix, whose place is four words from +0x30.
/// No way at all where the old place is all zeroes or the way is 64 metres or more; no register and no flag changes.
#[rustfmt::skip]
const STORE: [u8; 52] = {
    let far = FAR.to_le_bytes();
    [
        0x9C,                                       // pushfq
        0x3D, far[0], far[1], far[2], far[3],       // cmp eax, FAR
        0x73, 0x18,                                 // jae still
        0x83, 0x7E, 0x30, 0x00, 0x75, 0x1E,         // cmp dword [rsi+30h], 0; jne moved
        0x83, 0x7E, 0x34, 0x00, 0x75, 0x18,         // cmp dword [rsi+34h], 0; jne moved
        0x83, 0x7E, 0x38, 0x00, 0x75, 0x12,         // cmp dword [rsi+38h], 0; jne moved
        0x83, 0x7E, 0x3C, 0x00, 0x75, 0x0C,         // cmp dword [rsi+3Ch], 0; jne moved
        // still:
        0xC7, 0x87, 0xF4, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, // mov dword [rdi+0F4h], 0
        0x9D, 0xC3,                                 // popfq; ret
        // moved:
        0x89, 0x87, 0xF4, 0x00, 0x00, 0x00,         // mov [rdi+0F4h], eax
        0x9D, 0xC3,                                 // popfq; ret
    ]
};

unsafe fn first_move(base: usize) -> Result<(), String> {
    // SAFETY: the caller's; one whole instruction, whose work the stub does but for the cases above.
    unsafe { larp_loader::call_stub(base + WAY_STORED.0, &there(base, &WAY_STORED)?, &STORE) }.map_err(|e| e.to_string())
}

// ---- Trees --------------------------------------------------------------------------------------------------------------

/// How many times as far a tree gives way to its flat stand-in at quality low, medium, high and ultra. Nothing moves the end of
/// the tree itself, so 1 is right for all four; high and ultra keep what else they give.
const TREE_FACTORS: usize = 0x620_34B8;
const TREES_STOCK: [f32; 4] = [1.0, 1.0, 1.5, 2.0];

fn factors(of: [f32; 4]) -> Vec<u8> {
    of.iter().flat_map(|f| f.to_le_bytes()).collect()
}

unsafe fn trees_stay(base: usize) -> Result<(), String> {
    // SAFETY: the caller's; the four numbers are compared first.
    unsafe { larp_loader::patch(base + TREE_FACTORS, &factors(TREES_STOCK), &factors([1.0; 4])) }.map_err(|e| e.to_string())
}

// ---- Doors, models, names -----------------------------------------------------------------------------------------------

/// How many doors there are, their count at nought (all of its register), and where it is kept: left as they are.
const DOORS: [At; 3] =
    [(0x4D_B3BC, Code::new(7, 0x9d57_922f_8fe7_510a)), (0x4D_B448, Code::new(3, 0xd828_a319_8d5a_33af)), (0x4D_B549, Code::new(5, 0x6827_31dc_27da_a092))];
/// Where the count's low byte is read; the whole of it, instead.
const DOORS_READ: [(At, &[u8]); 2] = [
    // mov eax, r14d; nop.
    ((0x4D_B4E2, Code::new(4, 0x5b9e_fb8c_a6f5_17c1)), &[0x44, 0x89, 0xF0, 0x90]),
    // inc r14d; mov eax, r14d; nop.
    ((0x4D_BD4E, Code::new(7, 0xa448_9b14_e956_f2f0)), &[0x41, 0xFF, 0xC6, 0x44, 0x89, 0xF0, 0x90]),
];

unsafe fn many_doors(base: usize) -> Result<(), String> {
    for at in DOORS.iter().chain(DOORS_READ.iter().map(|(at, _)| at)) {
        // SAFETY: the caller's.
        unsafe { there(base, at) }?;
    }
    // (The first alone changes nothing the title does: where the second is refused, all is as it was.)
    for (at, new) in &DOORS_READ {
        // SAFETY: the caller's; the register's upper part is nought where the count begins, and nothing else writes it.
        unsafe { write(base, at, new) }?;
    }
    Ok(())
}

/// Whether a model is loaded: the question's beginning, its end (the answer is in `ebx`), and where it goes for no model.
const MODEL_ASKED: At = (0x4E6_8560, Code::new(38, 0x214d_6ba7_4d56_aa52));
const MODEL_ANSWERS: At = (0x4E6_8593, Code::new(9, 0x3ab1_45d1_f702_a859));
const MODEL_NONE: At = (0x4E6_85C1, Code::new(7, 0x25e6_4044_d434_ac72));
/// `xor ebx, ebx; jmp` to the end; three no-ops.
const NOT_THERE: [u8; 7] = [0x31, 0xDB, 0xEB, (MODEL_ANSWERS.0 as i64 - (MODEL_NONE.0 as i64 + 4)) as u8, 0x90, 0x90, 0x90];

unsafe fn no_model(base: usize) -> Result<(), String> {
    // SAFETY: the caller's; whole instructions that go to the question's own end, with the stack as it is there.
    unsafe {
        there(base, &MODEL_ASKED)?;
        there(base, &MODEL_ANSWERS)?;
        write(base, &MODEL_NONE, &NOT_THERE)
    }
}

/// Where the title asks its list of pools how many places the one for things by name has. A place has 16 bits.
const NAMED_ASKS: At = (0x5DC_1020, Code::new(5, 0x9EB4_E563_CC5B_33F4));
const NAMED_PLACES: u32 = 60_000;

/// `mov eax, NAMED_PLACES`.
const fn named_says() -> [u8; 5] {
    let [a, b, c, d] = NAMED_PLACES.to_le_bytes();
    [0xB8, a, b, c, d]
}

unsafe fn named_room(base: usize) -> Result<(), String> {
    // SAFETY: the caller's; one whole call, whose answer is in the register it is given in here.
    unsafe { write(base, &NAMED_ASKS, &named_says()) }
}

// ---- All of them --------------------------------------------------------------------------------------------------------

type Fix = unsafe fn(usize) -> Result<(), String>;

const FIXES: [(&str, Fix); 7] = [
    ("LARP_WATER_CLOCK", water_clock),
    ("LARP_PHOTO_FLASH", photo_flash),
    ("LARP_FIRST_MOVE", first_move),
    ("LARP_TREES_STAY", trees_stay),
    ("LARP_MANY_DOORS", many_doors),
    ("LARP_NO_MODEL", no_model),
    ("LARP_NAMED_ROOM", named_room),
];

/// Repairs the title of build `blake3_hex` at `base`, but for what a switch leaves alone.
///
/// # Safety
/// `base` is where that image is mapped, and no title code runs yet.
pub unsafe fn install(blake3_hex: &str, base: usize) {
    if !blake3_hex.eq_ignore_ascii_case(BUILD) {
        return;
    }
    let (mut on, mut off) = (Vec::new(), Vec::new());
    for (switch, fix) in FIXES {
        if !larp_core::switch::on_by_default(switch) {
            off.push(switch);
            continue;
        }
        // SAFETY: the caller's: the image is this build's.
        match unsafe { fix(base) } {
            Ok(()) => on.push(switch),
            Err(e) => tracing::warn!("title fixes: {switch}: left as the title has it: {e}"),
        }
    }
    tracing::info!(on = on.join(" "), left_alone = off.join(" "), "title fixes: {} of {}", on.len(), FIXES.len());
}

#[cfg(test)]
mod tests {
    use super::*;
    use larp_core::title_code::{in_file, player_copy};
    use std::time::Duration;

    #[test]
    fn ten_seconds_of_water_take_ten_seconds_at_any_frame_rate() {
        for fps in [30u32, 48, 60, 144, 300] {
            let begins = Instant::now();
            let at = |n: u32| begins + Duration::from_secs(10) * n / (10 * fps);
            let all: f32 = (1..=10 * fps).map(|n| step(Some(at(n - 1)), at(n))).sum();
            assert!((all - 10.0).abs() < 0.02, "{fps}: {all}");
        }
        let now = Instant::now();
        assert_eq!([step(None, now), step(Some(now), now + Duration::from_secs(3)), step(Some(now), now)], [THIRTIETH, THIRTIETH, LEAST]);
    }

    /// What the two passes are given, by stand-ins of theirs.
    #[test]
    fn both_passes_get_the_step() {
        extern "system" fn takes(_: usize, _: usize, _: usize, time: f32) -> u32 {
            time.to_bits()
        }
        extern "system" fn reads(_: usize, _: usize, _: usize, time: *const u32) -> u32 {
            // SAFETY: the test's own number.
            unsafe { *time }
        }
        let mine = 0.0125f32.to_bits();
        FIRST_IS.store(takes as *const () as usize, Relaxed);
        SECOND_IS.store(reads as *const () as usize, Relaxed);
        STEP.store(mine, Relaxed);
        let mut theirs = THIRTIETH.to_bits();
        // SAFETY: the two go on to the stand-ins above with these arguments.
        let got = unsafe {
            let first = std::mem::transmute::<*const (), extern "system" fn(usize, usize, usize, f32) -> u32>(first_pass as *const ());
            let second = std::mem::transmute::<*const (), extern "system" fn(usize, usize, usize, *mut u32) -> u32>(second_pass as *const ());
            [first(1, 2, 3, THIRTIETH), second(1, 2, 3, &mut theirs)]
        };
        assert_eq!((got, theirs), ([mine; 2], mine));
    }

    static COPIES: AtomicU32 = AtomicU32::new(0);

    extern "system" fn copy(argument: usize) {
        assert_eq!(argument, 0x1234, "the title's own argument");
        COPIES.fetch_add(1, Relaxed);
    }

    /// A frame of the title's pass with the flash at `alpha`: whether the photo is copied.
    fn frame(state: &mut [u32], alpha: f32) -> bool {
        state[FLASH_ALPHA / 4] = alpha.to_bits();
        let before = COPIES.load(Relaxed);
        // SAFETY: the test's own code, called as the title's pass calls its copy: aligned, with room for the arguments.
        unsafe {
            std::arch::asm!(
                "push rdi",
                "mov rdi, r10",
                "sub rsp, 0x28",
                "call rax",
                "add rsp, 0x28",
                "pop rdi",
                in("r10") state.as_ptr(),
                in("rax") once_faded as *const () as usize,
                in("rcx") 0x1234usize,
                clobber_abi("system"),
            );
        }
        COPIES.load(Relaxed) != before
    }

    #[test]
    fn the_photo_waits_for_the_flash_and_not_for_ever() {
        PHOTO_IS.store(copy as *const () as usize, Relaxed);
        let mut state = vec![0u32; FLASH_ALPHA / 4 + 1];
        let alphas = (0..30).map(|n| 0.5 - 0.5 * n as f32 * 10.0 / 200.0);
        let taken: Vec<f32> = alphas.filter(|&alpha| frame(&mut state, alpha)).collect();
        assert_eq!(taken.len(), 10, "each frame from the one that shows no flash");
        assert!(taken.iter().all(|&alpha| alpha <= FADED));
        let held = (0..=MOST_FRAMES).take_while(|_| !frame(&mut state, 0.5)).count();
        assert_eq!(held as u32, MOST_FRAMES);
        assert!(!frame(&mut state, 0.5), "and counts anew");
    }

    /// The word the store writes for a drawable that was at `old` and came `way`; what it must leave alone is left alone.
    fn stored(old: [i32; 4], way: u32) -> u32 {
        use windows_sys::Win32::System::Memory::{MEM_COMMIT, MEM_RESERVE, PAGE_EXECUTE_READWRITE, VirtualAlloc};
        // SAFETY: a page of the test's own, never freed, longer than the code.
        let code = unsafe {
            let page = VirtualAlloc(std::ptr::null(), 0x1000, MEM_COMMIT | MEM_RESERVE, PAGE_EXECUTE_READWRITE);
            assert!(!page.is_null());
            std::ptr::copy_nonoverlapping(STORE.as_ptr(), page.cast(), STORE.len());
            page as usize
        };
        let mut matrix = [0i32; 16];
        matrix[12..16].copy_from_slice(&old);
        let mut drawable = [0xAAAA_AAAAu32; 0x100 / 4];
        for flags in [0x202u64, 0x202 | 0x8D5] {
            let (mut a, mut after) = (u64::from(way) | 0x55 << 32, flags);
            let (mut old, mut it) = (matrix.as_ptr() as u64, drawable.as_mut_ptr() as u64);
            // SAFETY: the page's code reads the matrix, writes the drawable and returns.
            unsafe {
                std::arch::asm!(
                    "push {flags}", "popfq", "call {code}", "pushfq", "pop {flags}",
                    code = in(reg) code, flags = inout(reg) after,
                    inout("rax") a, inout("rsi") old, inout("rdi") it,
                );
            }
            assert_eq!((a, old, it), (u64::from(way) | 0x55 << 32, matrix.as_ptr() as u64, drawable.as_ptr() as u64));
            assert_eq!(after & 0x8D5, flags & 0x8D5, "the flags of a comparison");
        }
        assert!(drawable.iter().enumerate().all(|(i, v)| i == 0xF4 / 4 || *v == 0xAAAA_AAAA));
        drawable[0xF4 / 4]
    }

    #[test]
    fn a_first_place_is_no_way_and_real_ways_stay() {
        assert_eq!([stored([0; 4], 5), stored([0; 4], FAR | 1), stored([12, 17, 66, 1], FAR)], [0; 3]);
        for old in [[12, 17, 66, 1], [7, 0, 0, 0], [0, -7, 0, 0], [0, 0, 7, 0], [0, 0, 0, 0x1_0000]] {
            for way in [0, 5, FAR - 1] {
                assert_eq!(stored(old, way), way, "from {old:?}");
            }
        }
    }

    #[test]
    fn other_numbers_of_trees_are_left_alone() {
        for (stands, stays) in [(TREES_STOCK, false), ([1.0, 1.0, 1.5, 3.0], true)] {
            let image: [f32; 4] = stands;
            let base = (&raw const image as usize).wrapping_sub(TREE_FACTORS);
            // SAFETY: the test's own numbers, where the fix looks for the title's.
            let done = unsafe { larp_loader::patch(base.wrapping_add(TREE_FACTORS), &factors(TREES_STOCK), &factors([1.0; 4])) };
            assert_eq!(done.is_err(), stays);
            // SAFETY: as above, read anew.
            assert_eq!(unsafe { (&raw const image).read_volatile() }, if stays { stands } else { [1.0; 4] });
        }
    }

    /// With the player's own copy at `LARP_GAME_DIR`; skipped without. It is only read.
    #[test]
    fn every_place_is_in_the_title() {
        let Some(file) = player_copy() else { return };
        let at = |rva: usize, len: usize| in_file(&file, rva, len).expect("in the file");
        for site in [WATERS, WATER_FIRST, WATER_SECOND, PHOTO] {
            assert_eq!(at(site.rva, 5), site.bytes(), "{:#x}", site.rva);
        }
        let codes = [FLASH, WAY_STORED, MODEL_ASKED, MODEL_ANSWERS, MODEL_NONE, NAMED_ASKS];
        for (rva, code) in codes.into_iter().chain(DOORS).chain(DOORS_READ.map(|(at, _)| at)) {
            assert!(code.is(at(rva, code.length())), "{rva:#x}");
        }
        assert_eq!(at(FLASH.0, 8)[4..], (FLASH_ALPHA as u32 - 12).to_le_bytes(), "four floats, the alpha the last");
        assert_eq!(at(TREE_FACTORS, 16), factors(TREES_STOCK));
        for ((_, code), new) in DOORS_READ {
            assert_eq!(code.length(), new.len());
        }
        assert!(NAMED_PLACES > 40_000 && NAMED_PLACES < 0xFFFE, "0xfffe ends the list of free places");
    }
}
