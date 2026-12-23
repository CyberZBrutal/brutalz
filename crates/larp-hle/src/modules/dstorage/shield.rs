//! Two storage readers ahead of the title's own threads while they serve a read it is in a hurry
//! for (`LARP_DSTORAGE_SHIELD`). They share 60 ms of work in any 100 ms, the time in the file read
//! itself not counted. Past that a read runs as before, at normal priority.
//!
//! From VODKA v0.9.1 (`dstorage/shield.rs`), without what protects its reports.

use std::cell::Cell;
use std::collections::VecDeque;
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

const LIMIT: Duration = Duration::from_millis(60);
const WINDOW: Duration = Duration::from_millis(100);
/// The readers it may lift.
pub(super) const READERS: usize = 2;

pub(crate) fn on() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| std::env::var("LARP_DSTORAGE_SHIELD").is_ok_and(|v| v.trim() == "1"))
}

struct Budget {
    spent: Duration,
    charges: VecDeque<(Instant, Duration)>,
}

impl Budget {
    fn available(&mut self, now: Instant) -> bool {
        while let Some(&(end, cost)) = self.charges.front() {
            if now.saturating_duration_since(end) < WINDOW {
                break;
            }
            self.charges.pop_front();
            self.spent -= cost;
        }
        self.spent < LIMIT
    }

    fn charge(&mut self, now: Instant, cost: Duration) {
        self.spent += cost;
        self.charges.push_back((now, cost));
    }
}

static BUDGET: Mutex<Budget> = Mutex::new(Budget { spent: Duration::ZERO, charges: VecDeque::new() });

thread_local! {
    /// This reader is lifted: the time it spent in file reads since.
    static FILE: Cell<Option<Duration>> = const { Cell::new(None) };
}

/// Runs a synchronous file read: a lifted reader only waits in it.
#[inline]
pub(super) fn file_read<T>(read: impl FnOnce() -> T) -> T {
    let Some(file) = FILE.get() else { return read() };
    let before = Instant::now();
    let result = read();
    FILE.set(Some(file + before.elapsed()));
    result
}

/// The reader is lifted until it is dropped (also by an unwind). The caller sets its priority after.
pub(super) struct Guard {
    since: Instant,
    _here: std::marker::PhantomData<*mut ()>,
}

/// `None` with the budget spent, or if the system refuses.
#[cfg(windows)]
pub(super) fn raise() -> Option<Guard> {
    use windows_sys::Win32::System::Threading::THREAD_PRIORITY_HIGHEST;
    let since = Instant::now();
    if !BUDGET.lock().unwrap_or_else(|e| e.into_inner()).available(since) || !set(THREAD_PRIORITY_HIGHEST) {
        return None;
    }
    FILE.set(Some(Duration::ZERO));
    Some(Guard { since, _here: std::marker::PhantomData })
}

#[cfg(windows)]
fn set(priority: i32) -> bool {
    use windows_sys::Win32::System::Threading::{GetCurrentThread, SetThreadPriority};
    // SAFETY: the pseudo-handle names this thread.
    unsafe { SetThreadPriority(GetCurrentThread(), priority) != 0 }
}

impl Drop for Guard {
    fn drop(&mut self) {
        let cost = self.since.elapsed().saturating_sub(FILE.take().unwrap_or_default());
        #[cfg(windows)]
        set(windows_sys::Win32::System::Threading::THREAD_PRIORITY_NORMAL);
        BUDGET.lock().unwrap_or_else(|e| e.into_inner()).charge(Instant::now(), cost);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_readers_share_an_allowance_that_comes_back() {
        let mut b = Budget { spent: Duration::ZERO, charges: VecDeque::new() };
        let (at, ms) = (Instant::now(), Duration::from_millis);
        b.charge(at, ms(40));
        assert!(b.available(at + ms(20)));
        b.charge(at + ms(30), ms(21));
        assert!(!b.available(at + ms(99)));
        assert!(b.available(at + ms(100)));
        assert_eq!(b.spent, ms(21));
        assert!(b.available(at + ms(130)));
        assert_eq!(b.spent, Duration::ZERO);
    }

    #[cfg(windows)]
    #[test]
    fn a_lifted_reader_is_back_at_normal_after_an_unwind() {
        std::thread::spawn(|| {
            use windows_sys::Win32::System::Threading::{GetCurrentThread, GetThreadPriority};
            // SAFETY: the pseudo-handle names this thread.
            let priority = || unsafe { GetThreadPriority(GetCurrentThread()) };
            let unwound = std::panic::catch_unwind(|| {
                let _guard = raise().expect("the budget is whole");
                assert_eq!(file_read(priority), 2);
                panic!("the read failed");
            });
            assert!(unwound.is_err());
            assert_eq!((priority(), FILE.get()), (0, None));
        })
        .join()
        .unwrap();
    }
}
