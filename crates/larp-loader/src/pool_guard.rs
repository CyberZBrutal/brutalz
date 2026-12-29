//! Three places where the title (Series 1.0.2.1) ends itself although it can go on. `LARP_POOL_GUARD=0` turns them
//! off.
//!
//! 1. Frame pools (title+0x31f50). At startup a thread can take from one of the six frame pools before the title's
//!    own set-up (+0xcc8570) has written the pool's state, and meets a breakpoint. The thread waits for the state
//!    and goes on behind the read of it. A pool that was set up and is full is left alone.
//! 2. The frame stall watchdog (title+0x2279daa): after some slow frames none of its jobs explains, it breaks for a
//!    debugger and then jumps to its normal return. The break is stepped over.
//! 3. An entry of a script's list that is not there (title+0x3de39f1). The interpreter answers 0 for an entry past a
//!    list's end; a missing list gets the same answer.
//!
//! The handler only counts: [`pool_guard_notice`] has a normal thread say it.
//!
//! From Vodka Continued 1.1.3 (its commit 2bfc261 by Sanjxz), ported there from Darner by trustno1-coder. All are
//! GPL-3.0-or-later.

use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::time::{Duration, Instant};

use windows_sys::Win32::Foundation::{EXCEPTION_ACCESS_VIOLATION, EXCEPTION_BREAKPOINT};
use windows_sys::Win32::System::Diagnostics::Debug::{CONTEXT, EXCEPTION_RECORD};

use crate::script_guard::{TITLE_HASH, has, word};

/// The break of the pools' "no room", and the read of a pool's state.
const POOL_BREAK: (usize, [u8; 5]) = (0x31f50, [0xcc, 0x48, 0x89, 0xe9, 0xe8]);
const POOL_READ: (usize, [u8; 11]) = (0x31ee0, [0x48, 0x8d, 0x05, 0x59, 0xc4, 0x77, 0x07, 0x4e, 0x8b, 0x34, 0xe0]);
/// Where the function goes on with the state in `r14`, and the six states.
const POOL_GOES_ON: usize = 0x31ef4;
const POOL_STATES: usize = 0x77a_e340;
const POOL_WAIT: Duration = Duration::from_secs(10);

/// `int3; jmp short`.
const STALL_BREAK: (usize, [u8; 2]) = (0x227_9daa, [0xcc, 0xeb]);

/// `cmp edx,[rax+8]; jae +0x11; imul edx,[rax+16]`: the list's length, read for an entry.
const LIST: (usize, [u8; 9]) = (0x3de_39f1, [0x3b, 0x50, 0x08, 0x73, 0x11, 0x0f, 0xaf, 0x50, 0x10]);
/// Where the interpreter goes on after an entry.
const AFTER_LIST: (usize, [u8; 10]) = (0x3de_82f7, [0x49, 0x83, 0x45, 0, 0xf8, 0xe9, 0x24, 0x13, 0, 0]);

static GUARDED_BASE: AtomicUsize = AtomicUsize::new(0);

/// Pools waited for, pools that never came, breaks stepped over, list entries answered; the longest wait in ms.
static COUNTS: [AtomicU64; 4] = [const { AtomicU64::new(0) }; 4];
static LONGEST_WAIT_MS: AtomicU64 = AtomicU64::new(0);

/// Arms the guard for the known image. Call before running title code, with the original title hash and mapped base.
pub fn enable_pool_guard(hash: &str, base: usize) -> bool {
    let on = hash == TITLE_HASH
        && base != 0
        && has(base, POOL_BREAK.0, POOL_BREAK.1)
        && has(base, POOL_READ.0, POOL_READ.1)
        && has(base, STALL_BREAK.0, STALL_BREAK.1)
        && list_code(base);
    GUARDED_BASE.store(if on { base } else { 0 }, Ordering::Relaxed);
    on
}

fn list_code(base: usize) -> bool {
    has(base, LIST.0, LIST.1) && has(base, AFTER_LIST.0, AFTER_LIST.1)
}

/// What a normal thread should log, if there is something new: the first eight of a kind, then each doubling.
pub fn pool_guard_notice() -> Option<String> {
    static SAID: [AtomicU64; 4] = [const { AtomicU64::new(0) }; 4];
    let counts: [u64; 4] = std::array::from_fn(|i| COUNTS[i].load(Ordering::Relaxed));
    let new = SAID.iter().zip(counts).any(|(said, n)| {
        let said = said.load(Ordering::Relaxed);
        n > said && (said < 8 || n >= 2 * said)
    });
    if !new {
        return None;
    }
    for (said, n) in SAID.iter().zip(counts) {
        said.store(n, Ordering::Relaxed);
    }
    let [waited, never, breaks, entries] = counts;
    Some(format!(
        "pool guard: frame pools waited for {waited} times (at most {} ms), never set up {never}, stall breaks stepped \
         over {breaks}, entries of missing script lists answered {entries}",
        LONGEST_WAIT_MS.load(Ordering::Relaxed)
    ))
}

