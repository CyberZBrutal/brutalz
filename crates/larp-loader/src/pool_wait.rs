//! A thread that asks a frame pool for memory before the pools are set up waits for them (Series 1.0.2.1).
//! On by default, as the alternative is a certain stop at the start. `LARP_POOL_WAIT=0` leaves the stop.
//!
//! The title's six frame pools keep what they have left in one word each (title+0x77ae340: the low mark in its
//! low half, the high one above). The set-up (title+0xcc8570) writes the words on one thread while others already
//! run. An allocation (title+0x31e30) that comes first reads 0, which is a pool with no room, and ends at the
//! `int3` of a full pool (title+0x31f50). The set-up writes the rest of the pool right after its word: its base,
//! its offset and its first buffer.
//!
//! The thread waits here until all of those are there, a millisecond at a time and 10 s at most. The title takes
//! a lock right before the `int3` and gives it back right behind it (`larp_recomp`'s copy of the function has the
//! same lock), so the thread goes on behind the `int3`: the lock is given back, the title's compare against the 0
//! it read fails, and it begins anew with the word as it is. Going back to the read of the word instead, as the
//! first versions of this do, would leave that lock held for good. `rbx` holds what the title worked out of the
//! pool's other fields before they were there: it is worked out again.
//!
//! A pool that is set up and full is left to the title. The code is compared when this is armed and at each stop.
//!
//! From clancy-larp by ka1qux (`crates/clancy-loader/src/frame_pools.rs`). The cause was first found in Darner by
//! trustno1-coder (`94172d25ee`). Both are GPL-3.0-or-later.

use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering::Relaxed};
use std::time::{Duration, Instant};

use windows_sys::Win32::Foundation::{EXCEPTION_BREAKPOINT, GetLastError, SetLastError};
use windows_sys::Win32::System::Diagnostics::Debug::{CONTEXT, EXCEPTION_RECORD};

/// The build the offsets are of.
const TITLE_HASH: &str = "b99f876b74d4a77f03af5f878223b27bd647b5c35a79d5decd9f716504239e93";

/// The read of a pool's word: `lea rax, [WORDS]`, `mov r14, [rax+r12*8]`.
const READ: usize = 0x3_1ee0;
const READ_CODE: [u8; 11] = [0x48, 0x8d, 0x05, 0x59, 0xc4, 0x77, 0x07, 0x4e, 0x8b, 0x34, 0xe0];
/// `mov rcx, rbp`, `call title+0x4b40` (takes the lock), `int3`, `mov rcx, rbp`, `call title+0x4d9dab0` (gives it
/// back), `jmp title+0x31f1e` (the compare).
const LOCK: usize = 0x3_1f48;
const LOCK_CODE: [u8; 19] = [
    0x48, 0x89, 0xe9, 0xe8, 0xf0, 0x2b, 0xfd, 0xff, 0xcc, 0x48, 0x89, 0xe9, 0xe8, 0x57, 0xbb, 0xd6, 0x04, 0xeb, 0xc3,
];
/// The `int3` in it, and the place behind it.
const STOP: usize = LOCK + 8;
const GOES_ON: usize = STOP + 1;

const POOLS: u64 = 6;
/// By pool: its word; how many buffers it has and its offset (`u32`); its base; its first buffer (three a pool).
/// The last three are `larp_recomp`'s `POOL_BIAS_RVA`, `POOL_BASE_RVA` and `POOL_SUB_BASE_RVA`.
const WORDS: usize = 0x77a_e340;
const COUNTS: usize = 0x77a_e280;
const OFFSETS: usize = 0x77a_e2a0;
const BASES: usize = 0x77a_e310;
const BUFFERS: usize = 0x77a_e1d0;

/// The longest wait; the title then stops where it did.
const MOST: Duration = Duration::from_secs(10);

/// The mapped image, or 0 if it is not the known one or this is off.
static BASE: AtomicUsize = AtomicUsize::new(0);
static WAITED: AtomicU64 = AtomicU64::new(0);

