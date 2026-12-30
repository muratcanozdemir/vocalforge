//! Writes what the tract sings by itself, as WAV files: `cargo run --release --example sing -- DIR`.

use std::{env, fs, io, path::PathBuf};

use dsp::instrument::Instrument;
use dsp::output::limit;
use dsp::tract::{LENGTH, PLAYS, Tract, VIBRATO};

const RATE: u32 = 48_000;

/// Each singer's held note, tube length in cm and the areas `scripts/borrow.py` fitted.
#[rustfmt::skip]
const SINGERS: [(&str, u8, f64, [f64; 8]); 5] = [
    ("soprano", 72, 14.5, [2.2, 0.9, 1.6, 1.0, 5.6, 2.0, 2.8, 3.2]),
    ("alto", 60, 15.5, [4.2, 0.6, 0.9, 1.5, 5.7, 8.0, 8.0, 2.9]),
    ("tenor", 60, 17.0, [4.2, 1.2, 1.1, 0.9, 5.0, 5.7, 8.0, 1.4]),
    ("baritone", 48, 17.5, [4.0, 2.0, 1.6, 1.2, 7.3, 8.0, 4.2, 2.0]),
    ("bass", 48, 18.5, [1.3, 0.3, 0.8, 0.3, 3.2, 3.1, 4.8, 0.8]),
];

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
    for (name, note, length, areas) in SINGERS {
        let mut tract = Tract::new(f64::from(RATE));
        for (i, area) in areas.into_iter().enumerate() {
            tract.set(i, area);
        }
        tract.set(LENGTH, length);
        tract.set(VIBRATO, 25.0);
        tract.note_on(note, 0.8);
        let samples: Vec<f64> = (0..4 * RATE)
            .map(|i| {
                if i == 7 * RATE / 2 {
                    tract.note_off(note);
                }
                limit(tract.advance())
            })
            .collect();
        fs::write(dir.join(format!("{name}.wav")), wav(&samples))?;
    }
    Ok(())
}
