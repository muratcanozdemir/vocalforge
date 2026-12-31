//! Three short pieces that take each singer through part of their range. Writes each singer's line
//! by itself, for `scripts/mix.py`: `cargo run --release --example pieces -- DIR`.

use std::{env, fs, io, path::PathBuf};

use dsp::instrument::Instrument;

#[path = "shared/singers.rs"]
mod singers;
use singers::{LATE, SINGERS, singer, wav};

const RATE: u32 = 48_000;

/// A note, or 0 for a rest, and its length in beats.
type Note = (u8, f64);

/// *Frère Jacques*, a French round, in F. Middle C is 60.
#[rustfmt::skip]
const JACQUES: [Note; 32] = [
    (65, 1.0), (67, 1.0), (69, 1.0), (65, 1.0), (65, 1.0), (67, 1.0), (69, 1.0), (65, 1.0),
    (69, 1.0), (70, 1.0), (72, 2.0), (69, 1.0), (70, 1.0), (72, 2.0),
    (72, 0.5), (74, 0.5), (72, 0.5), (70, 0.5), (69, 1.0), (65, 1.0),
    (72, 0.5), (74, 0.5), (72, 0.5), (70, 0.5), (69, 1.0), (65, 1.0),
    (65, 1.0), (60, 1.0), (65, 2.0), (65, 1.0), (60, 1.0), (65, 2.0),
];

/// The round: who comes in when, in the order of `SINGERS`, and how many semitones from the tune
/// each sings. Every two bars another begins, from the bottom up. Only octaves apart, so that all
/// are in one key.
const ROUND: [(f64, i8); 5] = [(32.0, 0), (24.0, 0), (16.0, -12), (8.0, -12), (0.0, -12)];

/// *New Britain*, the tune of "Amazing Grace", in G, a phrase at a time.
#[rustfmt::skip]
const GRACE: [&[Note]; 4] = [
    &[(62, 1.0), (67, 2.0), (71, 0.5), (67, 0.5), (71, 2.0), (69, 1.0), (67, 2.0), (64, 1.0), (62, 2.0)],
    &[(62, 1.0), (67, 2.0), (71, 0.5), (67, 0.5), (71, 2.0), (69, 1.0), (74, 5.0)],
    &[(71, 1.0), (74, 2.0), (71, 0.5), (67, 0.5), (71, 2.0), (69, 1.0), (67, 2.0), (64, 1.0), (62, 2.0)],
    &[(62, 1.0), (67, 2.0), (71, 0.5), (67, 0.5), (71, 2.0), (69, 1.0), (67, 6.0)],
];

/// The round, at 0.42 s a beat.
fn round(part: usize) -> Vec<Note> {
    let (entry, shift) = ROUND[part];
    let tune = JACQUES
        .iter()
        .map(|&(n, b)| (n.strict_add_signed(shift), b));
    let mut line = vec![(0, entry)];
    line.extend(tune.clone().chain(tune));
    line
}

/// The tune passed from the bass and baritone up to the alto, then the soprano and tenor in
/// octaves. Whoever does not lead holds a chord's note under the phrase.
fn grace(part: usize) -> Vec<Note> {
    // Who leads each phrase, and in which octave.
    const TURNS: [&[(usize, i8)]; 4] = [&[(4, -12)], &[(3, -12)], &[(1, 0)], &[(0, 0), (2, -12)]];
    const UNDER: [[u8; 5]; 4] = [
        [74, 62, 55, 50, 43], // G
        [74, 66, 57, 50, 38], // D
        [72, 64, 55, 52, 48], // C
        [74, 62, 59, 55, 43], // G
    ];
    let mut line = Vec::new();
    for (i, phrase) in GRACE.into_iter().enumerate() {
        if let Some(&(_, shift)) = TURNS[i].iter().find(|t| t.0 == part) {
            line.extend(phrase.iter().map(|&(n, b)| (n.strict_add_signed(shift), b)));
        } else {
            let beats = phrase.iter().map(|n| n.1).sum();
            // The soprano waits for her turn but joins under the end.
            let held = if part == 0 && i < 2 {
                0
            } else {
                UNDER[i][part]
            };
            line.push((held, beats));
        }
    }
    line
}

/// Each in turn, from the bass, climbs a chord through an octave and a half and holds the top,
/// then all come down to a close.
fn climb(part: usize) -> Vec<Note> {
    // A C chord for those with a C, E or A at the bottom of their range.
    #[rustfmt::skip]
    const STEPS: [[u8; 5]; 5] = [
        [64, 67, 72, 76, 79], // soprano
        [57, 60, 64, 69, 72], // alto
        [52, 55, 60, 64, 67], // tenor
        [45, 48, 52, 57, 60], // baritone
        [40, 43, 48, 52, 55], // bass
    ];
    let turn = (4 - part) as f64;
    let mut line = vec![(0, 2.0 * turn)];
    line.extend(STEPS[part].map(|n| (n, 0.5)));
    // Held until the last has arrived.
    line.push((STEPS[part][4], 2.0 * part as f64 + 2.0));
    line.extend([[77, 69, 60, 53, 41], [74, 67, 59, 50, 43]].map(|chord| (chord[part], 3.0)));
    line.push(([76, 67, 60, 55, 48][part], 6.0));
    line
}

/// A line sung on "a", the note let go just before the next so that each is heard to begin.
fn sing(part: usize, line: &[Note], beat: f64) -> Vec<f64> {
    let mut tract = singer(part, RATE);
    let samples = |seconds: f64| (seconds * f64::from(RATE)).round() as usize;
    let mut out = vec![0.0; samples(LATE[part])];
    let mut beats = 0.0;
    for &(note, length) in line {
        beats += length;
        // Counted from the start, so that no rounding builds up between the lines.
        let end = samples(LATE[part] + beats * beat);
        if note != 0 {
            tract.note_on(note, 0.8);
        }
        while out.len() < end.saturating_sub(samples(0.04)) {
            out.push(tract.advance());
        }
        tract.note_off(note);
        while out.len() < end {
            out.push(tract.advance());
        }
    }
    out.extend((0..samples(0.6)).map(|_| tract.advance()));
    out
}

fn main() -> io::Result<()> {
    let dir = PathBuf::from(env::args().nth(1).unwrap_or_else(|| "docs/audio".into()));
    type Piece = fn(usize) -> Vec<Note>;
    let pieces: [(&str, Piece, f64); 3] = [
        ("round", round, 0.42),
        ("grace", grace, 0.55),
        ("climb", climb, 0.5),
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
