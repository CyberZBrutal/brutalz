//! Who gets the mouse's raw input. Windows keeps one target per process, and an overlay in the
//! game's process (NVIDIA's on Alt+Z, for one) can take it for its own window or send it to the
//! game's: the camera then gets nothing from the mouse, or only what the title's message loop
//! brings once a frame, and nobody gave it back.
//!
//! The raw input thread (`super::mouse`) asks about once a second. While another window that
//! lives has the mouse, it waits; when that window is gone, let go of it or sent it to the game's
//! window, it takes the mouse back once the game has the focus. One that keeps taking it wins:
//! then the game's window gets the raw input, as with `LARP_RAWINPUT_THREAD=0`.
//!
//! From VODKA v0.9.0 (its #4069 by @Gaetarra).

/// How often in a row it is taken back before the other one may keep it.
const MAX_STREAK: u8 = 3;
/// Checks in a row that found it ours before that count starts again.
const HEALTHY_TICKS: u8 = 2;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Owner {
    Ours,
    /// Registered to this window (0: to whichever has the focus).
    Other(usize),
    Unregistered,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Action {
    Keep,
    /// Not ours now: leave it, and look again.
    Wait,
    Reclaim,
    /// Give it up for good.
    Yield,
}

#[derive(Default)]
pub(super) struct Watch {
    streak: u8,
    healthy: u8,
    /// The window that took it, neither ours nor the game's.
    parked: Option<usize>,
}

impl Watch {
    pub(super) fn step(&mut self, owner: Owner, game: usize, focused: bool, alive: impl Fn(usize) -> bool) -> Action {
        if owner == Owner::Ours {
            self.parked = None;
            self.healthy = self.healthy.saturating_add(1);
            if self.healthy >= HEALTHY_TICKS {
                self.streak = 0;
            }
            return Action::Keep;
        }
        self.healthy = 0;
        // Before the game's window is known, its focus is not either.
        if game == 0 {
            return Action::Wait;
        }
        // An overlay that lives keeps the mouse, even if the game's window got it in between;
        // one that unregistered it is done with it.
        if owner != Owner::Unregistered && self.parked.is_some_and(&alive) {
            return Action::Wait;
        }
        if let Owner::Other(window) = owner
            && window != 0
            && window != game
            && alive(window)
        {
            self.parked = Some(window);
            return Action::Wait;
        }
        if !focused {
            return Action::Wait;
        }
        self.parked = None;
        if self.streak >= MAX_STREAK {
            return Action::Yield;
        }
        self.streak += 1;
        Action::Reclaim
    }
}

#[cfg(windows)]
mod live {
    use super::Owner;
    use windows_sys::Win32::Foundation::HWND;
    use windows_sys::Win32::UI::Input::{GetRegisteredRawInputDevices, RAWINPUTDEVICE, RegisterRawInputDevices};

    /// Registers the mouse's raw input to `window`.
    pub(in super::super) fn register(window: HWND, flags: u32) -> bool {
        let mouse = RAWINPUTDEVICE { usUsagePage: 0x01, usUsage: 0x02, dwFlags: flags, hwndTarget: window };
        // SAFETY: one description, of this process's window or none.
        unsafe { RegisterRawInputDevices(&mouse, 1, size_of::<RAWINPUTDEVICE>() as u32) != 0 }
    }

    /// Who has it now; `None` if Windows does not say.
    pub(in super::super) fn owner(ours: HWND) -> Option<Owner> {
        const SIZE: u32 = size_of::<RAWINPUTDEVICE>() as u32;
        let mut count = 0;
        // SAFETY: asks only for the count.
        if unsafe { GetRegisteredRawInputDevices(std::ptr::null_mut(), &mut count, SIZE) } == u32::MAX {
            return None;
        }
        // Room for some registered in between.
        count += 8;
        let none = RAWINPUTDEVICE { usUsagePage: 0, usUsage: 0, dwFlags: 0, hwndTarget: std::ptr::null_mut() };
        let mut devices = vec![none; count as usize];
        // SAFETY: `count` entries of room.
        let got = unsafe { GetRegisteredRawInputDevices(devices.as_mut_ptr(), &mut count, SIZE) };
        if got == u32::MAX {
            return None;
        }
        let mouse = devices.iter().take(got as usize).find(|d| (d.usUsagePage, d.usUsage) == (0x01, 0x02));
        Some(match mouse {
            None => Owner::Unregistered,
            Some(d) if d.hwndTarget == ours => Owner::Ours,
            Some(d) => Owner::Other(d.hwndTarget as usize),
        })
    }

    pub(in super::super) fn alive(window: usize) -> bool {
        // SAFETY: a query about a handle, valid or not.
        window != 0 && unsafe { windows_sys::Win32::UI::WindowsAndMessaging::IsWindow(window as HWND) } != 0
    }
}
#[cfg(windows)]
pub(super) use live::{alive, owner, register};

#[cfg(test)]
mod tests {
    use super::*;

    const GAME: usize = 0x2000;
    const OVERLAY: usize = 0x9000;

    #[test]
    fn a_mouse_sent_to_the_game_s_window_is_taken_back_with_the_focus() {
        let mut w = Watch::default();
        assert_eq!(w.step(Owner::Other(GAME), GAME, false, |_| true), Action::Wait);
        assert_eq!(w.step(Owner::Other(GAME), GAME, true, |_| true), Action::Reclaim);
        assert_eq!(w.step(Owner::Ours, GAME, true, |_| true), Action::Keep);
        assert_eq!(w.streak, 1);
        assert_eq!(w.step(Owner::Ours, GAME, true, |_| true), Action::Keep);
        assert_eq!(w.streak, 0);
    }

    #[test]
    fn an_overlay_keeps_it_while_its_window_lives() {
        let mut w = Watch::default();
        let open = |h: usize| h == OVERLAY;
        assert_eq!(w.step(Owner::Other(OVERLAY), GAME, true, open), Action::Wait);
        assert_eq!(w.step(Owner::Other(GAME), GAME, true, open), Action::Wait);
        // Gone, or its window still open but the mouse let go.
        assert_eq!(w.step(Owner::Other(OVERLAY), GAME, false, |_| false), Action::Wait);
        assert_eq!(w.step(Owner::Other(OVERLAY), GAME, true, |_| false), Action::Reclaim);
        assert_eq!(w.step(Owner::Other(OVERLAY), GAME, true, open), Action::Wait);
        assert_eq!(w.step(Owner::Unregistered, GAME, true, open), Action::Reclaim);
    }

    #[test]
    fn one_that_keeps_taking_it_gets_it() {
        let mut w = Watch::default();
        for _ in 0..MAX_STREAK {
            assert_eq!(w.step(Owner::Other(0), GAME, true, |_| true), Action::Reclaim);
            assert_eq!(w.step(Owner::Ours, GAME, true, |_| true), Action::Keep);
        }
        assert_eq!(w.step(Owner::Other(0), GAME, true, |_| true), Action::Yield);
        // Nothing is decided before the game has a window.
        assert_eq!(Watch::default().step(Owner::Unregistered, 0, true, |_| true), Action::Wait);
    }

    #[cfg(windows)]
    #[test]
    fn windows_says_who_has_the_mouse() {
        use windows_sys::Win32::UI::Input::{RIDEV_INPUTSINK, RIDEV_REMOVE};
        use windows_sys::Win32::UI::WindowsAndMessaging::{CreateWindowExW, DestroyWindow, HWND_MESSAGE};
        let window = || {
            let class: Vec<u16> = "STATIC\0".encode_utf16().collect();
            let none = std::ptr::null_mut();
            // SAFETY: a message-only window of a class of the system's.
            unsafe { CreateWindowExW(0, class.as_ptr(), std::ptr::null(), 0, 0, 0, 0, 0, HWND_MESSAGE, none, none, std::ptr::null()) }
        };
        let (ours, other) = (window(), window());
        assert!(!ours.is_null() && !other.is_null());
        assert!(register(ours, RIDEV_INPUTSINK));
        assert_eq!(owner(ours), Some(Owner::Ours));
        assert!(register(other, RIDEV_INPUTSINK));
        assert_eq!(owner(ours), Some(Owner::Other(other as usize)));
        assert!(alive(other as usize));
        assert!(register(std::ptr::null_mut(), RIDEV_REMOVE));
        assert_eq!(owner(ours), Some(Owner::Unregistered));
        // SAFETY: made above on this thread.
        unsafe { (DestroyWindow(ours), DestroyWindow(other)) };
        assert!(!alive(other as usize));
    }
}
