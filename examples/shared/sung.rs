//! A singer going through the five vowels, the mouth moving between them.

use vocalforge::glide::{Shape, along};
use vocalforge::instrument::Instrument;

use super::singers::{SINGERS, singer};

const RATE: u32 = 48_000;

/// The samples in each vowel, and in the move to it.
pub const SPAN: usize = 3 * RATE as usize / 2;
pub const TRAVEL: usize = RATE as usize / 8;
/// How often the mouth is moved on its way, in samples: as often as the tube takes a new shape.
const MOVE: usize = 32;

/// The five vowels on the singer's held note, the mouth taking `ways` from each to the next.
pub fn sung(part: usize, ways: &[Vec<Shape>]) -> Vec<f64> {
    let (_, note, ..) = SINGERS[part];
    let hear = |shape: &Shape| -> f64 {
        let mut tract = singer(part, RATE);
        for (place, &area) in shape.iter().enumerate() {
            tract.set(place, area);
        }
        tract.note_on(note, 0.8);
        let samples: Vec<f64> = (0..SPAN).map(|_| tract.advance()).collect();
        let own = &samples[SPAN / 5..];
        (own.iter().map(|s| s * s).sum::<f64>() / own.len() as f64).sqrt()
    };
    // The shapes pass very unlike amounts of sound, so each vowel is brought to the same power.
    let shapes: Vec<Shape> = std::iter::once(ways[0][0])
        .chain(ways.iter().map(|w| w[w.len() - 1]))
        .collect();
    let gains: Vec<f64> = shapes.iter().map(|s| 0.15 / hear(s)).collect();
    let mut tract = singer(part, RATE);
    for (place, &area) in shapes[0].iter().enumerate() {
        tract.set(place, area);
    }
    tract.note_on(note, 0.8);
    (0..shapes.len() * SPAN)
        .map(|i| {
            let (vowel, into) = (i / SPAN, i % SPAN);
            let mut gain = gains[vowel];
            if vowel > 0 && into < TRAVEL + MOVE {
                let t = (into as f64 / TRAVEL as f64).min(1.0);
                gain = gains[vowel - 1] + (gains[vowel] - gains[vowel - 1]) * t;
                if into % MOVE == 0 {
                    // Moved bit by bit from here, so that the mouth passes through the very
                    // shapes of the way, without lagging behind and cutting its corners.
                    tract.follow(0.0);
                    for (place, area) in along(&ways[vowel - 1], t).into_iter().enumerate() {
                        tract.set(place, area);
                    }
                }
            }
            (tract.advance() * gain).clamp(-1.0, 1.0)
        })
        .collect()
}
