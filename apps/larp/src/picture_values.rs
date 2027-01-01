//! The dark edges the title lays over its whole picture, and how bright it makes the night, both changed where the title
//! works them out (`dark_edges` and `night_light` in F10 and `settings.ini`).
//!
//! Once a frame the title makes its post-processing settings from the frame's time-of-day values, one `f32` a variable:
//! the hour's, the weather's and the place's. The one call that does it is redirected. Before it, with the option, the
//! permanent vignette's intensity is made 0 and the screen gradient's colours and factors (darker from top to bottom and
//! from side to side) white, their default, which does nothing. At night `night_light` is added to the exposure's own
//! tweak, in stops. When the call returns the title's values are put back, so nothing else it does with them changes. No
//! shader is touched, and light is added before the tone mapping: lamps and sky keep their shape, where a brighter
//! finished picture would only turn black into grey.
//!
//! The vignettes the title's screen effects ask for, and those of aiming and of speed, stay.
//!
//! The dark edges are from Mandy by OreoFR and its contributors (GPL-3.0-or-later; `2881a7943`,
//! `apps/leonida/src/dark_edges.rs`), which has the way from larpcity/larp's `screenfx.rs`. The night is brutalz's. See
//! CREDITS.md.

use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, AtomicUsize, Ordering};

use crate::title_places::PictureValues;
use larp_hle::picture;
use larp_loader::callhook::{self, Regs};

/// The values changed: the vignette's intensity, the gradient's, then the exposure's tweak.
const COUNT: usize = 2 + PictureValues::EDGES;

struct Placed {
    values: usize,
    clock: usize,
    table: PictureValues,
}

static PLACED: OnceLock<Placed> = OnceLock::new();
static RETURN_STUB: AtomicUsize = AtomicUsize::new(0);
/// A call under way: a second one meanwhile goes on untouched.
static UNDER_WAY: AtomicBool = AtomicBool::new(false);
/// Where that call returns to, and what was changed for it: each value as it was found, and as it was given.
static BACK: AtomicU64 = AtomicU64::new(0);
static FOUND: [AtomicU32; COUNT] = [const { AtomicU32::new(0) }; COUNT];
static GIVEN: [AtomicU32; COUNT] = [const { AtomicU32::new(0) }; COUNT];
/// What the last line in the log was about.
static SAID: AtomicU32 = AtomicU32::new(0);