/// For the exception handler: `true` if `ctx` now goes on past the fault. `false` leaves everything as it was.
pub(crate) fn recover(fault: &EXCEPTION_RECORD, ctx: &mut CONTEXT) -> bool {
    let base = GUARDED_BASE.load(Ordering::Relaxed);
    if base == 0 {
        return false;
    }
    let Some((kind, goes_on)) = recover_for(base, fault, ctx, POOL_WAIT) else { return false };
    COUNTS[kind].fetch_add(1, Ordering::Relaxed);
    goes_on
}

/// Which of [`COUNTS`] the fault counts as, and whether `ctx` was changed to go on.
fn recover_for(base: usize, fault: &EXCEPTION_RECORD, ctx: &mut CONTEXT, most: Duration) -> Option<(usize, bool)> {
    let at = (fault.ExceptionAddress as usize).checked_sub(base)?;
    match (fault.ExceptionCode, at) {
        (EXCEPTION_BREAKPOINT, rva) if rva == POOL_BREAK.0 => {
            // A state that was read as written is a pool with no room: the title's own matter.
            let pool = ctx.R12 as usize;
            if ctx.R14 != 0
                || pool >= 6
                || !has(base, POOL_BREAK.0, POOL_BREAK.1)
                || !has(base, POOL_READ.0, POOL_READ.1)
            {
                return None;
            }
            let began = Instant::now();
            let state = written(|| word(base + POOL_STATES + pool * 8), most);
            LONGEST_WAIT_MS.fetch_max(began.elapsed().as_millis() as u64, Ordering::Relaxed);
            let Some(state) = state else { return Some((1, false)) };
            ctx.R14 = state as u64;
            ctx.Rip = (base + POOL_GOES_ON) as u64;
            Some((0, true))
        }
        (EXCEPTION_BREAKPOINT, rva) if rva == STALL_BREAK.0 => {
            if !has(base, STALL_BREAK.0, STALL_BREAK.1) {
                return None;
            }
            ctx.Rip = (base + STALL_BREAK.0 + 1) as u64;
            Some((2, true))
        }
        (EXCEPTION_ACCESS_VIOLATION, rva) if rva == LIST.0 => {
            let place = ctx.Rcx as usize;
            let sound = fault.ExceptionFlags == 0
                && fault.NumberParameters == 2
                && fault.ExceptionInformation[..2] == [0, 8]
                && ctx.Rip as usize == base + LIST.0
                && ctx.Rax == 0
                && list_code(base)
                // The stack's top is two slots above the list's, which holds 0 already: the answer's place.
                && word(ctx.R13 as usize)? == place.checked_add(16)?
                && word(place)? == 0;
            if !sound {
                return None;
            }
            ctx.Rip = (base + AFTER_LIST.0) as u64;
            Some((3, true))
        }
        _ => None,
    }
}

