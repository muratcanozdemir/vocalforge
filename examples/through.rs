//! Sends a source through the tube: `through RATE LENGTH IN OUT [RESONANCE...]`, samples as raw
//! f64. The tube is the tract's "ah", or else the shape that resonates nearest the Hz given.

use std::f64::consts::TAU;
use std::{env, fs, io};

use vocalforge::fft::fft;
use vocalforge::tract::{PLACES, SHAPES, Tube};

/// The soft walls, as in `Tract`.
fn walls(rate: f64) -> impl FnMut(f64) -> f64 {
    let take = 1.0 - (-TAU * 3000.0 / rate).exp();
    let mut soft = 0.0;
    move |x| {
        soft += take * (x - soft);
        soft
    }
}

/// The peaks in the tube's answer to a click, lowest first.
fn resonances(areas: &[f64; PLACES], length: f64, rate: f64) -> Vec<f64> {
    const N: usize = 8192;
    let mut tube = Tube::default();
    tube.shape(areas, Tube::sections(length, rate));
    let mut walls = walls(rate);
    let mut re: Vec<f64> = (0..N)
        .map(|i| walls(tube.advance(f64::from(u8::from(i == 0)))))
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

// ANCHOR: fit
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
    // `NARROWEST` keeps a shape from pinching further than a throat would.
    let narrowest = env::var("NARROWEST").ok().and_then(|v| v.parse().ok());
    let (low, high) = (narrowest.unwrap_or(0.2_f64).ln(), 8.0_f64.ln());
    let mut best = ([0.0; PLACES], f64::MAX);
    let starts = SHAPES.into_iter().chain([[3.0; PLACES]]);
    for start in starts {
        let mut at = start.map(|a| f64::ln(a).clamp(low, high));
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
// ANCHOR_END: fit

fn main() -> io::Result<()> {
    let args: Vec<String> = env::args().skip(1).collect();
    let [rate, length, input, output, wanted @ ..] = args.as_slice() else {
        return Err(io::Error::other(
            "through RATE LENGTH IN OUT [RESONANCE...]",
        ));
    };
    let number = |s: &String| s.parse::<f64>().map_err(io::Error::other);
    let (rate, length) = (number(rate)?, number(length)?);
    let wanted = wanted.iter().map(number).collect::<io::Result<Vec<_>>>()?;
    let areas = if wanted.is_empty() {
        SHAPES[2]
    } else {
        let areas = fit(&wanted, length, rate);
        println!(
            "  areas {areas:.1?}, resonate at {:.0?}",
            resonances(&areas, length, rate)
        );
        areas
    };
    let mut tube = Tube::default();
    tube.shape(&areas, Tube::sections(length, rate));
    let mut walls = walls(rate);
    let out: Vec<u8> = fs::read(input)?
        .as_chunks::<8>()
        .0
        .iter()
        .flat_map(|&bytes| f64::to_le_bytes(walls(tube.advance(f64::from_le_bytes(bytes)))))
        .collect();
    fs::write(output, out)
}
