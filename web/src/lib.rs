//! The browser's view of the voice: plain exported functions. The singers and their music are the
//! very files the examples use, so what the book plays is what they write.
//!
//! Whatever a function computes is left in one buffer: it returns how many numbers, and `out`
//! says where they are.

use std::cell::RefCell;

use vocalforge::fft::fft;
use vocalforge::glide::{Shape, along, resonances, way};
use vocalforge::instrument::Instrument;
use vocalforge::output::limit;
use vocalforge::tract::{
    BRANCH, CLOSING, EFFORT, LENGTH, NOSE, NOSE_LENGTH, PLACES, SHAPES, Tract, Tube, VIBRATO,
};
use vocalforge::voice::{Life, glottis};

#[path = "../../examples/shared/music.rs"]
#[allow(dead_code)]
mod music;
#[path = "../../examples/shared/singers.rs"]
#[allow(dead_code)]
mod singers;
#[path = "../../examples/shared/sung.rs"]
mod sung;
#[path = "../../examples/shared/technique.rs"]
mod technique;

use music::{CHORALE, RATE, climb, fugue, grace, line, round, sing};
use singers::{LATE, SINGERS, VOWEL_SHAPES};

/// The size of the block that an AudioWorklet asks for.
const BLOCK: usize = 128;

thread_local! {
    static OUT: RefCell<Vec<f32>> = const { RefCell::new(Vec::new()) };
    static LIVE: RefCell<Option<Box<Tract>>> = const { RefCell::new(None) };
}

