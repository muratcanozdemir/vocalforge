//! Ways from one vowel to the next: `cargo run --release --example glide -- DIR`.
//!
//! Slides each singer's mouth straight from shape to shape, then again by way of shapes fitted so
//! that the resonances travel evenly. Prints how far each way strays and writes both as WAV files.

use std::{env, fs, io, path::PathBuf};

use vocalforge::fft::fft;
use vocalforge::instrument::Instrument;
use vocalforge::tract::{PLACES, Tube};

const RATE: u32 = 48_000;

#[path = "shared/singers.rs"]
#[allow(dead_code)]
mod singers;
use singers::{SINGERS, VOWEL_SHAPES, singer, wav};

type Shape = [f64; PLACES];

/// How many shapes a way has after the one it starts from.
const STEPS: usize = 8;

/// The first three peaks in the tube's answer to a click.
fn resonances(areas: &Shape, length: f64) -> [f64; 3] {
    const N: usize = 4096;
    let rate = f64::from(RATE);
    let mut tube = Tube::default();
    tube.shape(areas, Tube::sections(length, rate));
    let mut re: Vec<f64> = (0..N)
        .map(|i| tube.advance(f64::from(u8::from(i == 0))))
        .collect();
    let mut im = vec![0.0; N];
    fft(&mut re, &mut im);
    let s: Vec<f64> = (0..N / 2).map(|k| re[k].hypot(im[k]).ln()).collect();
    let mut peaks = (8..N / 2 - 1)
        .filter(|&k| s[k] > s[k - 1] && s[k] >= s[k + 1])
        .map(|k| {
            let bend = s[k - 1] - 2.0 * s[k] + s[k + 1];
            (k as f64 + 0.5 * (s[k - 1] - s[k + 1]) / bend) * rate / N as f64
        });
    std::array::from_fn(|_| peaks.next().unwrap_or(rate / 2.0))
}

/// The straight way: the shape a share `t` of the way from `a` to `b`.
fn between(a: &Shape, b: &Shape, t: f64) -> Shape {
    std::array::from_fn(|i| a[i] + (b[i] - a[i]) * t)
}

// ANCHOR: way
/// Shapes from `a` to `b` whose resonances move from the one's to the other's in even steps of
/// pitch. Each is searched for starting at the one before, so that the mouth does not jump.
fn way(a: &Shape, b: &Shape, length: f64) -> Vec<Shape> {
    let (from, to) = (resonances(a, length), resonances(b, length));
    let mut way = vec![*a];
    let mut at = a.map(f64::ln);
    for step in 1..STEPS {
        let t = step as f64 / STEPS as f64;
        let wanted: [f64; 3] = std::array::from_fn(|i| from[i] * (to[i] / from[i]).powf(t));
        let straight = between(a, b, t).map(f64::ln);
        // Off in resonance counts most; straying from the straight way counts a little, which
        // leads the search to arrive at `b`.
        let cost = |logs: &Shape| -> f64 {
            let found = resonances(&logs.map(f64::exp), length);
            let off: f64 = (0..3).map(|i| (found[i] / wanted[i]).log2().powi(2)).sum();
            let stray: f64 = (0..PLACES).map(|i| (logs[i] - straight[i]).powi(2)).sum();
            off + 1e-3 * stray
        };
        let mut here = cost(&at);
        let mut size = 0.4;
        while size > 0.02 {
            let mut moved = false;
            for i in 0..PLACES {
                for change in [size, -size] {
                    let mut next = at;
                    next[i] = (next[i] + change).clamp(0.2_f64.ln(), 8.0_f64.ln());
                    let there = cost(&next);
                    if there < here {
                        (at, here, moved) = (next, there, true);
                        break;
                    }
                }
            }
            if !moved {
                size *= 0.5;
            }
        }
        way.push(at.map(f64::exp));
    }
    way.push(*b);
    way
}
// ANCHOR_END: way

/// The most, in octaves, that a resonance leaves the range between its two ends on the way.
fn strays(way: &[Shape], length: f64) -> f64 {
    let ends = [way[0], way[way.len() - 1]].map(|s| resonances(&s, length));
    let mut most = 0.0_f64;
    for pair in way.windows(2) {
        // Between two shapes of the way the mouth moves straight.
        for k in 0..8 {
            let found = resonances(&between(&pair[0], &pair[1], f64::from(k) / 8.0), length);
            for i in 0..3 {
                let (low, high) = (ends[0][i].min(ends[1][i]), ends[0][i].max(ends[1][i]));
                most = most
                    .max((low / found[i]).log2())
                    .max((found[i] / high).log2());
            }
        }
    }
    most
}

/// The five vowels on the singer's held note, the mouth taking `ways` from each to the next.
fn sung(part: usize, ways: &[Vec<Shape>]) -> Vec<f64> {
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

fn main() -> io::Result<()> {
    let dir = PathBuf::from(env::args().nth(1).unwrap_or_else(|| "docs/audio".into()));
    fs::create_dir_all(&dir)?;
    for (part, (name, _, length, a)) in SINGERS.into_iter().enumerate() {
        let shapes: Vec<Shape> = [a].into_iter().chain(VOWEL_SHAPES[part]).collect();
        let fitted: Vec<Vec<Shape>> = shapes
            .windows(2)
            .map(|p| way(&p[0], &p[1], length))
            .collect();
        // The straight way is just the two ends: the tract slides from one to the other.
        let straight: Vec<Vec<Shape>> = shapes.windows(2).map(<[Shape]>::to_vec).collect();
        for (pair, (s, f)) in ["a-e", "e-i", "i-o", "o-u"]
            .iter()
            .zip(straight.iter().zip(&fitted))
        {
            println!(
                "{name:9}{pair}  straight {:.2}  fitted {:.2}",
                strays(s, length),
                strays(f, length)
            );
        }
        for (label, ways) in [("straight", &straight), ("fitted", &fitted)] {
            let samples = sung(part, ways);
            fs::write(dir.join(format!("{name}-{label}.wav")), wav(&samples, RATE))?;
        }
    }
    Ok(())
}