/// How far into the night the title's hour is, of one: nought by day. Half past six to eight in the evening it comes, and
/// goes from four to half past five.
fn night([hour, minute, second]: [i32; 3]) -> f32 {
    if !(0..24).contains(&hour) || !(0..60).contains(&minute) || !(0..60).contains(&second) {
        return 0.0;
    }
    let hour = hour as f32 + minute as f32 / 60.0 + second as f32 / 3600.0;
    let t = (((hour - 12.0).abs() - 6.5) / 1.5).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// What each value is to be, of what it is, in the order of [`FOUND`]: `None` leaves it.
fn wanted(table: &PictureValues, no_edges: bool, stops: f32) -> impl Iterator<Item = (usize, Option<Change>)> + '_ {
    let edge = move |to: f32| no_edges.then_some(Change::To(to));
    std::iter::once((table.vignette, edge(0.0)))
        .chain(table.edges().map(move |index| (index, edge(1.0))))
        .chain(std::iter::once((table.exposure_tweak, (stops > 0.0).then_some(Change::Add(stops)))))
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Change {
    To(f32),
    Add(f32),
}

/// One of the title's values, which its own threads may read meanwhile.
///
/// # Safety
/// `values` is the title's array and holds `index`.
unsafe fn value<'a>(values: usize, index: usize) -> &'a AtomicU32 {
    // SAFETY: the caller's array, of aligned f32.
    unsafe { AtomicU32::from_ptr((values as *mut u32).add(index)) }
}

/// Changes the values asked for, and keeps what each was and is.
///
/// # Safety
/// As [`value`], for every index of `wanted`.
unsafe fn change(values: usize, wanted: impl Iterator<Item = (usize, Option<Change>)>, found: &[AtomicU32], given: &[AtomicU32]) {
    for (((index, to), was), is) in wanted.zip(found).zip(given) {
        // SAFETY: the caller's promise.
        let at = unsafe { value(values, index) };
        let now = at.load(Ordering::Relaxed);
        let new = match to {
            None => now,
            Some(Change::To(v)) => v.to_bits(),
            Some(Change::Add(v)) => {
                let sum = f32::from_bits(now) + v;
                if sum.is_finite() { sum.to_bits() } else { now }
            }
        };
        was.store(now, Ordering::Relaxed);
        is.store(new, Ordering::Relaxed);
        if new != now {
            at.store(new, Ordering::Relaxed);
        }
    }
}

/// Puts back what [`change`] found, except where the title has written since.
///
/// # Safety
/// As [`change`].
unsafe fn put_back(values: usize, table: &PictureValues, found: &[AtomicU32], given: &[AtomicU32]) {
    for (((index, _), was), is) in wanted(table, false, 0.0).zip(found).zip(given) {
        let (was, is) = (was.load(Ordering::Relaxed), is.load(Ordering::Relaxed));
        if was != is {
            // SAFETY: the caller's promise.
            let _ = unsafe { value(values, index) }.compare_exchange(is, was, Ordering::Relaxed, Ordering::Relaxed);
        }
    }
}

/// Before the title makes its settings.
unsafe extern "C" fn building(regs: *mut Regs) {
    let stub = RETURN_STUB.load(Ordering::Acquire);
    let Some(placed) = PLACED.get() else { return };
    let (no_edges, most) = (picture::no_edges(), picture::night());
    if stub == 0 || !(no_edges || most > 0.0) {
        return;
    }
    // SAFETY: the hour, minute and second of the title's clock, aligned words, of the build `install` checked.
    let clock = [16, 20, 24].map(|at| unsafe { AtomicU32::from_ptr((placed.clock + at) as *mut u32) }.load(Ordering::Relaxed) as i32);
    let stops = most * night(clock);
    if !(no_edges || stops > 0.0) || UNDER_WAY.swap(true, Ordering::Acquire) {
        return;
    }
    // SAFETY: the title's array, of the build `install` checked; `regs` is the thunk's saved registers, whose return may
    // be replaced with a stub of ours.
    unsafe {
        change(placed.values, wanted(&placed.table, no_edges, stops), &FOUND, &GIVEN);
        BACK.store((*regs).ret, Ordering::Relaxed);
        (*regs).ret = stub as u64;
    }
}

/// It has: the title's values back, and on to its caller.
unsafe extern "C" fn built(_rax: u64, back_to: *mut u64) {
    if let Some(placed) = PLACED.get() {
        // SAFETY: as `building`, whose call this is the end of.
        unsafe { put_back(placed.values, &placed.table, &FOUND, &GIVEN) };
        say();
    }
    // SAFETY: the stub's slot for the return address.
    unsafe { *back_to = BACK.load(Ordering::Relaxed) };
    UNDER_WAY.store(false, Ordering::Release);
}

/// A line the first time the edges go out and the first time the night is at its brightest.
fn say() {
    let of = |values: &[AtomicU32; COUNT], i: usize| f32::from_bits(values[i].load(Ordering::Relaxed));
    let changed = |i: usize| of(&FOUND, i) != of(&GIVEN, i);
    let edges = (0..COUNT - 1).any(changed);
    let night = of(&GIVEN, COUNT - 1) - of(&FOUND, COUNT - 1);
    let what = u32::from(edges) | u32::from(night > 0.0 && night >= picture::night() * 0.99) << 1;
    let new = what & !SAID.fetch_or(what, Ordering::Relaxed);
    if new & 1 != 0 {
        tracing::info!("picture: the dark edges are out (dark_edges = off)");
    }
    if new & 2 != 0 {
        tracing::info!(tweak = of(&FOUND, COUNT - 1), added = night, "picture: the night is brighter (night_light)");
    }
}

/// Places the hook in the image at `base`, where F10 may turn either option on in play. Call before the title runs.
pub fn install(blake3_hex: &str, base: usize) {
    let clock = larp_game::hooks::hooks(blake3_hex).and_then(|h| h.weather).map(|w| base + w.globals.clock);
    let (Some(table), Some(clock)) = (crate::title_places::picture_values(blake3_hex), clock) else {
        tracing::warn!("picture: this build's places are not known; the vignette and night light options do nothing");
        return;
    };
    // SAFETY: the table is for this exact image (its hash), mapped at `base`; reads of its code and data at the table's
    // offsets, which lie inside it.
    let read = |at: usize, len: usize| unsafe { std::slice::from_raw_parts((base + at) as *const u8, len) }.to_vec();
    let placed = match table.mismatch(read) {
        Some(why) => Err(why),
        None => place(base, clock, table).map_err(|e| format!("{e:#}")),
    };
    match placed {
        Ok(()) => tracing::info!("hook: the picture's dark edges and the night's exposure, by F10 (dark_edges, night_light)"),
        Err(why) => tracing::warn!("picture: {why}; the vignette and night light options do nothing"),
    }
}

fn place(base: usize, clock: usize, table: PictureValues) -> anyhow::Result<()> {
    let stub = callhook::after_stub(built)?;
    let _ = PLACED.set(Placed { values: base + table.values, clock, table });
    // SAFETY: the table is for this exact image, mapped at `base`, and no title code runs yet; the bytes are checked to
    // be that call first.
    unsafe { callhook::redirect_call(base + table.build_call, base + table.builder, building) }?;
    RETURN_STUB.store(stub, Ordering::Release);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn table() -> PictureValues {
        crate::title_places::picture_values(crate::title_places::BUILD).expect("the build's entry")
    }

    fn kept() -> [AtomicU32; COUNT] {
        [const { AtomicU32::new(0) }; COUNT]
    }

    /// An array that holds every index named, each value its own.
    fn values() -> Vec<f32> {
        (0..0x580).map(|i| i as f32 * 0.25 + 3.0).collect()
    }

    #[test]
    fn only_what_is_asked_for_changes_and_all_comes_back() {
        let t = table();
        for (no_edges, stops, count) in [(true, 0.0, COUNT - 1), (false, 0.75, 1), (true, 0.5, COUNT), (false, 0.0, 0)] {
            let before = values();
            let (mut now, found, given) = (before.clone(), kept(), kept());
            let at = now.as_mut_ptr() as usize;
            // SAFETY: an array holding every index named.
            unsafe { change(at, wanted(&t, no_edges, stops), &found, &given) };
            let changed: Vec<usize> = (0..now.len()).filter(|&i| now[i] != before[i]).collect();
            assert_eq!(changed.len(), count);
            for i in changed {
                let to = if i == t.exposure_tweak { before[i] + stops } else if i == t.vignette { 0.0 } else { 1.0 };
                assert_eq!(now[i], to);
            }
            // SAFETY: as above.
            unsafe { put_back(at, &t, &found, &given) };
            assert_eq!(now, before);
        }
    }

    #[test]
    fn a_value_the_title_writes_meanwhile_is_not_undone() {
        let t = table();
        let (mut now, found, given) = (values(), kept(), kept());
        let at = now.as_mut_ptr() as usize;
        let index = t.edges().next().unwrap();
        // SAFETY: an array holding every index named.
        unsafe {
            change(at, wanted(&t, true, 1.0), &found, &given);
            value(at, index).store(0.4f32.to_bits(), Ordering::Relaxed);
            put_back(at, &t, &found, &given);
        }
        assert_eq!(now[index], 0.4);
        assert_eq!(now[t.vignette], values()[t.vignette]);
        assert_eq!(now[t.exposure_tweak], values()[t.exposure_tweak]);
    }

    #[test]
    fn the_night_comes_and_goes_without_a_step() {
        for (clock, is) in [([12, 0, 0], 0.0), ([18, 30, 0], 0.0), ([20, 0, 0], 1.0), ([0, 0, 0], 1.0), ([4, 0, 0], 1.0), ([5, 30, 0], 0.0)] {
            assert_eq!(night(clock), is, "{clock:?}");
        }
        for odd in [[24, 0, 0], [-1, 0, 0], [3, 60, 0], [3, 0, -5]] {
            assert_eq!(night(odd), 0.0, "{odd:?}");
        }
        let day: Vec<f32> = (0..1440).map(|m| night([m / 60, m % 60, 0])).collect();
        assert!((0..1440).all(|m| (day[m] - day[(m + 1) % 1440]).abs() < 0.02));
    }

    /// With the player's own copy at `LARP_GAME_DIR`; skipped without. It is only read.
    #[test]
    fn the_places_are_the_title_s() {
        let Some(file) = larp_core::title_code::player_copy() else { return };
        let read = |at: usize, len: usize| larp_core::title_code::in_file(&file, at, len).expect("in the file").to_vec();
        assert_eq!(table().mismatch(read), None);
    }
}
