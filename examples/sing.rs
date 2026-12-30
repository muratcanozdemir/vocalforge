//! Writes what the tract sings by itself, as WAV files: `cargo run --release --example sing -- DIR`.

use std::{env, fs, io, path::PathBuf};

use dsp::instrument::Instrument;
use dsp::output::limit;
use dsp::tract::{PLAYS, Tract};

const RATE: u32 = 48_000;

fn wav(samples: &[f64]) -> Vec<u8> {
    let data = samples.len() as u32 * 2;
    let mut out = Vec::new();
    out.extend(b"RIFF");
    out.extend((36 + data).to_le_bytes());
    out.extend(b"WAVEfmt ");
    out.extend(16u32.to_le_bytes());
    for half in [1u16, 1] {
        out.extend(half.to_le_bytes());
    }
    out.extend(RATE.to_le_bytes());
    out.extend((RATE * 2).to_le_bytes());
    for half in [2u16, 16] {
        out.extend(half.to_le_bytes());
    }
    out.extend(b"data");
    out.extend(data.to_le_bytes());
    for &s in samples {
        out.extend(((s.clamp(-1.0, 1.0) * 32767.0) as i16).to_le_bytes());
    }
    out
}

fn main() -> io::Result<()> {
    let dir = PathBuf::from(env::args().nth(1).unwrap_or_else(|| "docs/audio".into()));
    fs::create_dir_all(&dir)?;
    for (tune, name, seconds) in [(1.0, "daisy", 16.0), (2.0, "vowels", 4.5)] {
        let mut tract = Tract::new(f64::from(RATE));
        tract.set(PLAYS, tune);
        let samples: Vec<f64> = (0..(seconds * f64::from(RATE)) as usize)
            .map(|_| limit(tract.advance()))
            .collect();
        fs::write(dir.join(format!("{name}.wav")), wav(&samples))?;
    }
    Ok(())
}