/// Arms the wait for the known image; `false` if it is another one or its code is not the code expected. Call
/// before running title code, with the original title hash and mapped base.
pub fn enable_pool_wait(hash: &str, base: usize) -> bool {
    let on = hash == TITLE_HASH && known(base);
    BASE.store(if on { base } else { 0 }, Relaxed);
    on
}

/// The `N` bytes at `at`, if they are readable.
fn read<const N: usize>(at: usize) -> Option<[u8; N]> {
    // SAFETY: `N` bytes at `at` are committed readable memory.
    crate::crash::readable(at, N).then(|| unsafe { (at as *const [u8; N]).read_unaligned() })
}

fn known(base: usize) -> bool {
    base != 0
        && base.checked_add(READ).and_then(read) == Some(READ_CODE)
        && base.checked_add(LOCK).and_then(read) == Some(LOCK_CODE)
}

/// For the exception handler: `true` if `ctx` now goes on past the stop. `false` leaves everything as it was.
pub(crate) fn recover(fault: &EXCEPTION_RECORD, ctx: &mut CONTEXT) -> bool {
    let base = BASE.load(Relaxed);
    if base == 0 || fault.ExceptionCode != EXCEPTION_BREAKPOINT {
        return false;
    }
    // SAFETY: this thread's last error, which the title must not see change.
    let last = unsafe { GetLastError() };
    let pool = ctx.R12;
    let waited = wait(base, fault, ctx, MOST, || std::thread::sleep(Duration::from_millis(1)));
    if let Some(waited) = waited {
        let times = WAITED.fetch_add(1, Relaxed) + 1;
        if times.is_power_of_two() {
            tracing::warn!(
                pool,
                waited_ms = waited.as_secs_f64() * 1e3,
                times,
                "frame pools: a thread asked for memory before the set-up; it waited and goes on (LARP_POOL_WAIT)"
            );
        }
    }
    // SAFETY: as above.
    unsafe { SetLastError(last) };
    waited.is_some()
}

