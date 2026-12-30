//! The title's far lamps. Past about 80 m a lamp is drawn as a light volume by the programs below. Each has one
//! `image_sample_lz` of the lamps' light profiles, a cube array of 26 cubes (32x32, BC7), at the face plus 8 times the lamp's
//! profile number. The console has one dimension for 2D arrays and cube arrays: read as a 2D array the profile was black, and
//! the light of every far lamp with one went with it (the ground, walls and mist around them dark, lit signs out).
//!
//! After larp-more-better 0.9.1 (`emit/by_hash/cube_arrays.rs`, `emit/lower.rs`; the programs found by PandaChanMan),
//! GPL-3.0-or-later. In a file of its own, keyed only into these programs: no other translation is made again.
use super::super::bitcode::{Bin, Cast, V};
use super::Lower;

const PROGRAMS: &[u64] = &[
    // PSPointLight, PSCapsuleLight: on surfaces
    0x55e5_2a40_b5d7_9b20,
    0xa885_ba5d_98ce_46bf,
    // PSPointLightAtmosphericVolumetric, PSCapsuleLightAtmosphericVolumetric: in mist
    0x5d43_8990_2b7a_1230,
    0x84d6_9062_8d0f_4d29,
    // PSPointLightUnderwaterVolumetric, PSCapsuleLightUnderwaterVolumetric
    0x3418_d12b_aef0_2f3c,
    0x9ef4_880c_6edb_2123,
];

/// The DXIL shape of a cube array.
pub(super) const KIND: u32 = 9;

/// `LARP_CUBE_ARRAYS=0` leaves these programs as they were.
fn on() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var("LARP_CUBE_ARRAYS").ok().as_deref().map(str::trim) != Some("0"))
}

/// Whether program `h` samples the profiles as a cube array.
pub(crate) fn of(h: u64) -> bool {
    PROGRAMS.contains(&h) && on()
}

/// Whether the access `name` of the console's 2D array dimension is that sample, in the program in hand.
pub(super) fn samples(name: &str) -> bool {
    name == "image_sample_lz" && of(super::super::by_hash::current_hash())
}

impl Lower<'_> {
    /// [`Lower::cube_direction`] for a cube array, whose third coordinate is the face plus 8 times the slice: the direction, then
    /// the slice, as the host's sampler takes them.
    pub(super) fn cube_array_direction(&mut self, s: V, t: V, face: V) -> [V; 4] {
        let (c, i32t, f32t) = (self.cur, self.s.t.i32, self.s.t.f32);
        let (three, seven) = (self.s.m.i32(3), self.s.m.i32(7));
        let whole = self.s.m.cast(c, Cast::FpToUi, face, i32t);
        let slice = self.s.m.bin(c, Bin::LShr, whole, three);
        let slice = self.s.m.cast(c, Cast::UiToFp, slice, f32t);
        let face = self.s.m.bin(c, Bin::And, whole, seven);
        let face = self.s.m.cast(c, Cast::UiToFp, face, f32t);
        let [x, y, z] = self.cube_direction(s, t, face);
        [x, y, z, slice]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::emit::by_hash::enter_hash;

    #[test]
    fn only_the_far_lamps_profile_sample_is_a_cube_array() {
        assert!(!samples("image_sample_lz"));
        for &h in PROGRAMS {
            let _in = enter_hash(h);
            assert!(samples("image_sample_lz") && !samples("image_sample_l") && !samples("image_load"));
        }
        let _in = enter_hash(PROGRAMS[0] ^ 1);
        assert!(!samples("image_sample_lz"));
    }
}