/// A pool's state once it is written (not 0), asked each millisecond for at most `most`.
fn written(state: impl Fn() -> Option<usize>, most: Duration) -> Option<usize> {
    let began = Instant::now();
    loop {
        match state()? {
            0 if began.elapsed() < most => std::thread::sleep(Duration::from_millis(1)),
            0 => return None,
            now => return Some(now),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn image() -> Vec<u8> {
        let mut image = vec![0u8; POOL_STATES + 64];
        image[POOL_BREAK.0..][..5].copy_from_slice(&POOL_BREAK.1);
        image[POOL_READ.0..][..11].copy_from_slice(&POOL_READ.1);
        image[STALL_BREAK.0..][..2].copy_from_slice(&STALL_BREAK.1);
        image[LIST.0..][..9].copy_from_slice(&LIST.1);
        image[AFTER_LIST.0..][..10].copy_from_slice(&AFTER_LIST.1);
        image
    }

    fn fault(code: i32, at: usize) -> (EXCEPTION_RECORD, CONTEXT) {
        // SAFETY: the Windows structs contain integral fields, pointers and byte arrays.
        let (mut fault, mut ctx): (EXCEPTION_RECORD, CONTEXT) = unsafe { std::mem::zeroed() };
        fault.ExceptionCode = code;
        fault.ExceptionAddress = at as *mut _;
        ctx.Rip = at as u64;
        (fault, ctx)
    }

    const SHORT: Duration = Duration::from_millis(5);

    #[test]
    fn a_pool_asked_before_its_set_up_goes_on_and_a_full_one_does_not() {
        let mut image = image();
        let base = image.as_ptr() as usize;
        let (record, mut ctx) = fault(EXCEPTION_BREAKPOINT, base + POOL_BREAK.0);
        ctx.R12 = 1;
        assert_eq!(recover_for(base, &record, &mut ctx, SHORT), Some((1, false)));
        assert_eq!(ctx.Rip as usize, base + POOL_BREAK.0);
        image[POOL_STATES + 8..][..8].copy_from_slice(&0x40u64.to_le_bytes());
        std::hint::black_box(&mut image);
        assert_eq!(recover_for(base, &record, &mut ctx, SHORT), Some((0, true)));
        assert_eq!((ctx.Rip as usize, ctx.R14), (base + POOL_GOES_ON, 0x40));
        // Full (a state was read), no such pool, other code.
        let (record, mut ctx) = fault(EXCEPTION_BREAKPOINT, base + POOL_BREAK.0);
        ctx.R14 = 0x40;
        assert_eq!(recover_for(base, &record, &mut ctx, SHORT), None);
        (ctx.R14, ctx.R12) = (0, 6);
        assert_eq!(recover_for(base, &record, &mut ctx, SHORT), None);
        ctx.R12 = 1;
        image[POOL_READ.0] ^= 1;
        std::hint::black_box(&mut image);
        assert_eq!(recover_for(base, &record, &mut ctx, SHORT), None);
    }

    #[test]
    fn the_wait_ends_when_the_state_comes() {
        let state = AtomicUsize::new(0);
        std::thread::scope(|s| {
            s.spawn(|| {
                std::thread::sleep(Duration::from_millis(20));
                state.store(9, Ordering::Release);
            });
            assert_eq!(written(|| Some(state.load(Ordering::Acquire)), Duration::from_secs(5)), Some(9));
        });
        assert_eq!(written(|| None, Duration::from_secs(5)), None);
    }

    #[test]
    fn the_stall_break_is_stepped_over_and_no_other() {
        let mut image = image();
        let base = image.as_ptr() as usize;
        let (record, mut ctx) = fault(EXCEPTION_BREAKPOINT, base + STALL_BREAK.0);
        assert_eq!(recover_for(base, &record, &mut ctx, SHORT), Some((2, true)));
        assert_eq!(ctx.Rip as usize, base + STALL_BREAK.0 + 1);
        let (record, mut ctx) = fault(EXCEPTION_BREAKPOINT, base + STALL_BREAK.0 + 0x100);
        assert_eq!(recover_for(base, &record, &mut ctx, SHORT), None);
        image[STALL_BREAK.0 + 1] = 0xe8;
        std::hint::black_box(&mut image);
        let (record, mut ctx) = fault(EXCEPTION_BREAKPOINT, base + STALL_BREAK.0);
        assert_eq!(recover_for(base, &record, &mut ctx, SHORT), None);
    }

    #[test]
    fn an_entry_of_a_missing_list_is_zero() {
        let image = image();
        let base = image.as_ptr() as usize;
        let mut stack = [7usize, 0, 3, 9];
        let top = [stack.as_ptr() as usize + 24];
        let (mut record, mut ctx) = fault(EXCEPTION_ACCESS_VIOLATION, base + LIST.0);
        record.NumberParameters = 2;
        record.ExceptionInformation[1] = 8;
        ctx.R13 = top.as_ptr() as u64;
        ctx.Rcx = stack.as_ptr() as u64 + 8;
        ctx.Rax = 8;
        assert_eq!(recover_for(base, &record, &mut ctx, SHORT), None);
        ctx.Rax = 0;
        stack[1] = 1;
        std::hint::black_box(&mut stack);
        assert_eq!(recover_for(base, &record, &mut ctx, SHORT), None);
        stack[1] = 0;
        std::hint::black_box(&mut stack);
        assert_eq!(recover_for(base, &record, &mut ctx, SHORT), Some((3, true)));
        assert_eq!(ctx.Rip as usize, base + AFTER_LIST.0);
    }

    #[test]
    fn only_the_known_image_arms_it() {
        assert!(!enable_pool_guard("other", image().as_ptr() as usize));
        assert!(!enable_pool_guard(TITLE_HASH, 0));
    }
}
