//! Test-only loaders for the downloaded models and clips, and the digest that
//! the golden-value tests use.

extern crate std;

use std::path::PathBuf;
use std::sync::OnceLock;
use std::vec::Vec;

/// Returns the pinned acoustic model, aligned to 16 bytes.
///
/// # Panics
///
/// Panics when the file is missing.
pub(crate) fn model_blob() -> &'static [u8] {
    static BLOB: OnceLock<&'static [u8]> = OnceLock::new();
    BLOB.get_or_init(|| aligned_copy(&read_asset("oido_v2b.tnm")))
}

/// Returns the pinned language model, aligned to 16 bytes.
///
/// # Panics
///
/// Panics when the file is missing.
pub(crate) fn lm_blob() -> &'static [u8] {
    static BLOB: OnceLock<&'static [u8]> = OnceLock::new();
    BLOB.get_or_init(|| aligned_copy(&read_asset("oido_v2.tlm")))
}

/// Returns a leaked copy of `bytes` that starts at a 16-byte boundary.
pub(crate) fn aligned_copy(bytes: &[u8]) -> &'static mut [u8] {
    let storage = std::vec![0u8; bytes.len() + 16].leak();
    let offset = storage.as_ptr().align_offset(16);
    let copy = &mut storage[offset..offset + bytes.len()];
    copy.copy_from_slice(bytes);
    copy
}

/// Returns the samples of a test clip, which is a 16 kHz mono PCM16 WAV file.
///
/// # Panics
///
/// Panics when the file is missing or has another format.
pub(crate) fn clip(name: &str) -> Vec<i16> {
    let wav = read_asset(&std::format!("clips/{name}.wav"));
    assert!(
        wav.get(..4) == Some(b"RIFF") && wav.get(8..12) == Some(b"WAVE"),
        "{name}.wav is not a WAV file"
    );

    let mut rest = &wav[12..];
    let mut format = None;
    while rest.len() >= 8 {
        let size = u32::from_le_bytes([rest[4], rest[5], rest[6], rest[7]]) as usize;
        let body = &rest[8..(8 + size).min(rest.len())];
        match &rest[..4] {
            b"fmt " => {
                let word = |at: usize| u16::from_le_bytes([body[at], body[at + 1]]);
                let rate = u32::from_le_bytes([body[4], body[5], body[6], body[7]]);
                format = Some((word(0), word(2), rate, word(14)));
            }
            b"data" => {
                assert_eq!(
                    format,
                    Some((1, 1, 16_000, 16)),
                    "{name}.wav is not 16 kHz mono PCM16"
                );
                return body
                    .chunks_exact(2)
                    .map(|s| i16::from_le_bytes([s[0], s[1]]))
                    .collect();
            }
            _ => {}
        }
        // Chunks are padded to an even size.
        rest = &rest[(8 + size + size % 2).min(rest.len())..];
    }
    panic!("{name}.wav has no data chunk");
}

/// Reads a downloaded model or clip from `models/`.
///
/// # Panics
///
/// Panics, with a hint to download the assets, when the file cannot be read.
pub(crate) fn read_asset(name: &str) -> Vec<u8> {
    let path = PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/models/")).join(name);
    std::fs::read(&path).unwrap_or_else(|error| {
        panic!(
            "cannot read {path}: {error}; run just download_models",
            path = path.display()
        )
    })
}

/// An FNV-1a 64-bit digest of the outputs that a golden test checks.
///
/// Every value is fed one byte at a time, in little-endian order.
#[derive(Debug)]
pub(crate) struct Digest(u64);

impl Digest {
    const OFFSET_BASIS: u64 = 0xcbf2_9ce4_8422_2325;
    const PRIME: u64 = 0x0000_0100_0000_01b3;

    /// Starts an empty digest.
    pub(crate) fn new() -> Self {
        Self(Self::OFFSET_BASIS)
    }

    /// Feeds the bit patterns of `x`.
    pub(crate) fn f32s(&mut self, x: &[f32]) {
        for v in x {
            self.u32(v.to_bits());
        }
    }

    /// Feeds each value of `x` as one byte.
    pub(crate) fn i8s(&mut self, x: &[i8]) {
        for &v in x {
            self.bytes(&[v as u8]);
        }
    }

    /// Feeds `x` as it is.
    pub(crate) fn bytes(&mut self, x: &[u8]) {
        for &b in x {
            self.0 = (self.0 ^ u64::from(b)).wrapping_mul(Self::PRIME);
        }
    }

    /// Feeds the four little-endian bytes of `x`.
    pub(crate) fn u32(&mut self, x: u32) {
        self.bytes(&x.to_le_bytes());
    }

    /// Returns the digest of everything fed so far.
    pub(crate) fn finish(&self) -> u64 {
        self.0
    }
}

#[test]
fn digest_should_follow_fnv1a_64() {
    // Published FNV-1a 64 test vectors.
    assert_eq!(Digest::new().finish(), 0xcbf2_9ce4_8422_2325);
    let mut digest = Digest::new();
    digest.bytes(b"a");
    assert_eq!(digest.finish(), 0xaf63_dc4c_8601_ec8c);
    let mut digest = Digest::new();
    digest.bytes(b"foobar");
    assert_eq!(digest.finish(), 0x8594_4171_f739_67e8);
}
