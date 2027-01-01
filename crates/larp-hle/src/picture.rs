//! Two options of the title's own picture, as F10 has them now: whether its dark edges go out (`dark_edges`) and how much
//! brighter the night is (`night_light`). `apps/larp` `picture_values.rs` reads them once a frame.

use std::sync::atomic::{AtomicBool, AtomicU32, Ordering::Relaxed};

static NO_EDGES: AtomicBool = AtomicBool::new(false);
static NIGHT: AtomicU32 = AtomicU32::new(0);

/// The most `night_light` adds, in stops of exposure.
pub const MOST: f32 = 3.0;

/// Whether the title keeps its dark edges.
pub fn set_vignette(on: bool) {
    NO_EDGES.store(!on, Relaxed);
}

pub fn no_edges() -> bool {
    NO_EDGES.load(Relaxed)
}

/// How many stops brighter the night is: 0 as the title has it.
pub fn set_night(stops: f64) {
    NIGHT.store(taken(stops).to_bits(), Relaxed);
}

fn taken(stops: f64) -> f32 {
    if stops.is_finite() { (stops as f32).clamp(0.0, MOST) } else { 0.0 }
}

pub fn night() -> f32 {
    f32::from_bits(NIGHT.load(Relaxed))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_night_takes_no_odd_number() {
        for (asked, held) in [(0.5, 0.5), (-1.0, 0.0), (9.0, MOST), (f64::NAN, 0.0), (0.0, 0.0)] {
            assert_eq!(taken(asked), held);
        }
    }
}
