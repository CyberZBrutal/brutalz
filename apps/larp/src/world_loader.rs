//! The title's thread that brings the world in, kept on time (`LARP_WORLD_LOADER_PRIORITY`).
//!
//! That thread goes round and round through what the scene is to hold: it asks for models and textures and puts them in
//! their place. It ranks below the title's other threads. On a console it has a core to run on; on a PC of few cores,
//! with the processor full, it may not run for many frames, and the picture is then drawn with less in it: on twelve
//! threads, more recording threads gave "more" frames by drawing some 15 % less.
//!
//! With `late`, once a round has lasted 33 ms (a frame of the console's) the thread has the rank of the others until it
//! has nothing left to do and rests. Nothing else is changed. That is the rule on up to twelve processors: measured
//! on six cores, six recording threads then draw the whole scene with half the stutters that five had without it. On
//! more, where it has not been measured, the thread keeps the title's priority and nothing is placed.
//!
//! From Coroq by its contributors (GPL-3.0-or-later; `a56ff042`, `hooks/world_loader.rs` and `rounds.rs`): the places,
//! the rule and its tests. See CREDITS.md.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

use windows_sys::Win32::Foundation::{DUPLICATE_SAME_ACCESS, DuplicateHandle, GetLastError, HANDLE, SetLastError};
use windows_sys::Win32::System::Threading::{GetCurrentProcess, GetCurrentThread, GetThreadPriority, SetThreadPriority};

const IMAGE: &str = "b99f876b74d4a77f03af5f878223b27bd647b5c35a79d5decd9f716504239e93";
const SWITCH: &str = "LARP_WORLD_LOADER_PRIORITY";
/// The start of a round, and the wait the thread rests in when there is nothing to do.
const ROUND: usize = 0x1B_2B00;
const ROUND_ENTRY: [u8; 5] = [0x56, 0x48, 0x83, 0xEC, 0x20];
const REST: usize = 0x221_9570;
const REST_ENTRY: [u8; 9] = [0x48, 0x83, 0xEC, 0x28, 0xBA, 0xFF, 0xFF, 0xFF, 0xFF];
/// Those two, and the two calls of them in the thread's own loop.
const KNOWN: [(usize, &[u8]); 4] = [
    (ROUND, &ROUND_ENTRY),
    (REST, &REST_ENTRY),
    (0x259_324F, &[0xE8, 0xAC, 0xF8, 0xC1, 0xFD]),
    (0x259_33D5, &[0xE8, 0x96, 0x61, 0xC8, 0xFF]),
];

/// Processors up to which the thread is kept on time unless told otherwise.
const FEW: u32 = 12;
const LATE: Duration = Duration::from_millis(33);
const TOLD_EVERY: Duration = Duration::from_secs(10);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Seat {
    /// The title's own; its rounds are only told.
    AsAsked,
    At(i32),
    /// This rank at least, while it is late.
    WhileLate(i32),
}

impl Seat {
    /// `None`: nothing is placed.
    fn of(asked: Option<&str>, processors: u32) -> Option<Seat> {
        match asked.map(str::trim) {
            Some("-1" | "count") => Some(Seat::AsAsked),
            Some("late") => Some(Seat::WhileLate(0)),
            Some("late1") => Some(Seat::WhileLate(1)),
            Some(n) => n.parse().ok().filter(|n| (0..=2).contains(n)).map(Seat::At),
            None => (processors <= FEW).then_some(Seat::WhileLate(0)),
        }
    }

    fn wants(self, own: i32, late: bool) -> i32 {
        match self {
            Seat::At(seat) => own.max(seat),
            Seat::WhileLate(seat) if late => own.max(seat),
            Seat::AsAsked | Seat::WhileLate(_) => own,
        }
    }
}

/// What the thread has been doing, and the priority it was given.
struct Loader {
    seat: Seat,
    own: i32,
    given: i32,
    late: bool,
    began: Instant,
    rests: Option<Instant>,
    since: Instant,
    rounds: u32,
    late_rounds: u32,
    raised: u32,
    longest: Duration,
    rested: Duration,
}

impl Loader {
    fn new(seat: Seat, own: i32, now: Instant) -> Loader {
        Loader {
            seat,
            own,
            given: own,
            late: false,
            began: now,
            rests: None,
            since: now,
            rounds: 0,
            late_rounds: 0,
            raised: 0,
            longest: Duration::ZERO,
            rested: Duration::ZERO,
        }
    }

    /// The priority to give it now, if another than it has.
    fn settles(&mut self) -> Option<i32> {
        let wanted = self.seat.wants(self.own, self.late);
        if wanted == self.given {
            return None;
        }
        self.raised += u32::from(wanted > self.given);
        self.given = wanted;
        Some(wanted)
    }

