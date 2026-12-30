//! The title's `Sleep`, passed to the host with the call's place in the
//! title noted for the frame's waits (`larp_gpu::framewaits`): its
//! polls sleep where its render thread ends a frame and where one of its
//! pools has run out, and only the place tells those apart.
//!
//! The optional `LARP_WAIT_SPIN_US` setting lets all title-imported non-alertable single-object waits poll briefly
//! before blocking; it has no caller-RVA filter. It is off by default; see the FAQ before enabling it.
//!
//! `LARP_SHORT_SLEEP_HIRES=1` gives the title's sleeps of 1 and 2 ms the precise timer its audio pacing has:
//! Windows' own end up to a millisecond late. `LARP_LOAD_POLL_US` is what the timer is set to for the polls of a
//! loading screen, and with `LARP_LOAD_HAND_OVER` (on by default) its two threads wake one another there.
//! Adapted from recompdev/tequila v1.0.0 (GPL-3.0-or-later).
#![allow(non_snake_case)]

use std::hint::spin_loop;
use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
use std::sync::OnceLock;
use std::time::{Duration, Instant};

use windows_sys::Win32::Foundation::{HANDLE, WAIT_TIMEOUT};
use windows_sys::Win32::System::Threading::{
    WaitForSingleObject as host_wait_for_single_object,
    WaitForSingleObjectEx as host_wait_for_single_object_ex,
};

use crate::{HleModule, hle_export, runtime};

/// `Sleep(ms)`: the return address is the place, and it is on the stack
/// only here, before any frame of ours.
#[unsafe(naked)]
extern "system" fn Sleep(_ms: u32) {
    core::arch::naked_asm!("mov rdx, [rsp]", "jmp {from}", from = sym sleep_from)
}

/// `Sleep(ms)` called from `caller`.
extern "system" fn sleep_from(ms: u32, caller: usize) {
    // An offset past the image's end is a caller above the title, and
    // reads as one.
    let place = runtime::main_image()
        .and_then(|base| caller.checked_sub(base))
        .unwrap_or(0);
    larp_gpu::framewaits::title_sleep(place, ms, || {
        if place == 0x1e9_51bb {
            super::audio::scheduling::mixer_pacer();
        }
        if audio_pacer_wait(place, ms) {
            sleep_audio_pacer(ms);
        } else if (1..=2).contains(&ms) && short_sleep_hires() && short_sleep(place, ms) {
        } else {
            // SAFETY: unchanged host wait at every other call site.
            unsafe { windows_sys::Win32::System::Threading::Sleep(ms) };
        }
    });
}

/// Only these two return addresses call the title's Sleep import thunk from
/// audio pacing code. Keep render polling, Sleep(0), and long waits native.
fn audio_pacer_wait(place: usize, ms: u32) -> bool {
    matches!(place, 0x1e9_51bb | 0x43a_e2ad) && (1..=10).contains(&ms)
}

fn parse_on(raw: Option<&str>) -> bool {
    raw.is_some_and(|s| matches!(s.trim().to_ascii_lowercase().as_str(), "1" | "true" | "on" | "yes"))
}

fn short_sleep_hires() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| {
        let on = parse_on(std::env::var("LARP_SHORT_SLEEP_HIRES").ok().as_deref());
        if on {
            tracing::info!(load_poll_us = load_poll_us(), hand_over = hand_over_events().is_some(), "precise timers for the title's sleeps of 1 and 2 ms (LARP_SHORT_SLEEP_HIRES=1)");
        }
        on
    })
}

/// A title sleep of 1 or 2 ms with the precise timer. False: it has not slept.
fn short_sleep(place: usize, ms: u32) -> bool {
    let us = if load_poll(place, ms) { load_poll_us() } else { ms * 1000 };
    match hand_over_side(place, ms).zip(hand_over_events()) {
        Some((side, events)) => hand_over_sleep(events, side, us),
        None => SHORT_TIMER.try_with(|t| t.as_ref().is_some_and(|t| t.wait_us(us))).unwrap_or(false),
    }
}

