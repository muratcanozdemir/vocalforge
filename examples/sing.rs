//! Writes what the tract sings by itself, as WAV files: `cargo run --release --example sing -- DIR`.

use std::{env, fs, io, path::PathBuf};

use dsp::instrument::Instrument;
use dsp::output::limit;
use dsp::tract::{LENGTH, PLAYS, Tract, VIBRATO};

const RATE: u32 = 48_000;

/// Each singer's held note, tube length in cm and the areas `scripts/borrow.py` fitted.
#[rustfmt::skip]
const SINGERS: [(&str, u8, f64, [f64; 8]); 5] = [
    ("soprano", 77, 14.5, [4.0, 1.0, 2.5, 0.9, 8.0, 4.6, 8.0, 3.5]),
    ("alto", 60, 15.5, [4.2, 0.6, 0.9, 1.5, 5.7, 8.0, 8.0, 2.9]),
    ("tenor", 60, 17.0, [4.2, 1.2, 1.1, 0.9, 5.0, 5.7, 8.0, 1.4]),
    ("baritone", 48, 17.5, [4.0, 2.0, 1.6, 1.2, 7.3, 8.0, 4.2, 2.0]),
    ("bass", 48, 18.5, [1.3, 0.3, 0.8, 0.3, 3.2, 3.1, 4.8, 0.8]),
];

/// The shapes for "e", "i", "o" and "u" that `scripts/vowels.py` derived, in the order of
/// `SINGERS`, which has their "a".
#[rustfmt::skip]
const VOWEL_SHAPES: [[[f64; 8]; 4]; 5] = [
    // soprano
    [
        [0.7, 0.4, 2.4, 0.4, 1.1, 0.5, 5.5, 8.0],
        [0.2, 0.2, 2.8, 1.1, 1.3, 0.3, 4.1, 8.0],
        [1.6, 0.4, 0.7, 0.2, 2.6, 3.9, 7.0, 0.9],
        [3.3, 0.8, 1.1, 0.8, 8.0, 3.4, 8.0, 1.7],
    ],
    // alto
    [
        [1.4, 1.3, 3.3, 2.7, 2.8, 1.4, 1.8, 0.7],
        [3.9, 6.9, 8.0, 0.9, 1.3, 0.2, 1.0, 2.4],
        [7.3, 0.4, 0.9, 1.5, 7.9, 8.0, 8.0, 1.1],
        [8.0, 8.0, 0.8, 0.8, 8.0, 0.8, 2.2, 0.8],
    ],
    // tenor
    [
        [7.7, 4.0, 5.7, 2.6, 3.0, 1.6, 3.0, 3.2],
        [0.2, 0.4, 4.5, 3.9, 8.0, 1.3, 0.7, 0.3],
        [8.0, 0.8, 0.9, 1.0, 6.6, 7.4, 8.0, 0.7],
        [8.0, 0.8, 0.8, 8.0, 8.0, 0.8, 1.5, 0.8],
    ],
    // baritone
    [
        [1.8, 2.3, 4.3, 1.6, 2.4, 0.8, 0.9, 1.8],
        [1.0, 1.8, 8.0, 6.9, 4.9, 0.2, 0.4, 0.6],
        [8.0, 1.8, 1.0, 0.7, 7.4, 8.0, 4.4, 0.9],
        [8.0, 8.0, 0.9, 0.8, 8.0, 0.8, 1.0, 0.8],
    ],
    // bass
    [
        [1.3, 0.6, 3.8, 1.1, 1.8, 0.5, 1.9, 1.4],
        [0.5, 0.3, 8.0, 4.2, 3.4, 0.2, 0.6, 0.4],
        [6.0, 0.4, 1.3, 0.7, 7.7, 5.8, 8.0, 0.9],
        [8.0, 0.8, 4.2, 0.8, 8.0, 8.0, 0.8, 0.8],
    ],
];

/// How long after the beat each singer comes in and moves, in seconds: singers are never quite
/// together.
const LATE: [f64; 5] = [0.0, 0.045, 0.02, 0.065, 0.03];

/// `samples` begun `part`'s lateness after the others, and as long as before.
fn late(part: usize, mut samples: Vec<f64>) -> Vec<f64> {
    let length = samples.len();
    let wait = (LATE[part] * f64::from(RATE)) as usize;
    samples.splice(0..0, std::iter::repeat_n(0.0, wait));
    samples.truncate(length);
    samples
}

