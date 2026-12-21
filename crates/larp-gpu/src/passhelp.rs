//! Work one recording thread shares with the others that stand waiting for it.
//!
//! Once a frame one recording thread brings the view heap's buffer views up to
//! date (`crate::draw::State::heap_buffers`) while the others that need them
//! wait. Its longest step looks at some 1,200 slots one by one, 1.3 to 2.1 ms a
//! frame in a city flight, with three to four recording threads standing at the
//! lock. A look at one slot takes nothing from a look at another, so the
//! waiting threads take blocks of them ([`help`]); the thread that shares them
//! ([`share`]) goes on only once every block is done, and alone keeps the
//! results, in the slots' order. What the pass leaves, and when, is as without
//! help. `LARP_HEAP_PASS_HELP=0` keeps the work on one thread.

use std::ops::Range;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, OnceLock, PoisonError};
use std::time::{Duration, Instant};

type Block<'a> = dyn Fn(Range<usize>) + Sync + 'a;

struct Work {
    /// The sharer's closure, which borrows from its stack. Called only for a
    /// block taken from `next`: [`share`] does not return before `done`
    /// counts every item, so it outlives each such call.
    run: *const Block<'static>,
    len: usize,
    block: usize,
    /// The first item not taken yet.
    next: AtomicUsize,
    /// Items whose block has ended.
    done: AtomicUsize,
    failed: AtomicBool,
}

// SAFETY: `run` is a `Sync` closure, alive for every call of it (see there).
unsafe impl Send for Work {}
unsafe impl Sync for Work {}

impl Work {
    /// Takes blocks until none is left. Whether it took one.
    fn take(&self) -> bool {
        let mut took = false;
        loop {
            let from = self.next.fetch_add(self.block, Ordering::Relaxed);
            if from >= self.len {
                return took;
            }
            took = true;
            let to = (from + self.block).min(self.len);
            // SAFETY: the block is not counted in `done` yet, so the sharer
            // still waits and its closure lives.
            let run = unsafe { &*self.run };
            // A block that panics must be counted too, or the sharer would
            // wait for good; it panics in its place.
            if std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| run(from..to))).is_err() {
                self.failed.store(true, Ordering::Relaxed);
            }
            self.done.fetch_add(to - from, Ordering::Release);
        }
    }

    fn left(&self) -> bool {
        self.next.load(Ordering::Relaxed) < self.len
    }
}

/// The work shared now: one sharer at a time (the pass has a lock of its own).
#[derive(Default)]
pub(crate) struct Board(Mutex<Option<Arc<Work>>>);

/// How long a waiting thread looks for shared work before it sleeps at the
/// lock: the sharer first finds which slots changed (some 30 us).
const LOOK: Duration = Duration::from_micros(80);

impl Board {
    pub(crate) const fn new() -> Self {
        Self(Mutex::new(None))
    }

    fn now(&self) -> Option<Arc<Work>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner).clone()
    }

    /// Runs `run` over `0..len` in blocks of `block`, on this thread and on
    /// those that [`Board::help`]. Returns once every block has ended.
    pub(crate) fn share(&self, len: usize, block: usize, run: &Block<'_>) {
        let run: *const Block<'_> = run;
        let work = Arc::new(Work {
            // SAFETY: only the lifetime is changed; no call outlasts this one.
            run: unsafe { std::mem::transmute::<*const Block<'_>, *const Block<'static>>(run) },
            len,
            block: block.max(1),
            next: AtomicUsize::new(0),
            done: AtomicUsize::new(0),
            failed: AtomicBool::new(false),
        });
        *self.0.lock().unwrap_or_else(PoisonError::into_inner) = Some(work.clone());
        work.take();
        // A helper is at most one block behind.
        let mut turns = 0u32;
        while work.done.load(Ordering::Acquire) < len {
            turns += 1;
            if turns < 256 { std::hint::spin_loop() } else { std::thread::yield_now() }
        }
        *self.0.lock().unwrap_or_else(PoisonError::into_inner) = None;
        assert!(!work.failed.load(Ordering::Relaxed), "a block of the shared pass panicked");
    }

    /// For a thread about to wait for the sharer: takes blocks of its work
    /// while there are any, then looks on for [`LOOK`] whether `over` says
    /// that there is nothing to wait for any more. Whether it said so: if
    /// not, the caller waits as it would without help.
    pub(crate) fn help(&self, over: impl Fn() -> bool) -> bool {
        let mut began = Instant::now();
        loop {
            if over() {
                return true;
            }
            if self.now().is_some_and(|work| work.left() && work.take()) {
                began = Instant::now();
            } else if began.elapsed() >= LOOK {
                return false;
            } else {
                std::hint::spin_loop();
            }
        }
    }
}

/// `LARP_HEAP_PASS_HELP` (on unless `0`, `off`, `false` or `no`).
pub(crate) fn on() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| {
        let on = asked(std::env::var("LARP_HEAP_PASS_HELP").ok().as_deref());
        tracing::info!(on, "view-heap buffer pass: waiting recording threads help with it (LARP_HEAP_PASS_HELP)");
        on
    })
}

fn asked(value: Option<&str>) -> bool {
    !value.is_some_and(|v| ["0", "off", "false", "no"].iter().any(|s| v.trim().eq_ignore_ascii_case(s)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_item_is_run_once_with_and_without_helpers() {
        for helpers in [0, 1, 7] {
            let board = Board::new();
            let counts: Vec<AtomicUsize> = (0..1203).map(|_| AtomicUsize::new(0)).collect();
            let over = AtomicBool::new(false);
            std::thread::scope(|s| {
                for _ in 0..helpers {
                    s.spawn(|| while !board.help(|| over.load(Ordering::Relaxed)) {});
                }
                for round in 1..=40 {
                    board.share(counts.len(), 32, &|r| for c in &counts[r] { c.fetch_add(1, Ordering::Relaxed); });
                    // `share` returned: every block of this round has ended.
                    assert!(counts.iter().all(|c| c.load(Ordering::Relaxed) == round));
                }
                over.store(true, Ordering::Relaxed);
            });
            assert!(board.now().is_none());
        }
    }

    #[test]
    fn no_work_and_no_sharer_let_the_waiting_thread_go() {
        let board = Board::new();
        board.share(0, 32, &|_| panic!("no item"));
        let began = Instant::now();
        assert!(!board.help(|| false));
        assert!(began.elapsed() < Duration::from_secs(1));
        assert!(board.help(|| true));
    }

    #[test]
    fn a_block_that_panics_fails_the_sharer_and_frees_the_board() {
        let board = Board::new();
        let shared = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            board.share(100, 10, &|r| assert!(r.start != 50, "lab"));
        }));
        assert!(shared.is_err() && board.now().is_none());
        let ran = AtomicUsize::new(0);
        board.share(100, 10, &|r| { ran.fetch_add(r.len(), Ordering::Relaxed); });
        assert_eq!(ran.into_inner(), 100);
    }

    #[test]
    fn help_is_on_unless_asked_not_to() {
        assert!(asked(None) && asked(Some("")) && asked(Some("1")));
        assert!(!asked(Some("0")) && !asked(Some(" OFF ")) && !asked(Some("no")));
    }
}