/// The places where the title's main thread looks, sleeps and looks again while it loads: until
/// all that it asked its streaming for is there (0x1e1_0090 and its caller 0x1c8_2b20; three of
/// the sleeps come even when nothing is left to wait for), and until its render thread is
/// through, at every tick of a loading screen (0x23c_f6a0).
fn load_poll(place: usize, ms: u32) -> bool {
    ms == 1
        && matches!(
            place,
            0x1e1_011f | 0x1e1_018f | 0x1e1_01d7 | 0x1e1_0287 | 0x1c8_2ba3 | 0x1c8_2c00 | 0x23c_f729
        )
}

/// What the timer is set to for a [`load_poll`]. It ends on the clock's half milliseconds: set
/// to 1000 us in such a loop it takes 1.57 ms, to 800 us 1.02 ms (Tequila's measurement).
fn load_poll_us() -> u32 {
    static US: OnceLock<u32> = OnceLock::new();
    *US.get_or_init(|| parse_load_poll_us(std::env::var("LARP_LOAD_POLL_US").ok().as_deref()))
}

fn parse_load_poll_us(raw: Option<&str>) -> u32 {
    match raw.and_then(|s| s.trim().parse().ok()) {
        None => 800,
        Some(0) => 1000,
        Some(us) => us.min(1000),
    }
}

/// The two sides of the hand-over that every tick goes through while a loading screen is up. The
/// title's main thread posts the tick to its render thread and looks each millisecond whether
/// that has answered (0x23c_f729). The render thread draws the screen, and looks for a post only
/// after each Sleep(2) towards the next picture (0x12_073e).
fn hand_over_side(place: usize, ms: u32) -> Option<usize> {
    match (place, ms) {
        (0x23c_f729, 1) => Some(0),
        (0x12_073e, 2) => Some(1),
        _ => None,
    }
}

/// An event for each side's sleep, set by the other side when it comes to its own: the render
/// thread has been posted to by then, and the main thread been answered. One wake too many is
/// harmless, both look again.
fn hand_over_events() -> Option<&'static [OwnedHandle; 2]> {
    static EVENTS: OnceLock<Option<[OwnedHandle; 2]>> = OnceLock::new();
    EVENTS
        .get_or_init(|| {
            let on = std::env::var("LARP_LOAD_HAND_OVER").ok().is_none_or(|s| s.trim() != "0");
            if on { event_pair() } else { None }
        })
        .as_ref()
}

fn event_pair() -> Option<[OwnedHandle; 2]> {
    use windows_sys::Win32::System::Threading::CreateEventW;
    let event = || {
        // SAFETY: default security attributes, auto-reset, not signaled and no name.
        let event = unsafe { CreateEventW(std::ptr::null(), 0, 0, std::ptr::null()) };
        // SAFETY: a successful CreateEventW transfers one handle.
        (!event.is_null()).then(|| unsafe { OwnedHandle::from_raw_handle(event) })
    };
    Some([event()?, event()?])
}

/// Sleeps at most `us`, until the other side comes to its sleep.
fn hand_over_sleep(events: &[OwnedHandle; 2], side: usize, us: u32) -> bool {
    use windows_sys::Win32::Foundation::WAIT_FAILED;
    use windows_sys::Win32::System::Threading::{CancelWaitableTimer, INFINITE, SetEvent, WaitForMultipleObjects};
    // SAFETY: an event of ours, open as long as `events` is.
    unsafe { SetEvent(events[1 - side].as_raw_handle()) };
    SHORT_TIMER
        .try_with(|timer| {
            let Some(timer) = timer.as_ref().filter(|t| t.arm(us)) else { return false };
            let handles = [events[side].as_raw_handle(), timer.0];
            // SAFETY: both handles live through this wait; the thread owns the timer.
            let status = unsafe { WaitForMultipleObjects(2, handles.as_ptr(), 0, INFINITE) };
            // SAFETY: as above. Arming it again resets one that ended meanwhile.
            unsafe { CancelWaitableTimer(timer.0) };
            status != WAIT_FAILED
        })
        .unwrap_or(false)
}