    fn round(&mut self, now: Instant) -> Option<i32> {
        let took = now.saturating_duration_since(self.began);
        self.began = now;
        self.late |= took > LATE;
        self.rounds += 1;
        self.late_rounds += u32::from(took > LATE);
        self.longest = self.longest.max(took);
        self.settles()
    }

    fn rests(&mut self, now: Instant) -> Option<i32> {
        self.rests = Some(now);
        self.late = false;
        self.settles()
    }

    fn wakes(&mut self, now: Instant) {
        if let Some(since) = self.rests.take() {
            let rested = now.saturating_duration_since(since);
            self.began += rested;
            self.rested += rested;
        }
    }

    /// From another thread, while this one may be standing in the middle of a round.
    fn looked_at(&mut self, now: Instant) -> Option<i32> {
        self.late |= self.rests.is_none() && now.saturating_duration_since(self.began) > LATE;
        self.settles()
    }

    fn told(&mut self, now: Instant) -> Option<String> {
        let passed = now.saturating_duration_since(self.since);
        if passed < TOLD_EVERY {
            return None;
        }
        let seconds = passed.as_secs_f64();
        let line = format!(
            "world loader: {:.1} rounds a second, the longest {:.0} ms, {} of {} over {} ms, at rest {:.0} % of the time, raised {} times",
            f64::from(self.rounds) / seconds,
            self.longest.as_secs_f64() * 1e3,
            self.late_rounds,
            self.rounds,
            LATE.as_millis(),
            1e2 * self.rested.as_secs_f64() / seconds,
            self.raised,
        );
        self.since = now;
        (self.rounds, self.late_rounds, self.raised) = (0, 0, 0);
        (self.longest, self.rested) = (Duration::ZERO, Duration::ZERO);
        Some(line)
    }
}

static ROUND_BODY: AtomicUsize = AtomicUsize::new(0);
static REST_BODY: AtomicUsize = AtomicUsize::new(0);
static SEAT: OnceLock<Seat> = OnceLock::new();
static RUNNING: Mutex<Option<(usize, Loader)>> = Mutex::new(None);

fn give(thread: usize, priority: Option<i32>) {
    if let Some(priority) = priority
        && thread != 0
    {
        // SAFETY: the thread's own handle, duplicated in `round` and never closed.
        unsafe { SetThreadPriority(thread as HANDLE, priority) };
    }
}

/// The title reads the last error after some of its calls: it finds the one it left.
fn error_kept<T>(does: impl FnOnce() -> T) -> T {
    // SAFETY: the thread's own last error.
    let error = unsafe { GetLastError() };
    let done = does();
    // SAFETY: as above.
    unsafe { SetLastError(error) };
    done
}

fn with_running(does: impl FnOnce(&mut Loader, Instant) -> Option<i32>) {
    if let Some((thread, loader)) = RUNNING.lock().unwrap_or_else(|e| e.into_inner()).as_mut() {
        give(*thread, does(loader, Instant::now()));
    }
}

fn this_thread() -> (usize, i32) {
    let mut thread: HANDLE = std::ptr::null_mut();
    // SAFETY: pseudo handles of this process and thread; `thread` is written by the call.
    unsafe {
        let process = GetCurrentProcess();
        DuplicateHandle(process, GetCurrentThread(), process, &mut thread, 0, 0, DUPLICATE_SAME_ACCESS);
        (thread as usize, GetThreadPriority(GetCurrentThread()))
    }
}

extern "system" fn round() {
    // SAFETY: the detour's trampoline of this very function, written before the hook is reached.
    let original: extern "system" fn() = unsafe { std::mem::transmute(ROUND_BODY.load(Ordering::Acquire)) };
    error_kept(|| {
        let now = Instant::now();
        let line = {
            let mut running = RUNNING.lock().unwrap_or_else(|e| e.into_inner());
            let (thread, loader) = running.get_or_insert_with(|| {
                let (thread, own) = this_thread();
                (thread, Loader::new(SEAT.get().copied().unwrap_or(Seat::AsAsked), own, now))
            });
            give(*thread, loader.round(now));
            loader.told(now)
        };
        if let Some(line) = line {
            tracing::info!("{line} ({SWITCH})");
        }
    });
    original();
}

extern "system" fn rest(signal: usize) -> usize {
    // SAFETY: as in `round`.
    let original: extern "system" fn(usize) -> usize = unsafe { std::mem::transmute(REST_BODY.load(Ordering::Acquire)) };
    error_kept(|| with_running(|loader, now| loader.rests(now)));
    let done = original(signal);
    error_kept(|| {
        with_running(|loader, now| {
            loader.wakes(now);
            None
        })
    });
    done
}