fn give(values: impl IntoIterator<Item = f64>) -> u32 {
    OUT.with_borrow_mut(|out| {
        out.clear();
        out.extend(values.into_iter().map(|v| v as f32));
        out.len() as u32
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn out() -> *const f32 {
    OUT.with_borrow(|out| out.as_ptr())
}

fn part(singer: u32) -> usize {
    (singer as usize).min(SINGERS.len() - 1)
}

/// The singer's shape for a vowel: 0 to 4 for "a", "e", "i", "o", "u".
fn areas(part: usize, vowel: usize) -> Shape {
    match vowel.checked_sub(1) {
        None => SINGERS[part].3,
        Some(v) => VOWEL_SHAPES[part][v.min(3)],
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn area(who: u32, vowel: u32, place: u32) -> f64 {
    areas(part(who), vowel as usize)[(place as usize).min(PLACES - 1)]
}

#[unsafe(no_mangle)]
pub extern "C" fn tube_length(who: u32) -> f64 {
    SINGERS[part(who)].2
}

#[unsafe(no_mangle)]
pub extern "C" fn held_note(who: u32) -> u32 {
    u32::from(SINGERS[part(who)].1)
}

/* The one that is played by hand, in the audio thread. */

#[unsafe(no_mangle)]
pub extern "C" fn init(sample_rate: f64) {
    LIVE.set(Some(Box::new(Tract::new(sample_rate))));
}

#[unsafe(no_mangle)]
pub extern "C" fn note_on(note: u32, velocity: f64) {
    LIVE.with_borrow_mut(|t| {
        if let Some(t) = t {
            t.note_on(note.min(127) as u8, velocity);
        }
    });
}

#[unsafe(no_mangle)]
pub extern "C" fn note_off(note: u32) {
    LIVE.with_borrow_mut(|t| {
        if let Some(t) = t {
            t.note_off(note.min(127) as u8);
        }
    });
}

#[unsafe(no_mangle)]
pub extern "C" fn set_control(control: u32, value: f64) {
    LIVE.with_borrow_mut(|t| {
        if let Some(t) = t {
            t.set(control as usize, value);
        }
    });
}

#[unsafe(no_mangle)]
pub extern "C" fn render() -> u32 {
    LIVE.with_borrow_mut(|t| match t {
        Some(t) => give((0..BLOCK).map(|_| limit(t.advance()))),
        None => give([0.0; BLOCK]),
    })
}

/* Whole sounds, computed at once. */

/// A singer's held note, four seconds of it. `life` turns things on by bits: 1 jitter and
/// shimmer, 2 the slow wandering, 4 the mouth's wobble, 8 the scoop, 16 vibrato.
#[unsafe(no_mangle)]
pub extern "C" fn held(who: u32, effort: f64, corner: f64, life: u32) -> u32 {
    let part = part(who);
    let (_, note, length, shape) = SINGERS[part];
    // Set up as `examples/sing.rs` sets up its held notes.
    let mut tract = Tract::new(f64::from(RATE));
    for (place, area) in shape.into_iter().enumerate() {
        tract.set(place, area);
    }
    tract.set(LENGTH, length);
    tract.set(VIBRATO, 25.0);
    tract.set(EFFORT, effort);
    tract.set(CLOSING, corner);
    let on = |bit: u32| f64::from(u8::from(life & bit != 0));
    tract.liven(Life::Cycles, on(1));
    tract.liven(Life::Wander, on(2));
    tract.loosen(on(4));
    tract.liven(Life::Scoop, on(8));
    if life & 16 == 0 {
        tract.set(VIBRATO, 0.0);
    }
    tract.note_on(note, 0.8);
    give((0..4 * RATE).map(|i| {
        if i == 7 * RATE / 2 {
            tract.note_off(note);
        }
        limit(tract.advance())
    }))
}

/// One singer's line: piece 0 is the chorale, 1 to 4 the round, grace, climb and fugue.
#[unsafe(no_mangle)]
pub extern "C" fn piece(which: u32, who: u32) -> u32 {
    let part = part(who);
    give(match which {
        1 => sing(part, &round(part), 0.42),
        2 => sing(part, &grace(part), 0.55),
        3 => sing(part, &climb(part), 0.5),
        4 => sing(part, &fugue(part), 0.5),
        _ => line(part),
    })
}

/// The notes of a piece for one singer, as triples: start and length in seconds, and the note.
#[unsafe(no_mangle)]
pub extern "C" fn score(which: u32, who: u32) -> u32 {
    let part = part(who);
    let (notes, beat) = match which {
        1 => (round(part), 0.42),
        2 => (grace(part), 0.55),
        3 => (climb(part), 0.5),
        4 => (fugue(part), 0.5),
        _ => (
            CHORALE
                .iter()
                .map(|(notes, seconds)| (notes[part], *seconds))
                .collect(),
            1.0,
        ),
    };
    let mut at = LATE[part];
    let mut out = Vec::new();
    for (note, beats) in notes {
        if note != 0 {
            out.extend([at, beats * beat, f64::from(note)]);
        }
        at += beats * beat;
    }
    give(out)
}

/// The five vowels on a singer's note, the mouth sliding straight or going by fitted shapes.
/// Before the sound come three numbers for each `TRACE`th of a second: the first resonances.
#[unsafe(no_mangle)]
pub extern "C" fn vowels(who: u32, fitted: u32) -> u32 {
    let part = part(who);
    let shapes: Vec<Shape> = (0..5).map(|v| areas(part, v)).collect();
    let length = SINGERS[part].2;
    let ways: Vec<Vec<Shape>> = shapes
        .windows(2)
        .map(|p| {
            if fitted != 0 {
                way(&p[0], &p[1], length)
            } else {
                p.to_vec()
            }
        })
        .collect();
    let mut trace = Vec::new();
    // As `sung` times it.
    let every = RATE as usize * TRACE / 1000;
    for step in 0..5 * sung::SPAN / every {
        let at = step * every;
        let (vowel, into) = (at / sung::SPAN, at % sung::SPAN);
        let shape = match vowel.checked_sub(1) {
            Some(before) if into < sung::TRAVEL => {
                along(&ways[before], into as f64 / sung::TRAVEL as f64)
            }
            _ => shapes[vowel],
        };
        trace.extend(resonances(&shape, length));
    }
    let sound = sung::sung(part, &ways);
    give(trace.into_iter().chain(sound))
}

/// Milliseconds between two readings of the resonances in `vowels`.
const TRACE: usize = 25;

/// The list of takes in `examples/shared/technique.rs`, as JSON, a number for each byte.
#[unsafe(no_mangle)]
pub extern "C" fn takes() -> u32 {
    let list: Vec<String> = technique::TAKES
        .iter()
        .map(|t| {
            format!(
                r#"{{"name":{:?},"versions":{:?},"who":{:?},"choir":{},"picture":{:?}}}"#,
                t.name, t.versions, t.who, t.choir, t.picture
            )
        })
        .collect();
    give(format!("[{}]", list.join(",")).bytes().map(f64::from))
}

/// A take of `examples/shared/technique.rs`: which one, which version of it and by whom.
#[unsafe(no_mangle)]
pub extern "C" fn technique(which: u32, version: u32, who: u32) -> u32 {
    give(technique::take(
        which as usize,
        version as usize,
        who as usize,
    ))
}

/* What the page draws. */

/// The mouths of the last `technique`: how many singers, how many looks at each, then each
/// singer's looks, of `technique::LOOK` numbers.
#[unsafe(no_mangle)]
pub extern "C" fn mouths() -> u32 {
    let mut all = technique::mouths();
    let most = all.iter().map(Vec::len).max().unwrap_or(0);
    // One who stopped sooner stays as they were.
    for looks in &mut all {
        while looks.len() < most {
            looks.extend_from_within(looks.len() - technique::LOOK..);
        }
    }
    let head = [all.len(), most / technique::LOOK].map(|n| n as f64);
    give(
        head.into_iter()
            .chain(all.iter().flatten().map(|&v| f64::from(v))),
    )
}

/// The nose, for drawing: its areas, where it branches off and its length beside the mouth's.
#[unsafe(no_mangle)]
pub extern "C" fn nose() -> u32 {
    give(NOSE.into_iter().chain([BRANCH, NOSE_LENGTH]))
}

/// How strongly the tube answers at each frequency up to 5 kHz, in dB.
#[unsafe(no_mangle)]
#[allow(clippy::too_many_arguments)]
pub extern "C" fn response(
    a: f64,
    b: f64,
    c: f64,
    d: f64,
    e: f64,
    f: f64,
    g: f64,
    h: f64,
    length: f64,
) -> u32 {
    const N: usize = 8192;
    let rate = f64::from(RATE);
    let mut tube = Tube::default();
    tube.shape(&[a, b, c, d, e, f, g, h], Tube::sections(length, rate));
    let mut re: Vec<f64> = (0..N)
        .map(|i| tube.advance(f64::from(u8::from(i == 0))))
        .collect();
    let mut im = vec![0.0; N];
    fft(&mut re, &mut im);
    let top = (5000.0 / rate * N as f64) as usize;
    give((0..top).map(|k| 20.0 * re[k].hypot(im[k]).max(1e-9).log10()))
}

/// The strength of the harmonics of a sound, in dB, from a window of it that begins at `from`
/// seconds. Reads the last thing computed, and replaces it.
#[unsafe(no_mangle)]
pub extern "C" fn spectrum(from: f64) -> u32 {
    const N: usize = 16_384;
    let start = (from * f64::from(RATE)) as usize;
    let mut re: Vec<f64> = OUT.with_borrow(|out| {
        (0..N)
            .map(|i| {
                let hann = 0.5 - 0.5 * (std::f64::consts::TAU * i as f64 / N as f64).cos();
                f64::from(out.get(start + i).copied().unwrap_or(0.0)) * hann
            })
            .collect()
    });
    let mut im = vec![0.0; N];
    fft(&mut re, &mut im);
    let top = (8000.0 / f64::from(RATE) * N as f64) as usize;
    give((0..top).map(|k| 20.0 * re[k].hypot(im[k]).max(1e-9).log10()))
}

/// The strength of each frequency up to 5 kHz over the last thing computed, in dB: `columns`
/// windows spread over it, one after another. Replaces it.
#[unsafe(no_mangle)]
pub extern "C" fn spectrogram(columns: u32) -> u32 {
    const N: usize = 2048;
    let columns = columns.clamp(1, 640) as usize;
    let sound: Vec<f32> = OUT.with_borrow(|out| out.clone());
    let top = (5000.0 / f64::from(RATE) * N as f64) as usize;
    let mut all = Vec::with_capacity(columns * top);
    for column in 0..columns {
        let start = column * sound.len() / columns;
        let mut re: Vec<f64> = (0..N)
            .map(|i| {
                let hann = 0.5 - 0.5 * (std::f64::consts::TAU * i as f64 / N as f64).cos();
                f64::from(sound.get(start + i).copied().unwrap_or(0.0)) * hann
            })
            .collect();
        let mut im = vec![0.0; N];
        fft(&mut re, &mut im);
        all.extend((0..top).map(|k| 20.0 * re[k].hypot(im[k]).max(1e-9).log10()));
    }
    give(all)
}

/// One cycle of what the folds make: 400 numbers of the change in flow, then 400 of the flow.
#[unsafe(no_mangle)]
pub extern "C" fn cycle(effort: f64) -> u32 {
    let closing = 0.3 - 0.22 * effort.clamp(0.0, 1.0);
    let step = 1.0 / 400.0;
    let slope: Vec<f64> = (0..400)
        .map(|i| glottis(f64::from(i) * step, step, closing))
        .collect();
    let flow: Vec<f64> = slope
        .iter()
        .scan(0.0, |sum, s| {
            *sum += s * step;
            Some(*sum)
        })
        .collect();
    give(slope.into_iter().chain(flow))
}

/// The shape of the "ah" for men, to set beside a singer's own.
#[unsafe(no_mangle)]
pub extern "C" fn plain_area(place: u32) -> f64 {
    SHAPES[2][(place as usize).min(PLACES - 1)]
}
