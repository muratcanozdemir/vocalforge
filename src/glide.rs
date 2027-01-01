//! Ways for the mouth to get from one vowel to another.

use crate::fft::fft;
use crate::tract::{PLACES, Tube};

/// The rate the resonances are read at, in samples a second.
const RATE: f64 = 48_000.0;

/// The areas of a tube at [`PLACES`] places.
pub type Shape = [f64; PLACES];

/// How many shapes a way has after the one it starts from.
pub const STEPS: usize = 8;

/// The first three peaks in the tube's answer to a click.
pub fn resonances(areas: &Shape, length: f64) -> [f64; 3] {
    const N: usize = 4096;
    let rate = RATE;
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
pub fn between(a: &Shape, b: &Shape, t: f64) -> Shape {
    std::array::from_fn(|i| a[i] + (b[i] - a[i]) * t)
}

/// The shape a share `t` of the way through `way`, each of its shapes as long as the next.
pub fn along(way: &[Shape], t: f64) -> Shape {
    let at = t.clamp(0.0, 1.0) * (way.len() - 1) as f64;
    let i = (at as usize).min(way.len() - 2);
    between(&way[i], &way[i + 1], at - i as f64)
}

// ANCHOR: way
/// Shapes from `a` to `b` whose resonances move from the one's to the other's in even steps of
/// pitch. Each is searched for starting at the one before, so that the mouth does not jump.
pub fn way(a: &Shape, b: &Shape, length: f64) -> Vec<Shape> {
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
pub fn strays(way: &[Shape], length: f64) -> f64 {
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