/// Called some times a frame by the threads that draw: a thread that is not given a turn cannot tell that it is late.
pub fn look() {
    if !matches!(SEAT.get(), Some(Seat::WhileLate(_) | Seat::At(_))) {
        return;
    }
    let Ok(mut running) = RUNNING.try_lock() else { return };
    if let Some((thread, loader)) = running.as_mut() {
        error_kept(|| give(*thread, loader.looked_at(Instant::now())));
    }
}

/// Places the two hooks in the image at `base`. Call before the title runs.
pub fn install(blake3_hex: &str, base: usize) {
    let asked = std::env::var(SWITCH).ok();
    let Some(seat) = Seat::of(asked.as_deref(), larp_hle::modules::placement::title_processors()) else { return };
    if !blake3_hex.eq_ignore_ascii_case(IMAGE) {
        tracing::warn!("world loader: this build's places are not known; {SWITCH} does nothing");
        return;
    }
    for (rva, bytes) in KNOWN {
        // SAFETY: the places lie in this exact image (its hash), mapped at `base`.
        if unsafe { std::slice::from_raw_parts((base + rva) as *const u8, bytes.len()) } != bytes {
            tracing::warn!("world loader: title+{rva:#x} is not as expected; {SWITCH} does nothing");
            return;
        }
    }
    let _ = SEAT.set(seat);
    let sites = [
        (REST, &REST_ENTRY[..], rest as *const () as usize, &REST_BODY),
        (ROUND, &ROUND_ENTRY[..], round as *const () as usize, &ROUND_BODY),
    ];
    for (rva, entry, hook, original) in sites {
        // SAFETY: whole first instructions of the title's functions, compared above, with nothing relative in them.
        if let Err(e) = unsafe { larp_loader::detour(base + rva, entry, &[], hook, original) } {
            tracing::warn!("world loader: title+{rva:#x}: {e}; {SWITCH} does nothing more");
            return;
        }
    }
    tracing::info!(?seat, "hook: the title's thread that brings the world in ({SWITCH})");
}

#[cfg(test)]
mod tests {
    use super::*;

    const MS: Duration = Duration::from_millis(1);

    #[test]
    fn the_switch_is_read() {
        let of = |s| Seat::of(Some(s), 12);
        assert_eq!([of("late"), of("-1"), of("0"), of("2")], [Some(Seat::WhileLate(0)), Some(Seat::AsAsked), Some(Seat::At(0)), Some(Seat::At(2))]);
        assert_eq!([of("3"), of("off"), of(""), Seat::of(None, 16)], [None; 4]);
        assert_eq!(Seat::of(None, 12), Some(Seat::WhileLate(0)));
    }

    #[test]
    fn a_late_one_is_raised_in_the_middle_of_its_round_and_goes_back_once_it_has_caught_up() {
        let start = Instant::now();
        let mut loader = Loader::new(Seat::WhileLate(0), -1, start);
        let at = |ms: u32| start + ms * MS;
        assert_eq!(loader.looked_at(at(33)), None, "one picture of the console");
        assert_eq!(loader.looked_at(at(34)), Some(0));
        assert_eq!(loader.looked_at(at(50)), None, "once");
        assert_eq!(loader.round(at(60)), None, "there is more to do");
        assert_eq!(loader.rests(at(66)), Some(-1));
        assert_eq!(loader.looked_at(at(500)), None, "a rest is not lateness");
        loader.wakes(at(500));
        assert_eq!(loader.looked_at(at(510)), None);
        assert_eq!(loader.looked_at(at(533)), Some(0), "one before its rest and 33 after it");
    }

    #[test]
    fn nothing_is_given_unless_it_is_asked_however_late_it_is() {
        let start = Instant::now();
        let mut loader = Loader::new(Seat::AsAsked, -1, start);
        for k in 1..200 {
            assert_eq!(loader.looked_at(start + (40 * k + 39) * MS), None);
            assert_eq!(loader.round(start + (40 * k + 39) * MS), None);
        }
        assert!(loader.told(start + 9_000 * MS).is_none() && loader.told(start + 10_000 * MS).is_some());
        assert_eq!(Loader::new(Seat::At(0), 1, start).round(start), None, "never lowered");
    }

    /// With the player's own copy at `LARP_GAME_DIR`; skipped without. It is only read.
    #[test]
    fn the_title_is_as_it_was_read() {
        let Some(file) = larp_core::title_code::player_copy() else { return };
        let at = |rva: usize, len| larp_core::title_code::in_file(&file, rva, len).expect("in the file");
        for (rva, bytes) in KNOWN {
            assert_eq!(at(rva, bytes.len()), bytes, "{rva:#x}");
        }
        let aims = |call: usize| (call as i64 + 5 + i64::from(i32::from_le_bytes(at(call + 1, 4).try_into().unwrap()))) as usize;
        assert_eq!([aims(KNOWN[2].0), aims(KNOWN[3].0)], [ROUND, REST]);
    }
}
