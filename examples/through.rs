//! Sends a source through the tract's "ah": `through RATE LENGTH IN OUT`, samples as raw f64.

use std::f64::consts::TAU;
use std::{env, fs, io};

use dsp::tract::{SHAPES, Tube};

fn main() -> io::Result<()> {
    let args: Vec<String> = env::args().skip(1).collect();
    let [rate, length, input, output] = args.as_slice() else {
        return Err(io::Error::other("through RATE LENGTH IN OUT"));
    };
    let number = |s: &str| s.parse::<f64>().map_err(io::Error::other);
    let (rate, length) = (number(rate)?, number(length)?);
    let mut tube = Tube::default();
    tube.shape(&SHAPES[2], Tube::sections(length, rate));
    // The soft walls, as in `Tract`.
    let take = 1.0 - (-TAU * 3000.0 / rate).exp();
    let mut soft = 0.0;
    let out: Vec<u8> = fs::read(input)?
        .as_chunks::<8>()
        .0
        .iter()
        .flat_map(|&bytes| {
            soft += take * (tube.advance(f64::from_le_bytes(bytes)) - soft);
            f64::to_le_bytes(soft)
        })
        .collect();
    fs::write(output, out)
}
