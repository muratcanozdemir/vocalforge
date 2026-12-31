//! Four short pieces that take each singer through part of their range. Writes each singer's line
//! by itself, for `scripts/mix.py`: `cargo run --release --example pieces -- DIR`.

use std::{env, fs, io, path::PathBuf};

use vocalforge::instrument::Instrument;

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

// ANCHOR: round
/// The round: who comes in when, in the order of `SINGERS`, and how many semitones from the tune
/// each sings. Every two bars another begins, from the bottom up. Only octaves apart, so that all
/// are in one key.
const ROUND: [(f64, i8); 5] = [(32.0, 0), (24.0, 0), (16.0, -12), (8.0, -12), (0.0, -12)];
// ANCHOR_END: round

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

/// A fugue in D minor. The alto states the subject, the soprano answers a fifth up, then tenor,
/// bass and baritone enter in turn; a chain of suspensions brings it to rest in D major. The
/// entries and the ending are written by hand, and the lines around them were filled in by a
/// search that keeps to the rules of counterpoint. In the order of `SINGERS`.
#[rustfmt::skip]
const FUGUE: [&[Note]; 5] = [
    &[(0, 8.0), (69, 1.0), (76, 1.0), (72, 1.0), (71, 0.5), (69, 0.5), (68, 1.0), (69, 1.0), (71, 1.0), (64, 1.0), (62, 1.0), (65, 1.0), (67, 1.0), (69, 1.0), (65, 1.0), (69, 6.0), (64, 1.0), (72, 1.0), (69, 3.0), (71, 3.0), (68, 1.0), (69, 1.0), (65, 1.0), (67, 1.0), (69, 1.0), (69, 4.0), (69, 3.0), (73, 1.0), (74, 1.0), (77, 1.0), (76, 1.0), (73, 1.0), (77, 4.0), (76, 4.0), (74, 4.0), (73, 2.0), (74, 8.0)],
    &[(62, 1.0), (69, 1.0), (65, 1.0), (64, 0.5), (62, 0.5), (61, 1.0), (62, 1.0), (64, 1.0), (57, 1.0), (60, 1.0), (64, 3.0), (64, 3.0), (59, 1.0), (62, 2.0), (64, 1.0), (61, 1.0), (62, 4.0), (64, 3.0), (61, 1.0), (64, 1.0), (57, 1.0), (60, 1.0), (64, 1.0), (68, 1.0), (71, 1.0), (68, 1.0), (64, 1.0), (65, 1.0), (62, 1.0), (64, 1.0), (61, 1.0), (62, 4.0), (64, 4.0), (65, 2.0), (67, 1.0), (69, 1.0), (70, 4.0), (69, 4.0), (67, 4.0), (66, 8.0)],
    &[(0, 20.0), (50, 1.0), (57, 1.0), (53, 1.0), (52, 0.5), (50, 0.5), (49, 1.0), (50, 1.0), (52, 1.0), (45, 1.0), (60, 1.0), (64, 6.0), (59, 1.0), (57, 3.0), (55, 1.0), (57, 1.0), (65, 2.0), (62, 1.0), (57, 1.0), (64, 1.0), (61, 1.0), (57, 1.0), (62, 2.0), (61, 1.0), (57, 1.0), (62, 2.0), (60, 2.0), (60, 2.0), (62, 2.0), (58, 2.0), (57, 2.0), (57, 8.0)],
    &[(0, 40.0), (50, 1.0), (57, 1.0), (53, 1.0), (52, 0.5), (50, 0.5), (49, 1.0), (50, 1.0), (52, 1.0), (45, 1.0), (53, 1.0), (50, 1.0), (52, 2.0), (58, 2.0), (52, 2.0), (57, 2.0), (53, 2.0), (55, 2.0), (52, 2.0), (54, 8.0)],
    &[(0, 28.0), (45, 1.0), (52, 1.0), (48, 1.0), (47, 0.5), (45, 0.5), (44, 1.0), (45, 1.0), (47, 1.0), (40, 1.0), (45, 2.0), (43, 2.0), (53, 1.0), (57, 6.0), (52, 1.0), (50, 2.0), (45, 2.0), (43, 2.0), (48, 2.0), (41, 2.0), (46, 2.0), (40, 2.0), (45, 2.0), (50, 8.0)],
];

fn fugue(part: usize) -> Vec<Note> {
    FUGUE[part].to_vec()
}

/// The soprano's shape for "a" at C5, fitted to the same forte recording as her shape at F5 (to
/// resonances of 850 and 1060 Hz, chosen by matching, and no narrower than 0.6 cm²). The high
/// shape sounds synthetic low down.
const SOPRANO_LOW: [f64; 8] = [2.0, 0.6, 0.6, 0.6, 8.0, 5.6, 8.0, 2.6];

// ANCHOR: line
/// A line sung on "a", the note let go just before the next so that each is heard to begin.
fn sing(part: usize, line: &[Note], beat: f64) -> Vec<f64> {
    let mut tract = singer(part, RATE);
    let sung: Vec<f64> = line
        .iter()
        .filter(|n| n.0 != 0)
        .map(|n| f64::from(n.0))
        .collect();
    if part == 0 && sung.iter().sum::<f64>() < 72.0 * sung.len() as f64 {
        for (place, area) in SOPRANO_LOW.into_iter().enumerate() {
            tract.set(place, area);
        }
    }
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
// ANCHOR_END: line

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
