//! The FNV-1a hash of the C engine's `ndbg` and a tone generator.

// Ported from esp32/components/tinyasr/tasr_nemo.c:257-262 at commit
// c8d60325ba8bffd4bad65a9ac63c713ee64d1aae.

use alloc::vec::Vec;

const OFFSET_BASIS: u32 = 2_166_136_261;
const PRIME: u32 = 16_777_619;

/// Hashes a float tensor, one 32-bit word at a time.
pub(crate) fn fnv_f32(x: &[f32]) -> u32 {
    x.iter()
        .fold(OFFSET_BASIS, |h, v| (h ^ v.to_bits()).wrapping_mul(PRIME))
}

/// A 440 Hz sine at amplitude 8000, for inputs shorter than the clips.
pub(crate) fn tone(len: u32) -> Vec<i16> {
    (0..len)
        .map(|i| {
            let phase = core::f64::consts::TAU * 440.0 * f64::from(i) / 16_000.0;
            (8_000.0 * libm::sin(phase)) as i16
        })
        .collect()
}