/// How long it waited. `None`, with `ctx` as it was, for any other stop and for a pool not set up within `most`.
fn wait(
    base: usize,
    fault: &EXCEPTION_RECORD,
    ctx: &mut CONTEXT,
    most: Duration,
    mut pause: impl FnMut(),
) -> Option<Duration> {
    // Windows reports the `int3` itself, some others the byte behind it.
    let stops = |at: usize| at == base + STOP || at == base + GOES_ON;
    if fault.ExceptionFlags != 0
        || !stops(fault.ExceptionAddress as usize)
        || !stops(ctx.Rip as usize)
        // A word that was there is a pool with no room.
        || ctx.R14 != 0
        || ctx.R12 >= POOLS
        || !known(base)
    {
        return None;
    }
    let pool = ctx.R12 as usize;
    let long = |at: usize| read(base + at).map(u64::from_le_bytes);
    let short = |at: usize| read(base + at).map(|bytes| u64::from(u32::from_le_bytes(bytes)));
    // The base is written after the word: with a base and no word, the pool is one that was used up.
    if long(BASES + 8 * pool)? != 0 && long(WORDS + 8 * pool)? == 0 {
        return None;
    }
    let began = Instant::now();
    loop {
        let (start, first) = (long(BASES + 8 * pool)?, long(BUFFERS + 24 * pool)?);
        if long(WORDS + 8 * pool)? != 0 && start != 0 && (first != 0 || short(COUNTS + 4 * pool)? == 0) {
            // Once more, for the offset of a pool that has no buffer to tell that it is there.
            pause();
            ctx.Rbx = short(OFFSETS + 4 * pool)?.wrapping_add(start).wrapping_sub(first);
            (ctx.R14, ctx.R15, ctx.Rip) = (0, 0, (base + GOES_ON) as u64);
            return Some(began.elapsed());
        }
        if began.elapsed() >= most {
            return None;
        }
        pause();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_titles_code_leads_to_these_places() {
        let rel = |code: &[u8], at: usize| i32::from_le_bytes(code[at..at + 4].try_into().unwrap()) as isize;
        assert_eq!((READ + 7).wrapping_add_signed(rel(&READ_CODE, 3)), WORDS);
        assert_eq!(LOCK_CODE[STOP - LOCK], 0xcc);
        assert_eq!((LOCK + 8).wrapping_add_signed(rel(&LOCK_CODE, 4)), 0x4b40, "the lock taken");
        assert_eq!((LOCK + 17).wrapping_add_signed(rel(&LOCK_CODE, 13)), 0x4d9_dab0, "and given back");
        assert_eq!((LOCK + 19).wrapping_add_signed(LOCK_CODE[18] as i8 as isize), 0x3_1f1e, "the compare");
    }

    /// An image with the title's code at its places and nothing else.
    fn image() -> Vec<u8> {
        let mut image = vec![0u8; WORDS + 8 * POOLS as usize];
        image[READ..READ + READ_CODE.len()].copy_from_slice(&READ_CODE);
        image[LOCK..LOCK + LOCK_CODE.len()].copy_from_slice(&LOCK_CODE);
        image
    }

    fn stopped(base: usize, pool: u64) -> (CONTEXT, EXCEPTION_RECORD) {
        // SAFETY: plain data.
        let (mut ctx, mut fault): (CONTEXT, EXCEPTION_RECORD) = unsafe { std::mem::zeroed() };
        (ctx.Rip, ctx.R12, ctx.R15, ctx.Rbx) = ((base + STOP) as u64, pool, 0x100, 5);
        fault.ExceptionCode = EXCEPTION_BREAKPOINT;
        fault.ExceptionAddress = (base + STOP) as *mut _;
        (ctx, fault)
    }

    #[test]
    fn a_thread_waits_for_the_whole_pool_and_goes_on_where_the_lock_is_given_back() {
        let mut image = image();
        let base = image.as_mut_ptr() as usize;
        // SAFETY (each call): inside the image, which nothing else uses meanwhile.
        let put = |at: usize, value: u64| unsafe { ((base + at) as *mut u64).write_unaligned(value) };
        // SAFETY: as above.
        let put32 = |at: usize, value: u32| unsafe { ((base + at) as *mut u32).write_unaligned(value) };
        let (mut ctx, fault) = stopped(base, 1);
        // Nobody sets it up: the crash report's, with nothing changed.
        assert!(wait(base, &fault, &mut ctx, Duration::ZERO, || panic!("no wait here")).is_none());
        assert_eq!((ctx.Rip, ctx.R14, ctx.R15, ctx.Rbx), ((base + STOP) as u64, 0, 0x100, 5));

        put32(COUNTS + 4, 2);
        let mut pauses = 0;
        let waited = wait(base, &fault, &mut ctx, MOST, || {
            pauses += 1;
            // As the set-up writes them, another pool's word first.
            match pauses {
                1 => put(WORDS + 16, 1 << 54),
                2 => put(WORDS + 8, 1 << 54),
                3 => put(BASES + 8, 0x7000),
                4 => put32(OFFSETS + 4, 0x30),
                5 => put(BUFFERS + 24, 0x1000),
                _ => {}
            }
        });
        assert!(waited.is_some());
        assert_eq!((pauses, ctx.Rip, ctx.R14, ctx.R15), (6, (base + GOES_ON) as u64, 0, 0));
        assert_eq!(ctx.Rbx, 0x30 + 0x7000 - 0x1000);
    }

    #[test]
    fn any_other_stop_is_left_to_the_title() {
        let mut image = image();
        let base = image.as_mut_ptr() as usize;
        // SAFETY (each call): inside the image, which nothing else uses meanwhile.
        let put = |at: usize, value: u64| unsafe { ((base + at) as *mut u64).write_unaligned(value) };
        put(BASES + 8, 0x7000);
        put(BUFFERS + 24, 0x1000);
        let left = |change: &dyn Fn(&mut CONTEXT, &mut EXCEPTION_RECORD)| {
            let (mut ctx, mut fault) = stopped(base, 1);
            change(&mut ctx, &mut fault);
            let before = (ctx.Rip, ctx.R14, ctx.R15, ctx.Rbx);
            let left = wait(base, &fault, &mut ctx, MOST, || {}).is_none();
            left && before == (ctx.Rip, ctx.R14, ctx.R15, ctx.Rbx)
        };
        assert!(left(&|_, _| {}), "used up to the last byte");
        put(WORDS + 8, 1 << 54);
        assert!(!left(&|_, _| {}), "set up meanwhile: this one goes on");
        assert!(left(&|ctx, _| ctx.R14 = 7), "set up and full");
        assert!(left(&|ctx, _| ctx.R12 = POOLS), "no pool of that number");
        assert!(left(&|_, fault| fault.ExceptionFlags = 1), "not to be continued");
        assert!(left(&|_, fault| fault.ExceptionAddress = (base + STOP - 1) as *mut _), "another place");
        assert!(left(&|ctx, _| ctx.Rip = (base + LOCK) as u64), "another place");
        assert!(!left(&|ctx, fault| {
            ctx.Rip = (base + GOES_ON) as u64;
            fault.ExceptionAddress = (base + GOES_ON) as *mut _;
        }), "reported past itself");
    }

    /// [`enable_pool_wait`]'s image is the process's: one test at a time.
    static ARMED: std::sync::Mutex<()> = std::sync::Mutex::new(());

    /// The title's own bytes run into their `int3` on a thread, under the layer's exception handler, while another
    /// thread sets the pool up. Its two calls and its compare are stand-ins that show who has the lock.
    #[test]
    fn a_real_stop_goes_on_with_the_lock_given_back() {
        use windows_sys::Win32::System::Diagnostics::Debug::{
            AddVectoredExceptionHandler, RemoveVectoredExceptionHandler,
        };
        use windows_sys::Win32::System::Memory::{
            MEM_COMMIT, MEM_RELEASE, MEM_RESERVE, PAGE_EXECUTE_READWRITE, VirtualAlloc, VirtualFree,
        };
        const ENTRY: usize = 0x1000;
        // The registers as the title has them at the stop, `rbp` the lock (the argument), and on to `LOCK`.
        let mut entry = vec![0x53, 0x55, 0x41, 0x54, 0x41, 0x56, 0x41, 0x57]; // push rbx, rbp, r12, r14, r15
        entry.extend([0x48, 0x83, 0xec, 0x20]); // sub rsp, 0x20
        entry.extend([0x41, 0xbc, 1, 0, 0, 0]); // mov r12d, 1
        entry.extend([0x45, 0x31, 0xf6]); // xor r14d, r14d
        entry.extend([0x41, 0xbf, 0, 1, 0, 0]); // mov r15d, 0x100
        entry.extend([0xbb, 5, 0, 0, 0]); // mov ebx, 5
        entry.extend([0x48, 0x89, 0xcd, 0xe9]); // mov rbp, rcx; jmp LOCK
        entry.extend(((LOCK - (ENTRY + entry.len() + 4)) as i32).to_le_bytes());
        // At the compare: `rbx + r14 + r15` returned.
        let compare = [
            0x48, 0x89, 0xd8, 0x4c, 0x01, 0xf0, 0x4c, 0x01, 0xf8, // mov rax, rbx; add rax, r14; add rax, r15
            0x48, 0x83, 0xc4, 0x20, 0x41, 0x5f, 0x41, 0x5e, 0x41, 0x5c, 0x5d, 0x5b, 0xc3,
        ];
        let _one = ARMED.lock().unwrap_or_else(|e| e.into_inner());
        // SAFETY: a new region of its own; every write below is inside it, and it is freed after the last use.
        unsafe {
            let size = WORDS + 0x1000;
            let at = VirtualAlloc(std::ptr::null(), size, MEM_RESERVE | MEM_COMMIT, PAGE_EXECUTE_READWRITE);
            assert!(!at.is_null());
            let base = at as usize;
            let code = |at: usize, bytes: &[u8]| {
                ((base + at) as *mut u8).copy_from_nonoverlapping(bytes.as_ptr(), bytes.len());
            };
            code(READ, &READ_CODE);
            code(LOCK, &LOCK_CODE);
            code(ENTRY, &entry);
            code(0x3_1f1e, &compare);
            code(0x4b40, &[0xff, 0x01, 0xff, 0x41, 0x04, 0xc3]); // inc [rcx]; inc [rcx+4]; ret
            code(0x4d9_dab0, &[0xff, 0x09, 0xc3]); // dec [rcx]; ret
            ((base + COUNTS + 4) as *mut u32).write(2);
            assert!(enable_pool_wait(TITLE_HASH, base));
            let handler = AddVectoredExceptionHandler(1, Some(crate::crash::handler));

            let lock = [std::sync::atomic::AtomicU32::new(0), std::sync::atomic::AtomicU32::new(0)];
            let began = Instant::now();
            let got = std::thread::scope(|s| {
                s.spawn(|| {
                    let pause = || std::thread::sleep(Duration::from_millis(15));
                    let put = |at: usize, value: u64| ((base + at) as *mut u64).write_volatile(value);
                    pause();
                    put(WORDS + 8, 1 << 54);
                    pause();
                    put(BASES + 8, 0x7000);
                    ((base + OFFSETS + 4) as *mut u32).write_volatile(0x30);
                    pause();
                    put(BUFFERS + 24, 0x1000);
                });
                let run: extern "system" fn(*const u32) -> u64 = std::mem::transmute(base + ENTRY);
                run(lock.as_ptr().cast())
            });

            RemoveVectoredExceptionHandler(handler);
            BASE.store(0, Relaxed);
            VirtualFree(at, 0, MEM_RELEASE);
            assert_eq!(got, 0x30 + 0x7000 - 0x1000, "rbx worked out again, r14 and r15 empty");
            assert_eq!([lock[0].load(Relaxed), lock[1].load(Relaxed)], [0, 1], "taken once and given back");
            assert!(began.elapsed() >= Duration::from_millis(40), "it waited for the whole pool");
        }
    }

    #[test]
    fn it_is_armed_for_the_known_code_alone_and_answers_the_handler_only_then() {
        let _one = ARMED.lock().unwrap_or_else(|e| e.into_inner());
        let mut image = image();
        let base = image.as_mut_ptr() as usize;
        // SAFETY (each call): inside the image, which nothing else uses meanwhile.
        let put = |at: usize, value: u64| unsafe { ((base + at) as *mut u64).write_unaligned(value) };
        (put(WORDS + 8, 1 << 54), put(BASES + 8, 0x7000), put(BUFFERS + 24, 0x1000));
        let (mut ctx, mut fault) = stopped(base, 1);
        assert!(!enable_pool_wait("another build", base) && !recover(&fault, &mut ctx));
        assert!(!enable_pool_wait(TITLE_HASH, 0) && !recover(&fault, &mut ctx));
        assert!(enable_pool_wait(TITLE_HASH, base));
        fault.ExceptionCode = windows_sys::Win32::Foundation::EXCEPTION_ACCESS_VIOLATION;
        assert!(!recover(&fault, &mut ctx));
        fault.ExceptionCode = EXCEPTION_BREAKPOINT;
        assert!(recover(&fault, &mut ctx));
        assert_eq!(ctx.Rip, (base + GOES_ON) as u64);
        image[STOP] = 0x90;
        assert!(!enable_pool_wait(TITLE_HASH, base));
        assert_eq!(BASE.load(Relaxed), 0);
    }
}
