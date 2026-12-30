//! A 16-bit number the title keeps in a normalized image and reads back as an integer: `image_load`, times 65535, truncated
//! (`v_cvt_u32_f32`). On the console the product is the integer. Here the image's format or the fraction can leave it a hair
//! under, and the truncation gives the number before: at night the windows of buildings, near ones included, and distant lamps
//! then take the material before their own, all of them the same white. A margin much smaller than a step gives each its own.
//!
//! After Coroq 1.6.0 (`coroq-shader` `emit/lower.rs`, `converts_unorm16`), GPL-3.0. In a file of its own, keyed only into the
//! programs that can hold the pattern ([`may_hold`]): no other translation is made again.
use super::super::bitcode::FxHashMap;
use crate::gfx10::{Fields, Operand};
use crate::ir::{Inst, Program, Reg, Value};

const STEPS: f32 = 65535.0;
/// Over what a 24-bit target loses of any of the 65,536 steps, and far under one.
pub(super) const MARGIN: f32 = 1.0 / 64.0;

/// Whether `inst` truncates a 16-bit step read from an image.
pub(super) fn converts(p: &Program, def_block: &FxHashMap<Value, usize>, inst: &Inst) -> bool {
    let made = |by: &Inst, operand: &Operand| {
        let &Operand::Vector { reg, .. } = operand else { return None };
        let value = by.read(Reg::V(reg))?;
        let &block = def_block.get(&value)?;
        p.blocks[block].insts.iter().find(|i| i.writes.iter().any(|w| w.1 == value))
    };
    let Fields::Valu(convert) = &inst.fields else { return false };
    let Some(product) = convert.src.first().and_then(|operand| made(inst, operand)) else { return false };
    let Fields::Valu(factors) = &product.fields else { return false };
    let mut factors = factors.src.iter().take(2);
    matches!(product.name(), "v_mul_f32" | "v_mul_legacy_f32")
        && factors.clone().any(|f| *f == Operand::Literal(STEPS.to_bits()))
        && factors.any(|f| made(product, f).is_some_and(|i| i.name().starts_with("image_load")))
}

/// Whether a program's code can hold the pattern: the number 65535.0 and an `image_load` are both in it. (A few that hold it
/// nowhere pass too, and are only translated once more.)
pub(crate) fn may_hold(code: &[u8]) -> bool {
    let words = || code.chunks_exact(4).map(|w| u32::from_le_bytes([w[0], w[1], w[2], w[3]]));
    words().any(|w| w == STEPS.to_bits()) && words().any(|w| w >> 26 == 0x3C && w >> 18 & 0x7F <= 5 && w & 1 == 0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn code(words: &[u32]) -> Vec<u8> {
        words.iter().chain(&[0xBF81_0000]).flat_map(|w| w.to_le_bytes()).collect()
    }

    fn converted(words: &[u32]) -> bool {
        let p = crate::ir::build(&code(words), false, 8).expect("built");
        let mut def_block = FxHashMap::default();
        for (b, block) in p.blocks.iter().enumerate() {
            for inst in &block.insts {
                def_block.extend(inst.writes.iter().map(|w| (w.1, b)));
            }
        }
        let inst = p.blocks.iter().flat_map(|b| &b.insts).find(|i| i.name() == "v_cvt_u32_f32").expect("a conversion");
        converts(&p, &def_block, inst)
    }

    const LOAD: [u32; 2] = [0xF000_0108, 0x0002_0200];
    const FETCH: [u32; 2] = [0xE030_2000, 0x8002_0200];
    const BY_65535: [u32; 2] = [0x1004_04FF, 0x477F_FF00];
    const BY_255: [u32; 2] = [0x1004_04FF, 0x437F_0000];
    const CONVERT: u32 = 0x7E04_0F02;

    #[test]
    fn a_16_bit_step_read_from_an_image_is_told_from_the_rest() {
        let held = [LOAD[0], LOAD[1], BY_65535[0], BY_65535[1], CONVERT];
        assert!(converted(&held) && may_hold(&code(&held)));
        for other in [
            &[LOAD[0], LOAD[1], BY_255[0], BY_255[1], CONVERT][..],
            &[FETCH[0], FETCH[1], BY_65535[0], BY_65535[1], CONVERT],
            &[LOAD[0], LOAD[1], CONVERT],
            &[BY_65535[0], BY_65535[1], CONVERT],
        ] {
            assert!(!converted(other) && !may_hold(&code(other)), "{other:x?}");
        }
    }

    #[test]
    fn the_margin_gives_back_every_step_a_24_bit_target_holds() {
        const HELD: f64 = ((1 << 24) - 1) as f64;
        let read = |step: u32| ((f64::from(step) / 65535.0 * HELD).round() / HELD) as f32 * STEPS;
        assert!((0..=65535).any(|step| read(step) as u32 != step));
        for step in 0..=65535 {
            assert_eq!((read(step) + MARGIN) as u32, step);
            assert_eq!((step as f32 / STEPS * STEPS + MARGIN) as u32, step);
        }
    }
}
