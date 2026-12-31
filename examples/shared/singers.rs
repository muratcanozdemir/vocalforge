//! The five singers and what the examples that use them share.

use vocalforge::instrument::Instrument;
use vocalforge::tract::{CLOSING, EFFORT, LENGTH, Tract, VIBRATO};

/// Each singer's name, held note, tube length in cm and the areas `scripts/borrow.py` fitted, for
/// "a".
#[rustfmt::skip]
pub const SINGERS: [(&str, u8, f64, [f64; 8]); 5] = [
    ("soprano", 77, 14.5, [4.0, 1.0, 2.5, 0.9, 8.0, 4.6, 8.0, 3.5]),
    ("alto", 60, 15.5, [4.2, 0.6, 0.9, 1.5, 5.7, 8.0, 8.0, 2.9]),
    ("tenor", 60, 17.0, [4.2, 1.2, 1.1, 0.9, 5.0, 5.7, 8.0, 1.4]),
    ("baritone", 48, 17.5, [4.0, 2.0, 1.6, 1.2, 7.3, 8.0, 4.2, 2.0]),
    ("bass", 48, 18.5, [1.3, 0.3, 0.8, 0.3, 3.2, 3.1, 4.8, 0.8]),
];

/// How these five close their folds: faster than the usual, and rounded off higher. One pair for
/// all, found by setting the held notes beside the recordings, band by band.
const SHARP: f64 = 0.9;
const CORNER: f64 = 7000.0;

// ANCHOR: late
/// How long after the beat each singer comes in and moves, in seconds: singers are never quite
/// together.
pub const LATE: [f64; 5] = [0.0, 0.045, 0.02, 0.065, 0.03];
// ANCHOR_END: late

/// The `part`th singer, ready to sing.
pub fn singer(part: usize, rate: u32) -> Tract {
    let (_, _, length, areas) = SINGERS[part];
    let mut tract = Tract::new(f64::from(rate));
    tract.join(part as u32);
    for (place, area) in areas.into_iter().enumerate() {
        tract.set(place, area);
    }
    tract.set(LENGTH, length);
    tract.set(VIBRATO, 25.0);
    tract.set(EFFORT, SHARP);
    tract.set(CLOSING, CORNER);
    tract
}

pub fn wav(samples: &[f64], rate: u32) -> Vec<u8> {
    let data = samples.len() as u32 * 2;
    let mut out = Vec::new();
    out.extend(b"RIFF");
    out.extend((36 + data).to_le_bytes());
    out.extend(b"WAVEfmt ");
    out.extend(16u32.to_le_bytes());
    for half in [1u16, 1] {
        out.extend(half.to_le_bytes());
    }
    out.extend(rate.to_le_bytes());
    out.extend((rate * 2).to_le_bytes());
    for half in [2u16, 16] {
        out.extend(half.to_le_bytes());
    }
    out.extend(b"data");
    out.extend(data.to_le_bytes());
    for &s in samples {
        out.extend(((s.clamp(-1.0, 1.0) * 32767.0) as i16).to_le_bytes());
    }
    out
}
