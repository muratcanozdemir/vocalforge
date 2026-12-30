//! Renders for `scripts/compare.py`. Files are raw 64-bit little-endian floats.
//!
//! `follow folds RATE LENGTH CONTROLS OUT`: CONTROLS holds (tension, lungs) every 10 ms. Writes
//! OUT.flow (the glottal flow) and OUT.lips.
//! `follow tube RATE LENGTH SOURCE OUT`: puts SOURCE through the tube and writes OUT.lips.

use vocalforge::folds::Folds;
use vocalforge::tube::{SHAPES, Tube, Walls};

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

fn main() -> std::io::Result<()> {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let [what, rate, length, input, out] = a.as_slice() else {
        panic!("five arguments");
    };
    let rate: f64 = rate.parse().expect("rate");
    let length: f64 = length.parse().expect("length");
    let input = read(input)?;
    let ah = SHAPES[2];
    if what == "tube" {
        let mut tube = Tube::default();
        tube.shape(&ah, Tube::sections(length, rate));
        let mut walls = Walls::new(rate);
        let lips: Vec<f64> = input
            .iter()
            .map(|&s| walls.advance(tube.advance(s)))
            .collect();
        return write(format!("{out}.lips"), &lips);
    }
    let (frames, _) = input.as_chunks::<2>();
    let hop = rate / 100.0;
    let mut folds = Folds::new(rate, &ah, length);
    let (mut flow, mut lips) = (Vec::new(), Vec::new());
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
            lips.push(out);
        }
    }
    write(format!("{out}.flow"), &flow)?;
    write(format!("{out}.lips"), &lips)
}
