//! Four short pieces that take each singer through part of their range. Writes each singer's line
//! by itself, for `scripts/mix.py`: `cargo run --release --example pieces -- DIR`.

use std::{env, fs, io, path::PathBuf};

#[path = "shared/singers.rs"]
mod singers;
use singers::{SINGERS, wav};
#[path = "shared/music.rs"]
#[allow(dead_code)]
mod music;
use music::{Note, RATE, climb, fugue, grace, round, sing};

fn main() -> io::Result<()> {
    let dir = PathBuf::from(env::args().nth(1).unwrap_or_else(|| "docs/audio".into()));
    type Piece = fn(usize) -> Vec<Note>;
    let pieces: [(&str, Piece, f64); 4] = [
        ("round", round, 0.42),
        ("grace", grace, 0.55),
        ("climb", climb, 0.5),
        ("fugue", fugue, 0.5),
    ];
    for (name, piece, beat) in pieces {
        fs::create_dir_all(dir.join(name))?;
        let lines: Vec<Vec<f64>> = (0..SINGERS.len())
            .map(|part| sing(part, &piece(part), beat))
            .collect();
        let length = lines.iter().map(Vec::len).max().unwrap_or(0);
        for ((singer, ..), mut line) in SINGERS.into_iter().zip(lines) {
            line.resize(length, 0.0);
            let peak = line.iter().fold(1e-9_f64, |m, s| m.max(s.abs()));
            let scaled: Vec<f64> = line.iter().map(|s| 0.9 * s / peak).collect();
            fs::write(
                dir.join(name).join(format!("{singer}.wav")),
                wav(&scaled, RATE),
            )?;
        }
    }
    Ok(())
}