struct PacerTimer(HANDLE);

impl PacerTimer {
    fn open() -> Option<Self> {
        use windows_sys::Win32::System::Threading::{
            CREATE_WAITABLE_TIMER_HIGH_RESOLUTION, CreateWaitableTimerExW,
        };
        // SYNCHRONIZE | TIMER_MODIFY_STATE. The unnamed timer auto-resets.
        let timer = unsafe {
            CreateWaitableTimerExW(
                std::ptr::null(), std::ptr::null(), CREATE_WAITABLE_TIMER_HIGH_RESOLUTION, 0x0010_0002,
            )
        };
        (!timer.is_null()).then_some(Self(timer))
    }

    fn arm(&self, us: u32) -> bool {
        let due = -i64::from(us) * 10;
        // SAFETY: the calling thread owns this handle. Negative due times
        // are relative, in 100 ns units.
        unsafe { windows_sys::Win32::System::Threading::SetWaitableTimer(self.0, &due, 0, None, std::ptr::null(), 0) != 0 }
    }

    fn wait_us(&self, us: u32) -> bool {
        // SAFETY: as in `arm`. The wait never polls or spins.
        self.arm(us) && unsafe { host_wait_for_single_object(self.0, windows_sys::Win32::System::Threading::INFINITE) } == 0
    }
}

impl Drop for PacerTimer {
    fn drop(&mut self) {
        // SAFETY: owns a non-null handle returned by CreateWaitableTimerExW.
        unsafe { windows_sys::Win32::Foundation::CloseHandle(self.0) };
    }
}

thread_local! {
    static PACER_TIMER: Option<PacerTimer> = std::env::var("LARP_AUDIO_PACER_HIRES")
        .ok()
        .is_none_or(|s| s.trim() != "0")
        .then(PacerTimer::open)
        .flatten();
    static SHORT_TIMER: Option<PacerTimer> = PacerTimer::open();
}

fn sleep_audio_pacer(ms: u32) {
    use super::audio::telemetry;
    let start = Instant::now();
    let precise = PACER_TIMER.try_with(|timer| timer.as_ref().is_some_and(|timer| timer.wait_us(ms * 1000))).unwrap_or(false);
    if precise {
        telemetry::PACER_HIGH_RES.hit();
    } else {
        // SAFETY: plain wait if the high-resolution timer is unsupported,
        // disabled, or could not be armed.
        unsafe { windows_sys::Win32::System::Threading::Sleep(ms) };
        telemetry::PACER_HOST_SLEEP.hit();
    }
    let overshoot = start.elapsed().saturating_sub(Duration::from_millis(u64::from(ms))).as_micros() as u64;
    if overshoot >= 1_000 {
        telemetry::PACER_OVERSHOOT.record(overshoot);
    }
}

#[cfg(test)]
#[test]
fn only_short_audio_pacer_calls_use_the_precise_wait() {
    for place in [0x1e9_51bb, 0x43a_e2ad] {
        assert!(audio_pacer_wait(place, 1));
        assert!(audio_pacer_wait(place, 10));
        assert!(!audio_pacer_wait(place, 0));
        assert!(!audio_pacer_wait(place, 11));
        assert!(!audio_pacer_wait(place, u32::MAX));
        assert!(!audio_pacer_wait(place + 1, 1));
    }
    assert!(!audio_pacer_wait(0x43c_4140, 4));
}

/// Maximum spin window accepted from the environment. Longer windows
/// have already shown diminishing returns and can steal time from workers.
const MAX_WAIT_SPIN_US: u32 = 200;

/// Poll cadence while the title's wait is in its short spin window.
const WAIT_POLL_INTERVAL: Duration = Duration::from_micros(1);

/// Parse the opt-in spin window, keeping malformed values and unset values off.
fn parse_wait_spin_us(raw: Option<&str>) -> u32 {
    raw.and_then(|value| value.trim().parse::<u32>().ok())
        .unwrap_or(0)
        .min(MAX_WAIT_SPIN_US)
}

