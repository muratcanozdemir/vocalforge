//! The five singers and what the examples that use them share.

use vocalforge::instrument::Instrument;
use vocalforge::tract::{LENGTH, Tract, VIBRATO};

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

/// The shapes for "e", "i", "o" and "u" that `scripts/vowels.py` derived, in the order of
/// `SINGERS`, which has their "a".
#[rustfmt::skip]
#[allow(dead_code)]
pub const VOWEL_SHAPES: [[[f64; 8]; 4]; 5] = [
    // soprano
    [
        [0.7, 0.4, 2.4, 0.4, 1.1, 0.5, 5.5, 8.0],
        [0.2, 0.2, 2.8, 1.1, 1.3, 0.3, 4.1, 8.0],
        [1.6, 0.4, 0.7, 0.2, 2.6, 3.9, 7.0, 0.9],
        [3.3, 0.8, 1.1, 0.8, 8.0, 3.4, 8.0, 1.7],
    ],
    // alto
    [
        [1.4, 1.3, 3.3, 2.7, 2.8, 1.4, 1.8, 0.7],
        [3.9, 6.9, 8.0, 0.9, 1.3, 0.2, 1.0, 2.4],
        [7.3, 0.4, 0.9, 1.5, 7.9, 8.0, 8.0, 1.1],
        [8.0, 8.0, 0.8, 0.8, 8.0, 0.8, 2.2, 0.8],
    ],
    // tenor
    [
        [7.7, 4.0, 5.7, 2.6, 3.0, 1.6, 3.0, 3.2],
        [0.2, 0.4, 4.5, 3.9, 8.0, 1.3, 0.7, 0.3],
        [8.0, 0.8, 0.9, 1.0, 6.6, 7.4, 8.0, 0.7],
        [8.0, 0.8, 0.8, 8.0, 8.0, 0.8, 1.5, 0.8],
    ],
    // baritone
    [
        [1.8, 2.3, 4.3, 1.6, 2.4, 0.8, 0.9, 1.8],
        [1.0, 1.8, 8.0, 6.9, 4.9, 0.2, 0.4, 0.6],
        [8.0, 1.8, 1.0, 0.7, 7.4, 8.0, 4.4, 0.9],
        [8.0, 8.0, 0.9, 0.8, 8.0, 0.8, 1.0, 0.8],
    ],
    // bass
    [
        [1.3, 0.6, 3.8, 1.1, 1.8, 0.5, 1.9, 1.4],
        [0.5, 0.3, 8.0, 4.2, 3.4, 0.2, 0.6, 0.4],
        [6.0, 0.4, 1.3, 0.7, 7.7, 5.8, 8.0, 0.9],
        [8.0, 0.8, 4.2, 0.8, 8.0, 8.0, 0.8, 0.8],
    ],
];

// ANCHOR: late
/// How long after the beat each singer comes in and moves, in seconds: singers are never quite
/// together.
#[allow(dead_code)]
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
