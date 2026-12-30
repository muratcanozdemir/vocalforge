//! Renders for `scripts/compare.py`. Files are raw 64-bit little-endian floats.
//!
//! `follow folds RATE LENGTH CONTROLS OUT`: CONTROLS holds (tension, lungs) every 10 ms. Writes
//! OUT.flow (the glottal flow), OUT.source (its change, softened) and OUT.lips.
//! `follow tube RATE LENGTH SOURCE OUT`: puts SOURCE through the tube and writes OUT.lips.
//! `follow fit RATE LENGTH RESONANCES OUT`: finds the eight areas whose tube resonates nearest to
//! RESONANCES, in Hz from the lowest. Writes OUT.areas and OUT.found.
//!
//! `folds` and `tube` take the areas from a file given after OUT, or else (or for "-") the stock
//! "ah". `folds` then takes BREATH JITTER SHIMMER SOFT, all 0 if left out.

use vocalforge::fft::fft;
use vocalforge::folds::Folds;
use vocalforge::tube::{PLACES, SHAPES, Tube, Walls};

fn read(path: &str) -> std::io::Result<Vec<f64>> {
    Ok(std::fs::read(path)?
        .as_chunks::<8>()
        .0
        .iter()
        .map(|b| f64::from_le_bytes(*b))
        .collect())
}

fn write(path: String, v: &[f64]) -> std::io::Result<()> {
    std::fs::write(
        path,
        v.iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<_>>(),
    )
}

/// The peaks in the tube's answer to a click, lowest first.
fn resonances(areas: &[f64; PLACES], length: f64, rate: f64) -> Vec<f64> {
    const N: usize = 8192;
    let mut tube = Tube::default();
    tube.shape(areas, Tube::sections(length, rate));
    let mut walls = Walls::new(rate);
    let mut re: Vec<f64> = (0..N)
        .map(|i| walls.advance(tube.advance(f64::from(u8::from(i == 0)))))
        .collect();
    let mut im = vec![0.0; N];
    fft(&mut re, &mut im);
    let s: Vec<f64> = (0..N / 2).map(|k| re[k].hypot(im[k]).ln()).collect();
    (2..(6000.0 / rate * N as f64) as usize)
        .filter(|&k| s[k] > s[k - 1] && s[k] >= s[k + 1])
        .map(|k| {
            let bend = s[k - 1] - 2.0 * s[k] + s[k + 1];
            (k as f64 + 0.5 * (s[k - 1] - s[k + 1]) / bend) * rate / N as f64
        })
        .collect()
}

/// How far a shape is from `wanted`, in octaves squared, with a little against jagged shapes so
/// that of two that resonate alike the smoother wins.
fn cost(logs: &[f64; PLACES], wanted: &[f64], length: f64, rate: f64) -> f64 {
    let found = resonances(&logs.map(f64::exp), length, rate);
    let off: f64 = wanted
        .iter()
        .enumerate()
        .map(|(i, w)| found.get(i).map_or(4.0, |f| (f / w).log2().powi(2)))
        .sum();
    let jagged: f64 = logs.windows(2).map(|w| (w[1] - w[0]).powi(2)).sum();
    off + 2e-4 * jagged
}

/// Widens and narrows one place at a time, in ever smaller steps, from several starting shapes.
fn fit(wanted: &[f64], length: f64, rate: f64) -> [f64; PLACES] {
    let (low, high) = (0.2_f64.ln(), 8.0_f64.ln());
    let mut best = ([0.0; PLACES], f64::MAX);
    let starts = SHAPES.into_iter().chain([[3.0; PLACES]]);
    for start in starts {
        let mut at = start.map(f64::ln);
        let mut here = cost(&at, wanted, length, rate);
        let mut step = 0.6;
        while step > 0.01 {
            let mut moved = false;
            for i in 0..PLACES {
                for way in [step, -step] {
                    let mut next = at;
                    next[i] = (next[i] + way).clamp(low, high);
                    let there = cost(&next, wanted, length, rate);
                    if there < here {
                        (at, here, moved) = (next, there, true);
                        break;
                    }
                }
            }
            if !moved {
                step *= 0.5;
            }
        }
        if here < best.1 {
            best = (at, here);
        }
    }
    best.0.map(f64::exp)
}

fn main() -> std::io::Result<()> {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let [what, rate, length, input, out, rest @ ..] = a.as_slice() else {
        panic!("at least five arguments");
    };
    let rate: f64 = rate.parse().expect("rate");
    let length: f64 = length.parse().expect("length");
    let input = read(input)?;
    if what == "fit" {
        let areas = fit(&input, length, rate);
        write(format!("{out}.areas"), &areas)?;
        return write(format!("{out}.found"), &resonances(&areas, length, rate));
    }
    let areas: [f64; PLACES] = match rest.first().filter(|p| *p != "-") {
        Some(path) => read(path)?.try_into().expect("eight areas"),
        None => SHAPES[2],
    };
    if what == "tube" {
        let mut tube = Tube::default();
        tube.shape(&areas, Tube::sections(length, rate));
        let mut walls = Walls::new(rate);
        let lips: Vec<f64> = input
            .iter()
            .map(|&s| walls.advance(tube.advance(s)))
            .collect();
        return write(format!("{out}.lips"), &lips);
    }
    let (frames, _) = input.as_chunks::<2>();
    let hop = rate / 100.0;
    let mut folds = Folds::new(rate, &areas, length);
    if let [_, breath, jitter, shimmer, soft] = rest {
        let number = |s: &String| s.parse::<f64>().expect("number");
        let larynx = &mut folds.larynx;
        (larynx.breath, larynx.jitter) = (number(breath), number(jitter));
        (larynx.shimmer, larynx.soft) = (number(shimmer), number(soft));
    }
    let (mut flow, mut source, mut lips) = (Vec::new(), Vec::new(), Vec::new());
    // A fifth of a second to settle on the first frame, which is thrown away.
    let lead = (0.2 * rate) as usize;
    for i in 0..lead + (frames.len() as f64 * hop) as usize {
        let at = (i.saturating_sub(lead) as f64 / hop).min((frames.len() - 1) as f64);
        let (k, t) = (at as usize, at.fract());
        let next = frames[(k + 1).min(frames.len() - 1)];
        folds.larynx.tension = frames[k][0] + t * (next[0] - frames[k][0]);
        folds.larynx.lungs = frames[k][1] + t * (next[1] - frames[k][1]);
        if i == lead / 4 {
            folds.pluck();
        }
        let out = folds.advance();
        if i >= lead {
            flow.push(folds.flow);
            source.push(folds.source);
            lips.push(out);
        }
    }
    write(format!("{out}.flow"), &flow)?;
    write(format!("{out}.source"), &source)?;
    write(format!("{out}.lips"), &lips)
}