/// The spin window is fixed at module initialization, before title imports are resolved.
fn wait_spin_us() -> u32 {
    static SPIN_US: OnceLock<u32> = OnceLock::new();
    *SPIN_US.get_or_init(|| {
        let raw = std::env::var("LARP_WAIT_SPIN_US").ok();
        let requested = raw
            .as_deref()
            .and_then(|value| value.trim().parse::<u32>().ok());
        let spin_us = parse_wait_spin_us(raw.as_deref());

        if let Some(requested) = requested {
            if requested > MAX_WAIT_SPIN_US {
                tracing::warn!(
                    requested_us = requested,
                    max_us = MAX_WAIT_SPIN_US,
                    "LARP_WAIT_SPIN_US was clamped"
                );
            }
        } else if raw.is_some() {
            tracing::warn!("invalid LARP_WAIT_SPIN_US; wait polling remains disabled");
        }

        if spin_us != 0 {
            tracing::info!(
                spin_us,
                "opt-in title wait polling enabled (non-alertable single-object waits)"
            );
        }
        spin_us
    })
}

/// Poll a waitable object briefly before making the requested blocking wait.
///
/// A zero-timeout wait is not a peek: if the object is signaled, the call
/// performs the normal acquisition/auto-reset and that result belongs to
/// the caller. Only WAIT_TIMEOUT is safe to retry. If the object is signaled
/// after the last poll, it remains signaled for the final blocking wait.
///
/// A finite timeout can be extended by the spin window plus one in-flight poll;
/// INFINITE remains infinite because internal WAIT_TIMEOUT results are never returned.
#[inline]
fn wait_with_spin(timeout_ms: u32, spin_us: u32, mut wait: impl FnMut(u32) -> u32) -> u32 {
    if timeout_ms == 0 || spin_us == 0 {
        return wait(timeout_ms);
    }

    let deadline = Instant::now() + Duration::from_micros(u64::from(spin_us));
    let mut first_poll = true;
    loop {
        if !first_poll && Instant::now() >= deadline {
            break;
        }
        first_poll = false;

        let result = wait(0);
        if result != WAIT_TIMEOUT {
            return result;
        }

        let now = Instant::now();
        if now >= deadline {
            break;
        }

        let next_poll = now + WAIT_POLL_INTERVAL;
        while {
            let now = Instant::now();
            now < next_poll && now < deadline
        } {
            spin_loop();
        }
    }

    wait(timeout_ms)
}

/// Alertable waits are passed straight through so APC delivery remains exactly
/// the host API's responsibility.
#[inline]
fn wait_ex_with_spin(
    timeout_ms: u32,
    spin_us: u32,
    alertable: i32,
    mut wait: impl FnMut(u32, i32) -> u32,
) -> u32 {
    if alertable != 0 {
        return wait(timeout_ms, alertable);
    }

    wait_with_spin(timeout_ms, spin_us, |timeout| wait(timeout, alertable))
}

/// The title's WaitForSingleObject, with the optional poll-before-block path.
extern "system" fn WaitForSingleObject(handle: HANDLE, timeout_ms: u32) -> u32 {
    wait_with_spin(timeout_ms, wait_spin_us(), |timeout| unsafe {
        host_wait_for_single_object(handle, timeout)
    })
}

/// The title's WaitForSingleObjectEx; alertable waits are never polled.
extern "system" fn WaitForSingleObjectEx(handle: HANDLE, timeout_ms: u32, alertable: i32) -> u32 {
    wait_ex_with_spin(
        timeout_ms,
        wait_spin_us(),
        alertable,
        |timeout, alertable| unsafe { host_wait_for_single_object_ex(handle, timeout, alertable) },
    )
}