/// One singer through "a", "e", "i", "o" and "u" on one note, without a break, at the same power
/// as `line`. Each vowel is sung from start to end by the same voice, and one fades into the next:
/// a mouth slid from one fitted shape to another passes through shapes whose resonances sweep.
fn vowels(part: usize, note: u8) -> Vec<f64> {
    let (_, _, length, a) = SINGERS[part];
    let span = 3 * RATE as usize / 2;
    let (end, fade) = (5 * span, RATE as usize / 8);
    let mut mix = vec![0.0; end + RATE as usize / 2];
    for (v, areas) in [a].into_iter().chain(VOWEL_SHAPES[part]).enumerate() {
        let mut tract = Tract::new(f64::from(RATE));
        tract.join(part as u32);
        tract.set(LENGTH, length);
        tract.set(VIBRATO, 25.0);
        for (place, area) in areas.into_iter().enumerate() {
            tract.set(place, area);
        }
        tract.note_on(note, 0.8);
        let mut samples: Vec<f64> = (0..end).map(|_| tract.advance()).collect();
        tract.note_off(note);
        samples.extend((end..mix.len()).map(|_| tract.advance()));
        // The shapes pass very unlike amounts of sound, far more so than a singer's vowels do.
        let own = &samples[v * span + span / 5..(v + 1) * span];
        let gain = (own.len() as f64 / own.iter().map(|s| s * s).sum::<f64>()).sqrt();
        for (i, (into, s)) in mix.iter_mut().zip(samples).enumerate() {
            // Up as this vowel begins and down as the next does.
            let ramp = |at: usize| ((i as f64 - at as f64) / fade as f64 + 0.5).clamp(0.0, 1.0);
            let up = if v == 0 { 1.0 } else { ramp(v * span) };
            let down = if v == 4 { 0.0 } else { ramp((v + 1) * span) };
            *into += s * gain * (up - down);
        }
    }
    late(part, mix)
}

/// At the same power as every other singer.
fn level(samples: Vec<f64>) -> Vec<f64> {
    let power = samples.iter().map(|s| s * s).sum::<f64>() / samples.len() as f64;
    samples.iter().map(|s| s / power.sqrt()).collect()
}

/// The singers together, as loud as they can be without clipping.
fn mix(lines: &[Vec<f64>]) -> Vec<f64> {
    let mix: Vec<f64> = (0..lines[0].len())
        .map(|i| lines.iter().map(|l| l[i]).sum())
        .collect();
    let peak = mix.iter().fold(0.0_f64, |m, s| m.max(s.abs()));
    mix.iter().map(|s| 0.9 * s / peak).collect()
}

/// A short chorale written for these five: each chord's notes in the order of `SINGERS`, and its
/// length in seconds.
#[rustfmt::skip]
const CHORALE: [([u8; 5], f64); 12] = [
    ([76, 60, 55, 52, 48], 2.2), // C
    ([74, 59, 55, 50, 43], 2.2), // G
    ([76, 60, 57, 52, 45], 2.2), // Am
    ([76, 59, 55, 52, 43], 2.2), // Em
    ([77, 60, 57, 53, 41], 2.2), // F
    ([76, 60, 55, 52, 48], 3.0), // C
    ([77, 62, 57, 53, 50], 2.2), // Dm
    ([74, 62, 55, 50, 43], 2.2), // G
    ([76, 64, 57, 52, 45], 2.2), // Am
    ([77, 65, 60, 53, 41], 2.2), // F
    ([74, 62, 59, 53, 43], 3.0), // G7
    ([76, 64, 60, 55, 48], 5.0), // C
];

/// One singer's line of the chorale, at a set loudness so that no one drowns the others.
fn line(part: usize) -> Vec<f64> {
    let (_, _, length, areas) = SINGERS[part];
    let mut tract = Tract::new(f64::from(RATE));
    for (i, area) in areas.into_iter().enumerate() {
        tract.set(i, area);
    }
    tract.join(part as u32);
    tract.set(LENGTH, length);
    tract.set(VIBRATO, 25.0);
    let mut samples = Vec::new();
    let mut held = None;
    let mut sing = |tract: &mut Tract, seconds: f64| {
        samples.extend((0..(seconds * f64::from(RATE)) as usize).map(|_| tract.advance()));
    };
    for (notes, seconds) in CHORALE {
        // A note that the next chord keeps is held through.
        if held != Some(notes[part]) {
            if let Some(old) = held {
                tract.note_off(old);
            }
            tract.note_on(notes[part], 0.8);
            held = Some(notes[part]);
        }
        sing(&mut tract, seconds);
    }
    if let Some(old) = held {
        tract.note_off(old);
    }
    sing(&mut tract, 0.5);
    late(part, level(samples))
}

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
    let chorale: Vec<Vec<f64>> = (0..SINGERS.len()).map(line).collect();
    fs::write(dir.join("choir.wav"), wav(&mix(&chorale)))?;
    // Each on their own held note, then all on the chorale's last chord.
    for (part, (name, note, ..)) in SINGERS.into_iter().enumerate() {
        let alone = mix(&[vowels(part, note)]);
        fs::write(dir.join(format!("{name}-vowels.wav")), wav(&alone))?;
    }
    let chord = CHORALE[CHORALE.len() - 1].0;
    let together: Vec<Vec<f64>> = (0..SINGERS.len()).map(|p| vowels(p, chord[p])).collect();
    fs::write(dir.join("choir-vowels.wav"), wav(&mix(&together)))?;
    Ok(())
}
