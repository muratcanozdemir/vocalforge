//! Writes what the tract sings by itself, as WAV files: `cargo run --release --example sing -- DIR`.

use std::{env, fs, io, path::PathBuf};

use vocalforge::instrument::Instrument;
use vocalforge::output::limit;
use vocalforge::tract::{LENGTH, PLAYS, Tract, VIBRATO};

const RATE: u32 = 48_000;

#[path = "shared/singers.rs"]
mod singers;
use singers::{SINGERS, VOWEL_SHAPES, singer, wav};
#[path = "shared/music.rs"]
#[allow(dead_code)]
mod music;
use music::{CHORALE, late, line};

// ANCHOR: fade
/// One singer through "a", "e", "i", "o" and "u" on one note, without a break, at the same power
/// as `line`. Each vowel is sung from start to end by the same voice, and one fades into the next:
/// a mouth slid from one fitted shape to another passes through shapes whose resonances sweep.
fn vowels(part: usize, note: u8) -> Vec<f64> {
    let a = SINGERS[part].3;
    let span = 3 * RATE as usize / 2;
    let (end, fade) = (5 * span, RATE as usize / 8);
    let mut mix = vec![0.0; end + RATE as usize / 2];
    for (v, areas) in [a].into_iter().chain(VOWEL_SHAPES[part]).enumerate() {
        let mut tract = singer(part, RATE);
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
// ANCHOR_END: fade

/// The singers together, as loud as they can be without clipping.
fn mix(lines: &[Vec<f64>]) -> Vec<f64> {
    let mix: Vec<f64> = (0..lines[0].len())
        .map(|i| lines.iter().map(|l| l[i]).sum())
        .collect();
    let peak = mix.iter().fold(0.0_f64, |m, s| m.max(s.abs()));
    mix.iter().map(|s| 0.9 * s / peak).collect()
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
        fs::write(dir.join(format!("{name}.wav")), wav(&samples, RATE))?;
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
        fs::write(dir.join(format!("{name}.wav")), wav(&samples, RATE))?;
    }
    let chorale: Vec<Vec<f64>> = (0..SINGERS.len()).map(line).collect();
    fs::write(dir.join("choir.wav"), wav(&mix(&chorale), RATE))?;
    // Each on their own held note, then all on the chorale's last chord.
    for (part, (name, note, ..)) in SINGERS.into_iter().enumerate() {
        let alone = mix(&[vowels(part, note)]);
        fs::write(dir.join(format!("{name}-vowels.wav")), wav(&alone, RATE))?;
    }
    let chord = CHORALE[CHORALE.len() - 1].0;
    let together: Vec<Vec<f64>> = (0..SINGERS.len()).map(|p| vowels(p, chord[p])).collect();
    fs::write(dir.join("choir-vowels.wav"), wav(&mix(&together), RATE))?;
    Ok(())
}
