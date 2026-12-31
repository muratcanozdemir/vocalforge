//! Ways from one vowel to the next: `cargo run --release --example glide -- DIR`.
//!
//! Slides each singer's mouth straight from shape to shape, then again by way of shapes fitted so
//! that the resonances travel evenly. Prints how far each way strays and writes both as WAV files.

use std::{env, fs, io, path::PathBuf};

use vocalforge::glide::{Shape, strays, way};

const RATE: u32 = 48_000;

#[path = "shared/singers.rs"]
#[allow(dead_code)]
mod singers;
use singers::{SINGERS, VOWEL_SHAPES, wav};
#[path = "shared/sung.rs"]
mod sung;
use sung::sung;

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
