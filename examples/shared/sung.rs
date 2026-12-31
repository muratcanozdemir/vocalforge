//! A singer going through the five vowels, the mouth moving between them.

use vocalforge::glide::{STEPS, Shape};
use vocalforge::instrument::Instrument;

use super::singers::{SINGERS, singer};

const RATE: u32 = 48_000;

/// The five vowels on the singer's held note, the mouth taking `ways` from each to the next.
pub fn sung(part: usize, ways: &[Vec<Shape>]) -> Vec<f64> {
    let (_, note, ..) = SINGERS[part];
    let span = 3 * RATE as usize / 2;
    let travel = RATE as usize / 8;
    let hear = |shape: &Shape| -> f64 {
        let mut tract = singer(part, RATE);
        for (place, &area) in shape.iter().enumerate() {
            tract.set(place, area);
        }
        tract.note_on(note, 0.8);
        let samples: Vec<f64> = (0..span).map(|_| tract.advance()).collect();
        let own = &samples[span / 5..];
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
    (0..shapes.len() * span)
        .map(|i| {
            let (vowel, into) = (i / span, i % span);
            let mut gain = gains[vowel];
            if vowel > 0 && into < travel {
                let t = into as f64 / travel as f64;
                gain = gains[vowel - 1] + (gains[vowel] - gains[vowel - 1]) * t;
                let way = &ways[vowel - 1];
                if into % (travel / STEPS) == 0 {
                    let next = way[(into / (travel / STEPS) + 1).min(way.len() - 1)];
                    for (place, area) in next.into_iter().enumerate() {
                        tract.set(place, area);
                    }
                }
            }
            (tract.advance() * gain).clamp(-1.0, 1.0)
        })
        .collect()
}