pub(crate) fn module() -> HleModule {
    let mut exports = vec![hle_export!(Sleep)];
    // Do not install wait hooks at all unless explicitly enabled. The default
    // path therefore adds no per-wait branch or atomic read.
    if wait_spin_us() != 0 {
        exports.push(hle_export!(WaitForSingleObject));
        exports.push(hle_export!(WaitForSingleObjectEx));
    }

    HleModule {
        name: "waits",
        dlls: &["kernel32.dll", "kernelbase.dll", "api-ms-win-core-synch-*"],
        exports,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows_sys::Win32::Foundation::{CloseHandle, WAIT_OBJECT_0, WAIT_TIMEOUT};
    use windows_sys::Win32::System::Threading::{
        CreateEventW, CreateMutexW, ReleaseMutex, SetEvent,
    };

    #[test]
    fn short_sleeps_are_opt_in_and_the_loading_polls_bounded() {
        assert!(!parse_on(None) && !parse_on(Some("0")) && parse_on(Some(" on ")));
        assert_eq!([None, Some("0"), Some("400"), Some("5000")].map(parse_load_poll_us), [800, 1000, 400, 1000]);
        assert!(load_poll(0x23c_f729, 1) && !load_poll(0x23c_f729, 2) && !load_poll(0, 1));
        assert_eq!(hand_over_side(0x23c_f729, 1), Some(0));
        assert_eq!(hand_over_side(0x12_073e, 2), Some(1));
        assert_eq!(hand_over_side(0x12_073e, 1), None);
    }

    #[test]
    fn the_other_side_ends_a_hand_over_and_the_timer_does_too() {
        let events = event_pair().unwrap();
        let began = Instant::now();
        // The event stays set for a side that comes to its sleep later.
        unsafe { SetEvent(events[0].as_raw_handle()) };
        assert!(hand_over_sleep(&events, 0, 500_000));
        assert!(began.elapsed() < Duration::from_millis(400));
        // Side 0 has set side 1's event; the next sleep of side 0 runs its time.
        let began = Instant::now();
        assert!(hand_over_sleep(&events, 0, 5_000));
        assert!(began.elapsed() >= Duration::from_millis(4));
    }

    #[test]
    fn spin_setting_is_off_by_default_and_bounded() {
        assert_eq!(parse_wait_spin_us(None), 0);
        assert_eq!(parse_wait_spin_us(Some("0")), 0);
        assert_eq!(parse_wait_spin_us(Some(" 50 ")), 50);
        assert_eq!(parse_wait_spin_us(Some("200")), 200);
        assert_eq!(parse_wait_spin_us(Some("201")), MAX_WAIT_SPIN_US);
        assert_eq!(parse_wait_spin_us(Some("not-a-number")), 0);
    }

    #[test]
    fn signaled_poll_result_is_returned_without_a_second_wait() {
        let mut calls = Vec::new();
        let result = wait_with_spin(100, 50, |timeout| {
            calls.push(timeout);
            WAIT_OBJECT_0
        });

        assert_eq!(result, WAIT_OBJECT_0);
        assert_eq!(calls, [0]);
    }

    #[test]
    fn zero_timeout_is_not_extended_by_the_spin_window() {
        let mut calls = Vec::new();
        let result = wait_with_spin(0, 50, |timeout| {
            calls.push(timeout);
            WAIT_TIMEOUT
        });

        assert_eq!(result, WAIT_TIMEOUT);
        assert_eq!(calls, [0]);
    }

    #[test]
    fn disabled_spin_uses_the_original_timeout_once() {
        let mut calls = Vec::new();
        let result = wait_with_spin(17, 0, |timeout| {
            calls.push(timeout);
            WAIT_TIMEOUT
        });

        assert_eq!(result, WAIT_TIMEOUT);
        assert_eq!(calls, [17]);
    }

    #[test]
    fn final_wait_keeps_the_callers_original_timeout() {
        for original_timeout in [17, u32::MAX] {
            let mut calls = Vec::new();
            let result = wait_with_spin(original_timeout, 1, |timeout| {
                calls.push(timeout);
                if timeout == 0 {
                    WAIT_TIMEOUT
                } else {
                    WAIT_OBJECT_0
                }
            });

            assert_eq!(result, WAIT_OBJECT_0);
            assert_eq!(calls.first(), Some(&0));
            assert_eq!(calls.last(), Some(&original_timeout));
        }
    }

    #[test]
    fn non_timeout_statuses_are_returned_without_retrying() {
        for status in [0x80, u32::MAX] {
            let mut calls = 0;
            let result = wait_with_spin(17, 50, |_| {
                calls += 1;
                status
            });

            assert_eq!(result, status);
            assert_eq!(calls, 1);
        }
    }

    #[test]
    fn alertable_waits_bypass_polling() {
        let mut calls = Vec::new();
        let result = wait_ex_with_spin(17, 50, 1, |timeout, alertable| {
            calls.push((timeout, alertable));
            WAIT_TIMEOUT
        });

        assert_eq!(result, WAIT_TIMEOUT);
        assert_eq!(calls, [(17, 1)]);
    }

    #[test]
    fn auto_reset_event_poll_consumes_the_signal_exactly_once() {
        // SAFETY: create and close an event owned by this test.
        let event = unsafe { CreateEventW(std::ptr::null(), 0, 0, std::ptr::null()) };
        assert!(!event.is_null());
        // SAFETY: event is valid and owned by this test.
        assert_ne!(unsafe { SetEvent(event) }, 0);

        let result = wait_ex_with_spin(u32::MAX, 50, 0, |timeout, alertable| unsafe {
            host_wait_for_single_object_ex(event, timeout, alertable)
        });
        assert_eq!(result, WAIT_OBJECT_0);

        // The successful poll was the caller's wait and consumed the auto-reset
        // signal; it must not be consumed a second time.
        // SAFETY: event remains valid until CloseHandle below.
        assert_eq!(
            unsafe { host_wait_for_single_object(event, 0) },
            WAIT_TIMEOUT
        );
        // SAFETY: close the handle created above.
        assert_ne!(unsafe { CloseHandle(event) }, 0);
    }

    #[test]
    fn abandoned_mutex_result_is_returned_and_ownership_is_granted_once() {
        // SAFETY: create and close a mutex owned by this test.
        let mutex = unsafe { CreateMutexW(std::ptr::null(), 0, std::ptr::null()) };
        assert!(!mutex.is_null());

        let mutex_handle = mutex as usize;
        let owner = std::thread::spawn(move || {
            // SAFETY: the parent keeps the mutex handle open until this thread joins.
            assert_eq!(
                unsafe { host_wait_for_single_object(mutex_handle as HANDLE, u32::MAX) },
                WAIT_OBJECT_0
            );
            // Exiting while owning the mutex deliberately makes it abandoned.
        });
        owner.join().expect("mutex owner thread");

        let mut calls = Vec::new();
        let result = wait_ex_with_spin(1_000, 50, 0, |timeout, alertable| {
            calls.push(timeout);
            // SAFETY: the mutex remains valid and is not owned by another thread.
            unsafe { host_wait_for_single_object_ex(mutex, timeout, alertable) }
        });

        assert_eq!(result, 0x80); // WAIT_ABANDONED_0
        assert_eq!(calls, [0]);
        // SAFETY: WAIT_ABANDONED granted ownership to this thread.
        assert_ne!(unsafe { ReleaseMutex(mutex) }, 0);
        // SAFETY: close the mutex created above.
        assert_ne!(unsafe { CloseHandle(mutex) }, 0);
    }

    #[test]
    fn signal_after_the_spin_window_is_seen_by_the_final_wait() {
        // SAFETY: create an event shared with the signaling test thread.
        let event = unsafe { CreateEventW(std::ptr::null(), 0, 0, std::ptr::null()) };
        assert!(!event.is_null());

        let signal_handle = event as usize;
        let signaler = std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(5));
            // SAFETY: the parent keeps the event alive until this thread joins.
            assert_ne!(unsafe { SetEvent(signal_handle as HANDLE) }, 0);
        });

        let result = wait_ex_with_spin(1_000, 50, 0, |timeout, alertable| unsafe {
            host_wait_for_single_object_ex(event, timeout, alertable)
        });
        assert_eq!(result, WAIT_OBJECT_0);
        signaler.join().expect("event signaler thread");

        // SAFETY: close the handle created above after the signaler has joined.
        assert_ne!(unsafe { CloseHandle(event) }, 0);
    }
}
