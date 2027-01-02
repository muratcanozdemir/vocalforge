//! What singers do on purpose, each as a short take in a few versions to compare. The book plays
//! these, `examples/techniques.rs` writes them and `tests/technique.rs` checks them.

use vocalforge::folds::Folds;
use vocalforge::glide::{Shape, resonances, way};
use vocalforge::instrument::{Instrument, frequency};
use vocalforge::output::limit;
use vocalforge::room::{CHURCH, PRACTICE, Room};
use vocalforge::tract::{
    BREATH, CLOSING, EFFORT, LENGTH, Mouth, PLACES, SHAPES, SOUND, Tract, Tube, VIBRATO, VOLUME,
};
use vocalforge::voice::Life;

use super::music::{CHORALE, RATE};
use super::singers::{LATE, SINGERS, VOWEL_SHAPES, singer};

/// A take, as the book offers it and `examples/techniques.rs` names its files.
// Not every program reads every field.
#[allow(dead_code)]
pub struct Take {
    pub name: &'static str,
    /// What each version is called on its button.
    pub versions: &'static [&'static str],
    /// Which singers may be asked for it, the first unless another is chosen.
    pub who: &'static [usize],
    /// Sung by the whole choir, and so by no singer of its own.
    pub choir: bool,
    /// What the book draws of it.
    pub picture: &'static str,
}

/// Every take, in the order they are numbered.
pub const TAKES: [Take; 21] = [
    Take {
        name: "tone",
        versions: &["clear", "breathy", "soft", "loud"],
        who: &[0, 1, 2, 3, 4],
        choir: false,
        picture: "spectrum",
    },
    Take {
        name: "onset",
        versions: &["balanced", "breathy", "hard"],
        who: &[0, 1, 2, 3, 4],
        choir: false,
        picture: "loudness",
    },
    Take {
        name: "join",
        versions: &["legato", "staccato", "slide"],
        who: &[0, 1, 2, 3, 4],
        choir: false,
        picture: "pitch",
    },
    Take {
        name: "modify",
        versions: &["mouth held still", "mouth opening"],
        who: &[1],
        choir: false,
        picture: "loudness",
    },
    Take {
        name: "ring",
        versions: &["without the ring", "with the ring"],
        who: &[2, 1, 3, 4, 0],
        choir: false,
        picture: "outline",
    },
    Take {
        name: "register",
        versions: &["chest", "head", "flip half way", "mixed"],
        who: &[1, 2],
        choir: false,
        picture: "spectra",
    },
    Take {
        name: "blend",
        versions: &[
            "straight, matched",
            "some vibrato, matched",
            "wide vibrato, matched",
            "straight, mouths apart",
            "some vibrato, mouths apart",
            "wide vibrato, mouths apart",
        ],
        who: &[0],
        choir: true,
        picture: "spectra",
    },
    Take {
        name: "tuning",
        versions: &["as a piano", "pure"],
        who: &[0],
        choir: true,
        picture: "beats",
    },
    Take {
        name: "section",
        versions: &["one to a part", "three to a part"],
        who: &[0],
        choir: true,
        picture: "spectra",
    },
    Take {
        name: "breathing",
        versions: &["all breathe together", "breathe in turn"],
        who: &[0],
        choir: true,
        picture: "loudness",
    },
    Take {
        name: "overtone",
        versions: &["plain drone", "whistled tune"],
        who: &[4],
        choir: false,
        picture: "spectra",
    },
    Take {
        name: "stops",
        versions: &["pa", "ta", "ka"],
        who: &[0, 1, 2, 3, 4],
        choir: false,
        picture: "spectra",
    },
    Take {
        name: "hisses",
        versions: &["fa", "sa", "sha"],
        who: &[0, 1, 2, 3, 4],
        choir: false,
        picture: "spectra",
    },
    Take {
        name: "ending",
        versions: &["all on the beat", "each in their own time"],
        who: &[0],
        choir: true,
        picture: "loudness",
    },
    Take {
        name: "hum",
        versions: &["mm, then a", "nn, then a", "ng, then a"],
        who: &[2, 1, 3, 4],
        choir: false,
        picture: "spectra",
    },
    Take {
        name: "nasal",
        versions: &["plain", "through the nose", "twang"],
        who: &[2, 1, 3],
        choir: false,
        picture: "outline",
    },
    Take {
        name: "room",
        versions: &["no room", "a practice room", "a church"],
        who: &[0],
        choir: true,
        picture: "loudness",
    },
    Take {
        name: "lock",
        versions: &["not listening", "listening", "too eager"],
        who: &[0],
        choir: true,
        picture: "beats",
    },
    Take {
        name: "drift",
        versions: &["held by a piano", "on their own"],
        who: &[0],
        choir: true,
        picture: "height",
    },
    Take {
        name: "straw",
        versions: &["open a", "through a straw", "lip trill"],
        who: &[0],
        choir: true,
        picture: "spectra",
    },
    Take {
        name: "whistle",
        versions: &["mouth left on a", "mouth following", "whistle tone"],
        who: &[0],
        choir: false,
        picture: "loudness",
    },
];

fn samples(seconds: f64) -> usize {
    (seconds * f64::from(RATE)).round() as usize
}

/// The samples between two looks at a mouth: a hundredth of a second.
pub const EVERY: usize = 480;
/// The numbers that tell of one look: the areas, the length, where it is pinched (-1 nowhere)
/// and to what, where it hisses (-1 nowhere), the way into the nose, the pursing of the lips and
/// the cm of straw.
pub const LOOK: usize = PLACES + 7;

/// The mouths seen while a take was sung, one list of looks for each singer.
#[derive(Default)]
struct Seen {
    mouths: [Vec<f32>; 5],
    /// Whose mouth the next samples are, if it is to be watched.
    who: Option<usize>,
}

thread_local! {
    static SEEN: std::cell::RefCell<Seen> = std::cell::RefCell::default();
}

fn watch(who: Option<usize>) {
    SEEN.with_borrow_mut(|seen| seen.who = who);
}

/// Notes the mouth that made the `sample`th sample, if it is one to look at.
fn look(sample: usize, straw: f64, mouth: impl FnOnce() -> Mouth) {
    if !sample.is_multiple_of(EVERY) {
        return;
    }
    SEEN.with_borrow_mut(|seen| {
        let Some(who) = seen.who else { return };
        let m = mouth();
        let (at, most) = m.pinch.unwrap_or((-1.0, 0.0));
        let rest = [
            m.length,
            at,
            most,
            m.hiss.unwrap_or(-1.0),
            m.nose,
            m.pursed,
            straw,
        ];
        let looks = &mut seen.mouths[who];
        // A singer who comes in late stood like this until then.
        while looks.len() <= sample / EVERY * LOOK {
            looks.extend(m.areas.iter().chain(&rest).map(|&v| v as f32));
        }
    });
}

/// The mouths of the last take sung: none for a singer who was not in it.
// Only the page draws them.
#[allow(dead_code)]
pub fn mouths() -> Vec<Vec<f32>> {
    SEEN.with_borrow(|seen| {
        seen.mouths
            .iter()
            .filter(|looks| !looks.is_empty())
            .cloned()
            .collect()
    })
}

/// One sample of the singer, and a look at their mouth.
fn step(tract: &mut Tract, out: &mut Vec<f64>) {
    out.push(limit(tract.advance()));
    look(out.len() - 1, 0.0, || tract.mouth());
}

/// `seconds` of the singer, `change` called before each sample with the time.
fn run(
    tract: &mut Tract,
    out: &mut Vec<f64>,
    seconds: f64,
    mut change: impl FnMut(&mut Tract, f64),
) {
    for i in 0..samples(seconds) {
        change(tract, i as f64 / f64::from(RATE));
        step(tract, out);
    }
}

/// A held note of three seconds: clear, breathy, soft or loud.
fn tone(who: usize, version: usize) -> Vec<f64> {
    let note = SINGERS[who].1;
    let mut tract = singer(who, RATE);
    // ANCHOR: tone
    // Effort (how fast the folds shut), the corner above which their closing rounds the buzz
    // off, breath, times more air, how much buzz there is, and how strong the note.
    let (effort, corner, breath, air, voiced, force) = [
        (0.5, 2000.0, 0.15, 1.0, 1.0, 0.8),  // clear
        (0.1, 2000.0, 1.0, 3.0, 0.5, 0.8),   // breathy
        (0.15, 1500.0, 0.15, 1.0, 1.0, 0.3), // soft
        (0.9, 5000.0, 0.15, 1.0, 1.0, 1.0),  // loud
    ][version];
    tract.set(CLOSING, corner);
    tract.set(EFFORT, effort);
    tract.set(BREATH, breath);
    tract.airy(air);
    tract.voiced(voiced);
    tract.note_on(note, force);
    // ANCHOR_END: tone
    let mut out = Vec::new();
    run(&mut tract, &mut out, 2.8, |_, _| {});
    tract.note_off(note);
    run(&mut tract, &mut out, 0.3, |_, _| {});
    // Clear and breathy are made as strong as each other, so that the colour is what differs.
    // Soft and loud are left as they are sung.
    if version < 2 { at_power(out, 0.1) } else { out }
}

/// The same note begun three times: balanced, breathy or hard.
fn onset(who: usize, version: usize) -> Vec<f64> {
    let note = SINGERS[who].1;
    let mut tract = singer(who, RATE);
    tract.set(VIBRATO, 0.0);
    let mut out = Vec::new();
    for _ in 0..3 {
        // ANCHOR: onset
        match version {
            // Balanced: folds and air start together.
            0 => tract.onset(Some(0.06)),
            // Breathy: air first, the buzz after it.
            1 => {
                tract.onset(Some(0.08));
                tract.liven(Life::Scoop, 0.0);
                tract.airy(2.0);
            }
            // Hard, or "glottal": the folds are shut, and burst apart at full strength.
            _ => {
                tract.onset(Some(0.004));
                tract.liven(Life::Scoop, 0.0);
            }
        }
        tract.note_on(note, 0.8);
        run(&mut tract, &mut out, 0.9, |tract, t| match version {
            1 => {
                let buzz = ((t - 0.2) / 0.25).clamp(0.0, 1.0);
                tract.voiced(buzz);
                tract.set(BREATH, 1.0 - 0.85 * buzz);
            }
            2 => tract.set(EFFORT, 0.5 + 0.5 * (-t / 0.08).exp()),
            _ => {}
        });
        // ANCHOR_END: onset
        tract.note_off(note);
        run(&mut tract, &mut out, 0.5, |_, _| {});
    }
    out
}

/// A short phrase, its notes joined smoothly, cut short or slid between.
fn join(who: usize, version: usize) -> Vec<f64> {
    const PHRASE: [i8; 7] = [0, 2, 4, 5, 7, 4, 0];
    const BEAT: f64 = 0.5;
    let root = SINGERS[who].1 - 7;
    let mut tract = singer(who, RATE);
    let mut out = Vec::new();
    // ANCHOR: join
    if version == 1 {
        // Staccato: each note its own, and short.
        for step in PHRASE {
            let note = root.strict_add_signed(step);
            tract.onset(Some(0.02));
            tract.note_on(note, 0.8);
            run(&mut tract, &mut out, 0.2, |_, _| {});
            tract.note_off(note);
            run(&mut tract, &mut out, BEAT - 0.2, |_, _| {});
        }
    } else {
        // One note held all through, its pitch moved: quickly for legato, slowly for a slide.
        let seconds = if version == 0 { 0.015 } else { 0.11 };
        let share = 1.0 - (-1.0 / (seconds * f64::from(RATE))).exp();
        let mut cents = 0.0;
        tract.note_on(root, 0.8);
        for step in PHRASE {
            let wanted = 100.0 * f64::from(step);
            run(&mut tract, &mut out, BEAT, |tract, _| {
                cents += (wanted - cents) * share;
                tract.bend(cents);
            });
        }
        tract.note_off(root);
    }
    // ANCHOR_END: join
    run(&mut tract, &mut out, 0.4, |_, _| {});
    out
}

/// The notes of the climb in [`modify`].
pub const CLIMB: [u8; 5] = [60, 64, 67, 72, 76];

// ANCHOR: modify
/// The mouth for each note of the climb: the vowel "i" as long as its lowest resonance is above
/// the note, and from there only as far towards "a" as it takes to stay above it.
pub fn modified(who: usize) -> [Shape; 5] {
    let (_, _, length, a) = SINGERS[who];
    let road = way(&VOWEL_SHAPES[who][1], &a, length);
    CLIMB.map(|note| {
        *road
            .iter()
            .find(|shape| resonances(shape, length)[0] >= frequency(note))
            .unwrap_or(&road[road.len() - 1])
    })
}
// ANCHOR_END: modify

/// Up a chord on "i", the mouth held still or opened as the pitch rises.
fn modify(who: usize, version: usize) -> Vec<f64> {
    let shapes = if version == 0 {
        [VOWEL_SHAPES[who][1]; 5]
    } else {
        modified(who)
    };
    let mut tract = singer(who, RATE);
    set_shape(&mut tract, &shapes[0]);
    let mut out = Vec::new();
    for (note, shape) in CLIMB.into_iter().zip(shapes) {
        set_shape(&mut tract, &shape);
        tract.note_on(note, 0.8);
        run(&mut tract, &mut out, 1.0, |_, _| {});
        tract.note_off(note);
        run(&mut tract, &mut out, 0.1, |_, _| {});
    }
    run(&mut tract, &mut out, 0.3, |_, _| {});
    out
}

fn set_shape(tract: &mut Tract, shape: &Shape) {
    for (place, &area) in shape.iter().enumerate().take(PLACES) {
        tract.set(place, area);
    }
}

// ANCHOR: ring
/// Each singer's own shape for the ring, found by search on the sound: the two lowest resonances
/// stay about where they are, so the vowel is the same, and as much as can be is sent out between
/// 2.4 and 3.6 kHz. With it, the cm the tube is longer by, as when the larynx is lowered, and the
/// way into the nose in cm².
// The bass's 6.28 is an area that happens to be near 2 pi.
#[allow(clippy::approx_constant)]
pub fn ringing(who: usize) -> (Shape, f64, f64) {
    [
        ([3.38, 0.85, 3.0, 0.94, 8.0, 8.0, 8.0, 3.35], 0.0, 0.0),
        ([2.0, 0.51, 1.23, 0.26, 4.12, 3.67, 6.89, 1.28], 0.0, 0.07),
        ([1.51, 1.46, 2.01, 0.58, 3.78, 8.0, 8.0, 1.23], 0.6, 0.07),
        ([1.98, 1.94, 8.0, 0.74, 6.89, 8.0, 8.0, 1.9], 0.0, 0.6),
        ([0.86, 0.44, 0.93, 0.22, 6.28, 5.65, 4.8, 1.35], 0.0, 0.07),
    ][who]
}
// ANCHOR_END: ring

/// A held "a" without the ring and with it.
fn ring(who: usize, version: usize) -> Vec<f64> {
    let (_, note, ..) = SINGERS[who];
    let mut tract = singer(who, RATE);
    if version == 1 {
        let (shape, longer, nose) = ringing(who);
        set_shape(&mut tract, &shape);
        tract.set(LENGTH, SINGERS[who].2 + longer);
        tract.open_nose(nose);
    }
    tract.note_on(note, 0.8);
    let mut out = Vec::new();
    run(&mut tract, &mut out, 2.8, |_, _| {});
    tract.note_off(note);
    run(&mut tract, &mut out, 0.3, |_, _| {});
    // Both as strong, so that what is heard to differ is the colour.
    at_power(out, 0.1)
}

/// The notes of the scale in [`register`].
pub const SCALE: [i8; 8] = [0, 2, 4, 5, 7, 9, 11, 12];

/// Up an octave: all in chest voice, all in head voice, flipping from one to the other half way,
/// or going over little by little.
fn register(who: usize, version: usize) -> Vec<f64> {
    let root = SINGERS[who].1 - 5;
    let mut tract = singer(who, RATE);
    let mut out = Vec::new();
    for (i, step) in SCALE.into_iter().enumerate() {
        // ANCHOR: register
        tract.head(match version {
            0 => 0.0,
            1 => 1.0,
            2 => f64::from(u8::from(i >= 4)),
            _ => ((i as f64 - 1.0) / 5.0).clamp(0.0, 1.0),
        });
        // ANCHOR_END: register
        let note = root.strict_add_signed(step);
        tract.note_on(note, 0.8);
        run(&mut tract, &mut out, 0.55, |_, _| {});
        tract.note_off(note);
    }
    run(&mut tract, &mut out, 0.4, |_, _| {});
    out
}

/// The chords that the choir's takes are sung on, in the order of `SINGERS`, each with the pitch
/// class of its root (C is 0).
pub const CHORDS: [([u8; 5], u8); 4] = [
    (CHORALE[0].0, 0),
    (CHORALE[4].0, 5),
    (CHORALE[1].0, 7),
    (CHORALE[0].0, 0),
];

// ANCHOR: just
/// How far, in cents, the pure interval above a chord's root lies from the piano's, for each of
/// the twelve intervals. A pure fifth is 2 cents wider, a pure major third 14 cents narrower.
const PURE: [f64; 12] = [
    0.0, 11.7, 3.9, 15.6, -13.7, -2.0, -9.8, 2.0, 13.7, -15.6, 17.6, -11.7,
];

/// How far one singer's note in a chord is moved to be in pure tune with the root.
pub fn pure(note: u8, root: u8) -> f64 {
    PURE[usize::from((note + 12 - root) % 12)]
}
// ANCHOR_END: just

/// One singer of a choir's take.
struct Member {
    part: usize,
    /// Which of those singing this part, from 0.
    seat: usize,
    tract: Tract,
}

fn member(part: usize, seat: usize) -> Member {
    let mut tract = singer(part, RATE);
    // ANCHOR: section
    // A second or third singer of a part is another person: their own wavering, a throat a little
    // longer or shorter, a pitch a few cents off and their own lateness.
    tract.join((part + SINGERS.len() * seat) as u32);
    tract.set(LENGTH, SINGERS[part].2 + [0.0, 0.3, -0.3][seat]);
    tract.bend([0.0, -8.0, 7.0][seat]);
    // ANCHOR_END: section
    // Of a section, the first is the one watched.
    watch((seat == 0).then_some(part));
    Member { part, seat, tract }
}

/// The lines brought to the same power each, added, and the whole brought to a set power.
fn choir(lines: Vec<Vec<f64>>) -> Vec<f64> {
    let lines: Vec<Vec<f64>> = lines.into_iter().map(|l| at_power(l, 1.0)).collect();
    let length = lines.iter().map(Vec::len).max().unwrap_or(0);
    let sum = (0..length)
        .map(|i| lines.iter().filter_map(|l| l.get(i)).sum())
        .collect();
    at_power(sum, 0.12)
}

/// `samples` at a root mean square of `power`, or lower if that would clip.
fn at_power(samples: Vec<f64>, power: f64) -> Vec<f64> {
    let rms = (samples.iter().map(|s| s * s).sum::<f64>() / samples.len() as f64).sqrt();
    let peak = samples.iter().fold(0.0_f64, |m, s| m.max(s.abs()));
    let gain = if power < 1.0 {
        (power / rms).min(0.95 / peak)
    } else {
        power / rms
    };
    samples.into_iter().map(|s| s * gain).collect()
}

/// The chords, each held for `seconds`, by `member`. `prepare` is told the chord's number.
fn chords(
    member: &mut Member,
    seconds: f64,
    mut prepare: impl FnMut(&mut Tract, usize),
) -> Vec<f64> {
    let Member { part, seat, tract } = member;
    let mut out = vec![0.0; samples(LATE[*part] + 0.017 * *seat as f64)];
    for (i, (notes, _)) in CHORDS.iter().enumerate() {
        prepare(tract, i);
        tract.note_on(notes[*part], 0.8);
        run(tract, &mut out, seconds - 0.05, |_, _| {});
        tract.note_off(notes[*part]);
        run(tract, &mut out, 0.05, |_, _| {});
    }
    run(tract, &mut out, 0.4, |_, _| {});
    out
}

/// What each singer's own habit makes of "a" when nothing is agreed: a lean towards "e", "o",
/// nothing, "u" and "e".
const HABIT: [Option<usize>; 5] = [Some(0), Some(2), None, Some(3), Some(0)];

// ANCHOR: blend
/// The vibrato, in cents, and how far each mouth leans its own way, for each version of the take.
pub const BLEND: [(f64, f64); 6] = [
    (0.0, 0.0),
    (25.0, 0.0),
    (60.0, 0.0),
    (0.0, 0.8),
    (25.0, 0.8),
    (60.0, 0.8),
];

/// A singer's "a", leaned `share` of the way towards their habit.
pub fn leaned(part: usize, share: f64) -> Shape {
    let a = SINGERS[part].3;
    let own = HABIT[part].map_or(a, |v| VOWEL_SHAPES[part][v]);
    vocalforge::glide::between(&a, &own, share)
}
// ANCHOR_END: blend

fn blend(version: usize) -> Vec<f64> {
    let (vibrato, lean) = BLEND[version];
    choir(
        (0..SINGERS.len())
            .map(|part| {
                let mut m = member(part, 0);
                set_shape(&mut m.tract, &leaned(part, lean));
                m.tract.set(VIBRATO, vibrato);
                chords(&mut m, 2.0, |_, _| {})
            })
            .collect(),
    )
}

/// The chords as a piano tunes them, or pure. Sung straight and steady, so that the tuning is
/// what is heard.
fn tuning(version: usize) -> Vec<f64> {
    choir(
        (0..SINGERS.len())
            .map(|part| {
                let mut m = member(part, 0);
                m.tract.set(VIBRATO, 0.0);
                m.tract.loosen(0.0);
                for life in [Life::Cycles, Life::Wander] {
                    m.tract.liven(life, 0.0);
                }
                chords(&mut m, 2.5, |tract, i| {
                    let (notes, root) = CHORDS[i];
                    let off = if version == 1 {
                        pure(notes[part], root)
                    } else {
                        0.0
                    };
                    tract.bend(off);
                })
            })
            .collect(),
    )
}

/// The chords with one singer to a part, or three.
fn section(version: usize) -> Vec<f64> {
    let each = [1, 3][version];
    choir(
        (0..SINGERS.len())
            .map(|part| {
                let mut sum: Vec<f64> = Vec::new();
                for seat in 0..each {
                    let line = chords(&mut member(part, seat), 2.0, |_, _| {});
                    sum.resize(sum.len().max(line.len()), 0.0);
                    for (into, s) in sum.iter_mut().zip(line) {
                        *into += s;
                    }
                }
                sum
            })
            .collect(),
    )
}

/// The seconds that the long chord of [`breathing`] lasts, and that a breath takes.
pub const LONG: f64 = 10.0;
const BREATH_TIME: f64 = 0.5;

/// A chord too long for one breath, three to a part: all breathe together, or each in turn.
fn breathing(version: usize) -> Vec<f64> {
    choir(
        (0..SINGERS.len() * 3)
            .map(|n| {
                let (part, seat) = (n / 3, n % 3);
                let mut m = member(part, seat);
                let note = CHORDS[0].0[part];
                // ANCHOR: breathing
                // When this singer stops for breath.
                let stop = if version == 0 {
                    LONG / 2.0
                } else {
                    [3.0, 5.0, 7.0][seat] + 0.3 * part as f64
                };
                // ANCHOR_END: breathing
                let mut out = Vec::new();
                m.tract.note_on(note, 0.8);
                run(&mut m.tract, &mut out, stop, |_, _| {});
                m.tract.note_off(note);
                run(&mut m.tract, &mut out, BREATH_TIME, |_, _| {});
                m.tract.note_on(note, 0.8);
                run(&mut m.tract, &mut out, LONG - stop - BREATH_TIME, |_, _| {});
                m.tract.note_off(note);
                run(&mut m.tract, &mut out, 0.4, |_, _| {});
                out
            })
            .collect(),
    )
}

// ANCHOR: overtones
/// Which harmonics of the drone can be picked out, and for each a shape, found by search on the
/// sound itself, that brings two resonances together on it. The five shapes are alike except at
/// a few places, so that the mouth moves little from one to the next.
pub const OVERTONES: [(u8, Shape); 5] = [
    (6, [0.2, 2.41, 0.22, 0.67, 7.31, 4.52, 0.2, 0.2]),
    (8, [0.2, 3.7, 0.29, 3.89, 4.34, 3.46, 0.2, 0.2]),
    (9, [0.29, 1.69, 0.33, 4.24, 1.64, 6.63, 0.2, 0.2]),
    (10, [0.24, 1.52, 0.51, 3.5, 2.0, 3.56, 0.2, 0.2]),
    (12, [0.2, 0.74, 2.29, 3.5, 3.15, 4.58, 0.2, 0.2]),
];

/// The tune, as places in [`OVERTONES`].
pub const WHISTLED: [usize; 12] = [0, 1, 2, 3, 4, 1, 2, 3, 2, 1, 2, 0];

/// The seconds before the first note of the tune, and for each note.
pub const DRONE: f64 = 1.0;
pub const NOTE: f64 = 0.6;
// ANCHOR_END: overtones

/// A held low note: an ordinary "a", or the mouth shaped to whistle a tune out of it.
fn overtone(who: usize, version: usize) -> Vec<f64> {
    let note = SINGERS[who].1;
    let mut tract = singer(who, RATE);
    // ANCHOR: drone
    // Overtone singers press the folds together, which makes the high harmonics strong, and hold
    // everything else as still as they can.
    tract.set(EFFORT, 0.8);
    tract.set(CLOSING, 3000.0);
    tract.set(VIBRATO, 0.0);
    tract.loosen(0.1);
    tract.liven(Life::Wander, 0.3);
    // Pressed folds let little breath through.
    tract.set(BREATH, 0.03);
    if version == 1 {
        tract.purse(1.0);
        set_shape(&mut tract, &OVERTONES[WHISTLED[0]].1);
    }
    tract.note_on(note, 0.8);
    let mut out = Vec::new();
    run(&mut tract, &mut out, DRONE, |_, _| {});
    for at in WHISTLED {
        if version == 1 {
            set_shape(&mut tract, &OVERTONES[at].1);
        }
        run(&mut tract, &mut out, NOTE, |_, _| {});
    }
    // ANCHOR_END: drone
    tract.note_off(note);
    run(&mut tract, &mut out, 0.4, |_, _| {});
    at_power(out, 0.1)
}

// ANCHOR: places
/// Where each consonant is made, as a share of the way from the folds to the lips.
pub const LIPS_AT: f64 = 1.0;
pub const TEETH_AT: f64 = 0.96;
pub const RIDGE_AT: f64 = 0.87;
pub const PALATE_AT: f64 = 0.80;
pub const VELUM_AT: f64 = 0.55;

/// A consonant: where it is made, how narrow the place is, how strong its noise, and the colour
/// of that noise as [`Tract::hiss`] takes it.
#[derive(Clone, Copy)]
pub struct Consonant {
    pub at: f64,
    pub area: f64,
    pub strength: f64,
    pub colour: (f64, f64),
}

const fn consonant(at: f64, area: f64, strength: f64, colour: (f64, f64)) -> Consonant {
    Consonant {
        at,
        area,
        strength,
        colour,
    }
}

/// The plosives "p", "t" and "k", which shut the mouth for a moment.
pub const STOPS: [Consonant; 3] = [
    consonant(LIPS_AT, 0.001, 4.0, (900.0, 0.7)),
    consonant(RIDGE_AT, 0.001, 8.0, (4500.0, 1.0)),
    consonant(VELUM_AT, 0.001, 6.0, (2000.0, 3.0)),
];
/// The fricatives "f", "s" and "sh", which only narrow it.
pub const HISSES: [Consonant; 3] = [
    consonant(TEETH_AT, 0.25, 3.5, (7000.0, 0.3)),
    consonant(RIDGE_AT, 0.15, 9.0, (6500.0, 2.0)),
    consonant(PALATE_AT, 0.25, 5.0, (2800.0, 2.0)),
];
// ANCHOR_END: places

/// The seconds a mouth is held shut, its burst lasts, and the breath after it before the folds
/// begin.
pub const SHUT: f64 = 0.09;
const BURST: f64 = 0.012;
const PUFF: f64 = 0.04;
/// The seconds a fricative lasts, and the mouth takes to open after a consonant.
pub const HISS: f64 = 0.16;
const OPENS: f64 = 0.04;

/// The area a squeezed place has `t` seconds after it lets go: none once it is as wide as the
/// widest the tube gets.
fn letting_go(from: f64, t: f64) -> Option<f64> {
    (t < OPENS).then(|| from + 8.0 * (t / OPENS).powi(2))
}

// ANCHOR: stop
/// One "pa", "ta" or "ka": shut, burst, a breath, and the vowel as the mouth opens.
fn plosive(tract: &mut Tract, out: &mut Vec<f64>, note: u8, stop: Consonant) {
    let Consonant {
        at,
        area,
        strength,
        colour,
    } = stop;
    tract.pinch(Some((at, area)));
    run(tract, out, SHUT, |_, _| {});
    tract.voiced(0.0);
    tract.onset(Some(0.008));
    tract.note_on(note, 0.8);
    run(tract, out, PUFF, |tract, t| {
        tract.pinch(letting_go(0.05, t).map(|area| (at, area)));
        tract.hiss(at, if t < BURST { strength } else { 0.0 }, colour);
    });
    run(tract, out, 0.45, |tract, t| {
        tract.pinch(letting_go(0.05, t + PUFF).map(|area| (at, area)));
        tract.voiced((t / 0.02).min(1.0));
    });
    tract.note_off(note);
}
// ANCHOR_END: stop

// ANCHOR: fricative
/// One "fa", "sa" or "sha": the noise of the narrow place, then the vowel.
fn fricative(tract: &mut Tract, out: &mut Vec<f64>, note: u8, hiss: Consonant) {
    let Consonant {
        at,
        area,
        strength,
        colour,
    } = hiss;
    tract.pinch(Some((at, area)));
    run(tract, out, HISS, |tract, t| {
        let swell = (t / 0.05).min(1.0).min((HISS - t) / 0.03);
        tract.hiss(at, strength * swell, colour);
    });
    tract.hiss(at, 0.0, colour);
    tract.onset(Some(0.02));
    tract.note_on(note, 0.8);
    run(tract, out, 0.45, |tract, t| {
        tract.pinch(letting_go(area, t).map(|area| (at, area)));
    });
    tract.note_off(note);
}
// ANCHOR_END: fricative

/// A consonant and "a", three times over.
fn syllables(who: usize, version: usize, stops: bool) -> Vec<f64> {
    let note = SINGERS[who].1;
    let mut tract = singer(who, RATE);
    tract.set(VIBRATO, 0.0);
    // Turned down, so that the loudest vowels stay clear of the limiter.
    tract.set(VOLUME, 0.3);
    let mut out = Vec::new();
    for _ in 0..3 {
        if stops {
            plosive(&mut tract, &mut out, note, STOPS[version]);
        } else {
            fricative(&mut tract, &mut out, note, HISSES[version]);
        }
        run(&mut tract, &mut out, 0.2, |_, _| {});
    }
    out
}

// ANCHOR: ragged
/// How long before or after the beat each singer makes the last "t" when nobody watches the
/// conductor.
pub const RAGGED: [f64; 5] = [-0.11, 0.05, -0.02, 0.12, 0.01];
// ANCHOR_END: ragged

/// The seconds into the take at which the choir means to close on "t".
pub const BEAT_T: f64 = 2.0;

/// The first chord, closed with a "t": all on the beat, or each in their own time.
fn ending(version: usize) -> Vec<f64> {
    choir(
        (0..SINGERS.len())
            .map(|part| {
                let mut m = member(part, 0);
                let note = CHORDS[0].0[part];
                let late = if version == 0 { 0.0 } else { RAGGED[part] };
                let Consonant {
                    at,
                    area,
                    strength,
                    colour,
                } = STOPS[1];
                let mut out = Vec::new();
                m.tract.note_on(note, 0.8);
                run(&mut m.tract, &mut out, BEAT_T + late - SHUT, |_, _| {});
                // The tongue shuts off the note, the folds stop, and the tongue lets go.
                m.tract.pinch(Some((at, area)));
                m.tract.note_off(note);
                run(&mut m.tract, &mut out, SHUT, |_, _| {});
                run(&mut m.tract, &mut out, 0.4 - late, |tract, t| {
                    tract.pinch(letting_go(0.05, t).map(|area| (at, area)));
                    tract.hiss(at, if t < BURST { strength } else { 0.0 }, colour);
                });
                out
            })
            .collect(),
    )
}

/// How wide the way into the nose is in a hum, in cm², and in a nasal vowel.
const DOWN: f64 = 2.0;
const NASAL: f64 = 2.5;
/// The seconds a hum lasts before the mouth opens.
pub const MURMUR: f64 = 1.2;

// ANCHOR: hum
/// "m", "n" or "ng", and then "a": the mouth is shut at the lips, the ridge or the soft palate
/// while the sound goes by the nose, and then opens as the nose is shut off.
fn hum(who: usize, version: usize) -> Vec<f64> {
    let note = SINGERS[who].1;
    let at = [LIPS_AT, RIDGE_AT, VELUM_AT][version];
    let mut tract = singer(who, RATE);
    // Turned down, so that the vowel stays clear of the limiter.
    tract.set(VOLUME, 0.15);
    tract.pinch(Some((at, 0.001)));
    tract.open_nose(DOWN);
    tract.note_on(note, 0.8);
    let mut out = Vec::new();
    run(&mut tract, &mut out, MURMUR, |_, _| {});
    run(&mut tract, &mut out, 1.3, |tract, t| {
        tract.pinch(letting_go(0.05, t).map(|area| (at, area)));
        tract.open_nose(DOWN * (1.0 - t / 0.08).max(0.0));
    });
    tract.note_off(note);
    run(&mut tract, &mut out, 0.3, |_, _| {});
    out
}
// ANCHOR_END: hum

// ANCHOR: twang
/// The narrow tube just above the folds, and the raised larynx, that give a voice its twang.
pub fn twanged(who: usize) -> (Shape, f64) {
    let (_, _, length, mut shape) = SINGERS[who];
    shape[0] = shape[0].min(0.8);
    shape[1] = shape[1].min(0.4);
    (shape, length - 1.5)
}
// ANCHOR_END: twang

/// A held "a": plain, through the nose as well, or with twang.
fn nasal(who: usize, version: usize) -> Vec<f64> {
    let note = SINGERS[who].1;
    let mut tract = singer(who, RATE);
    match version {
        1 => tract.open_nose(NASAL),
        2 => {
            let (shape, length) = twanged(who);
            set_shape(&mut tract, &shape);
            tract.set(LENGTH, length);
        }
        _ => {}
    }
    tract.note_on(note, 0.8);
    let mut out = Vec::new();
    run(&mut tract, &mut out, 2.8, |_, _| {});
    tract.note_off(note);
    run(&mut tract, &mut out, 0.3, |_, _| {});
    // All as strong, so that the colour is what differs.
    at_power(out, 0.1)
}

/// The seconds that each chord of [`room`] lasts, and that the room is listened to after.
pub const CHORD: f64 = 1.4;
pub const AFTER: f64 = 2.6;

// ANCHOR: room
/// The choir's chords with no room, in a practice room or in a church: the same singing, then the
/// walls' answer to it.
fn room(version: usize) -> Vec<f64> {
    let mut sung = choir(
        (0..SINGERS.len())
            .map(|part| chords(&mut member(part, 0), CHORD, |_, _| {}))
            .collect(),
    );
    sung.resize(sung.len() + samples(AFTER), 0.0);
    if version > 0 {
        let mut walls = Room::new([PRACTICE, CHURCH][version - 1], f64::from(RATE));
        sung = sung.into_iter().map(|s| walls.advance(s)).collect();
    }
    at_power(sung, 0.1)
}
// ANCHOR_END: room

// ANCHOR: ears
/// The seconds between a pitch being sung and a singer acting on having heard it.
pub const LAG: f64 = 0.15;
/// How hard a singer corrects, as the share of the error put right in a second: enough to settle,
/// or so much that the correction, always a little late, overshoots and wavers before it does.
pub const CALM: f64 = 6.0;
pub const EAGER: f64 = 9.0;

/// One singer's pitch, in cents from the piano's, and where it has been for the last [`LAG`].
struct Ear {
    cents: f64,
    past: Vec<f64>,
}

impl Ear {
    fn new(cents: f64) -> Self {
        Ear {
            cents,
            past: vec![cents; samples(LAG)],
        }
    }
}

/// The choir for one sample: each singer but the `leader` compares what they hear themselves
/// sing, [`LAG`] ago, with what would be in tune with what they heard the leader sing then.
/// `gap` is how far above the leader each should be, beyond the piano's interval.
fn listen(ears: &mut [Ear], leader: usize, gap: &[f64], eagerness: f64, now: usize) {
    let slot = now % samples(LAG);
    let heard: Vec<f64> = ears.iter().map(|e| e.past[slot]).collect();
    for (i, ear) in ears.iter_mut().enumerate() {
        if i != leader {
            let error = heard[leader] + gap[i] - heard[i];
            ear.cents = (ear.cents + eagerness * error / f64::from(RATE)).clamp(-80.0, 80.0);
        }
        ear.past[slot] = ear.cents;
    }
}
// ANCHOR_END: ears

/// How far off each singer begins the chord of [`lock`], in cents.
const OFF: [f64; 5] = [28.0, -22.0, 18.0, -30.0, 0.0];
/// The seconds that chord is held.
pub const HELD: f64 = 5.0;

/// Five singers for a take in which they listen: straight and steady, so that the tuning is what
/// is heard.
fn listeners() -> Vec<Member> {
    (0..SINGERS.len())
        .map(|part| {
            let mut m = member(part, 0);
            m.tract.set(VIBRATO, 0.0);
            m.tract.loosen(0.0);
            for life in [Life::Cycles, Life::Wander] {
                m.tract.liven(life, 0.0);
            }
            m
        })
        .collect()
}

/// A chord begun out of tune: nobody listens, all listen to the bass, or all listen too eagerly.
fn lock(version: usize) -> Vec<f64> {
    let (notes, root) = CHORDS[0];
    let eagerness = [0.0, CALM, EAGER][version];
    let mut singing = listeners();
    let mut ears: Vec<Ear> = OFF.map(Ear::new).into();
    let gap: Vec<f64> = notes.iter().map(|&n| pure(n, root)).collect();
    let mut lines = vec![Vec::new(); singing.len()];
    for (part, m) in singing.iter_mut().enumerate() {
        m.tract.note_on(notes[part], 0.8);
    }
    for now in 0..samples(HELD + 0.4) {
        if now == samples(HELD) {
            for (part, m) in singing.iter_mut().enumerate() {
                m.tract.note_off(notes[part]);
            }
        }
        listen(&mut ears, 4, &gap, eagerness, now);
        for ((m, ear), line) in singing.iter_mut().zip(&ears).zip(&mut lines) {
            m.tract.bend(ear.cents);
            watch(Some(m.part));
            step(&mut m.tract, line);
        }
    }
    choir(lines)
}

// ANCHOR: progression
/// C, A minor, D minor, G and C again: each chord's notes in the order of `SINGERS`, the pitch
/// class of its root, and who holds a note over from the chord before for the others to tune to.
pub const PROGRESSION: [([u8; 5], u8, usize); 5] = [
    ([76, 67, 60, 52, 48], 0, 4),
    ([76, 69, 60, 52, 45], 9, 2),
    ([77, 69, 62, 53, 50], 2, 1),
    ([74, 67, 62, 55, 43], 7, 2),
    ([76, 67, 60, 52, 48], 0, 1),
];
// ANCHOR_END: progression

/// The seconds for each chord of [`drift`].
pub const STEP: f64 = 1.2;

/// The progression twice over: held in place by a piano, or with only each other to listen to.
fn drift(version: usize) -> Vec<f64> {
    let mut singing = listeners();
    let mut ears: Vec<Ear> = (0..SINGERS.len()).map(|_| Ear::new(0.0)).collect();
    let mut lines = vec![Vec::new(); singing.len()];
    let mut now = 0;
    // The second time round goes on from the chord that both times share.
    for &(notes, root, leader) in PROGRESSION.iter().chain(&PROGRESSION[1..]) {
        // Pure intervals, measured from the note that is held over.
        let gap: Vec<f64> = notes
            .iter()
            .map(|&n| pure(n, root) - pure(notes[leader], root))
            .collect();
        for (part, m) in singing.iter_mut().enumerate() {
            m.tract.note_on(notes[part], 0.8);
        }
        for i in 0..samples(STEP) {
            if i == samples(STEP - 0.05) {
                for (part, m) in singing.iter_mut().enumerate() {
                    m.tract.note_off(notes[part]);
                }
            }
            if version == 1 {
                listen(&mut ears, leader, &gap, CALM, now);
            }
            for ((m, ear), line) in singing.iter_mut().zip(&ears).zip(&mut lines) {
                m.tract.bend(ear.cents);
                watch(Some(m.part));
                step(&mut m.tract, line);
            }
            now += 1;
        }
    }
    for (m, line) in singing.iter_mut().zip(&mut lines) {
        watch(Some(m.part));
        run(&mut m.tract, line, 0.4, |_, _| {});
    }
    choir(lines)
}

// ANCHOR: exercise
/// The pressure from the lungs, in cm of water.
pub const LUNGS: f64 = 8.0;
/// For each version, the folds' natural frequency in Hz, chosen so that all three sound about the
/// same note: a singer tenses the folds to suit what is above them.
pub const TENSED: [f64; 3] = [162.0, 170.0, 162.0];
/// A drinking straw: its area in cm², and its length in sections of the tube, about 14 cm.
const STRAW: (f64, usize) = (0.25, 19);
/// How often the lips flap in a trill, in Hz, and how wide they get, in cm².
const TRILL: (f64, f64) = (25.0, 0.8);

/// What an exercise is like for the folds.
// The tests read what was felt; the page and the WAV files only the sound.
#[allow(dead_code)]
pub struct Felt {
    pub sound: Vec<f64>,
    /// The mean pressure across the folds, in cm of water.
    pub across: f64,
    /// How hard they ran into each other, in cm a second: the hardest in each hundredth of a
    /// second, averaged.
    pub hit: f64,
}

/// "a" with the mouth open, through a straw, or with the lips trilling.
pub fn exercise(version: usize) -> Felt {
    const WATER: f64 = 980.0;
    let rate = f64::from(RATE);
    let shape = SHAPES[2];
    let mut tube = Tube::default();
    let sections = Tube::sections(17.5, rate);
    tube.shape(&shape, sections);
    if version == 1 {
        tube.lengthen(STRAW.0, STRAW.1);
    }
    let mut folds = Folds::new(TENSED[version], rate);
    let (mut sound, mut across, mut hit) = (Vec::new(), 0.0, 0.0_f64);
    // The flow's steady part is no sound, and a little of the top is soaked up.
    let (mut still, mut soft) = (0.0, 0.0);
    let steady = samples(1.0)..samples(2.0);
    let (window, mut worst) = (samples(0.01), 0.0_f64);
    for i in 0..samples(3.0) {
        let t = i as f64 / rate;
        if version == 2 && i % 32 == 0 {
            // Plain arithmetic, not a cosine: these folds are so touchy that a difference in the
            // last digit between two machines' cosines would in time be heard.
            let up = 1.0 - (2.0 * (TRILL.0 * t).fract() - 1.0).abs();
            let flap = up * up * (3.0 - 2.0 * up);
            tube.pinched(&shape, sections, Some((LIPS_AT, 0.02 + TRILL.1 * flap)));
        }
        // The breath comes and goes over a fifth of a second.
        let breath = (t / 0.2).min((2.8 - t) / 0.2).clamp(0.0, 1.0);
        look(
            i,
            if version == 1 {
                STRAW.1 as f64 * SOUND / rate
            } else {
                0.0
            },
            || Mouth {
                areas: shape,
                length: 17.5,
                pinch: (version == 2).then(|| {
                    let up = 1.0 - (2.0 * (TRILL.0 * t).fract() - 1.0).abs();
                    (LIPS_AT, 0.02 + TRILL.1 * up * up * (3.0 - 2.0 * up))
                }),
                hiss: None,
                nose: 0.0,
                pursed: 0.0,
            },
        );
        let out = folds.advance(&mut tube, LUNGS * WATER * breath, shape[0]);
        still += 0.004 * (out - still);
        soft += 0.33 * (out - still - soft);
        sound.push(soft);
        if steady.contains(&i) {
            across += (LUNGS * WATER - folds.above()) / WATER / steady.len() as f64;
            worst = worst.max(folds.collision());
            if (i - steady.start) % window == window - 1 {
                hit += worst * window as f64 / steady.len() as f64;
                worst = 0.0;
            }
        }
    }
    Felt {
        sound: at_power(sound, 0.1),
        across,
        hit,
    }
}
// ANCHOR_END: exercise

// ANCHOR: high
/// The soprano's highest notes, C6, D6, E6 and G6, each with a shape, found by search, whose
/// second resonance is on the note.
pub const HIGH: [(u8, Shape); 4] = [
    (84, [6.3, 0.9, 2.0, 1.2, 8.0, 5.7, 8.0, 0.8]),
    (86, [7.8, 1.1, 3.7, 2.1, 6.8, 3.6, 5.1, 0.3]),
    (88, [8.0, 1.1, 6.2, 2.4, 6.3, 2.3, 3.8, 0.2]),
    (91, [6.2, 1.3, 8.0, 3.5, 6.1, 1.6, 2.5, 0.2]),
];
// ANCHOR_END: high

/// The seconds for each of the high notes.
pub const PEAK: f64 = 0.9;

/// Up to G6: the mouth left on "a", following the note, or following it with a whistle's tone.
fn whistle(who: usize, version: usize) -> Vec<f64> {
    let mut tract = singer(who, RATE);
    // ANCHOR: climb
    // Light folds, a mouth held fairly still, and the same strength of voice throughout.
    tract.head(1.0);
    tract.loosen(0.2);
    tract.set(VOLUME, 0.04);
    if version == 2 {
        tract.whistle(1.0);
    }
    let mut out = Vec::new();
    for (note, shape) in HIGH {
        if version > 0 {
            set_shape(&mut tract, &shape);
        }
        tract.note_on(note, 0.8);
        run(&mut tract, &mut out, PEAK - 0.1, |_, _| {});
        tract.note_off(note);
        run(&mut tract, &mut out, 0.1, |_, _| {});
    }
    // ANCHOR_END: climb
    run(&mut tract, &mut out, 0.4, |_, _| {});
    out
}

/// The `version`th take of [`TAKES`]`[which]`, by the singer `who` if it is a single singer's.
pub fn take(which: usize, version: usize, who: usize) -> Vec<f64> {
    let which = which.min(TAKES.len() - 1);
    let Take {
        name,
        versions,
        who: singers,
        ..
    } = TAKES[which];
    let version = version.min(versions.len() - 1);
    let who = if singers.contains(&who) {
        who
    } else {
        singers[0]
    };
    SEEN.with_borrow_mut(|seen| *seen = Seen::default());
    watch(Some(0));
    match name {
        "tone" => tone(who, version),
        "onset" => onset(who, version),
        "join" => join(who, version),
        "modify" => modify(who, version),
        "ring" => ring(who, version),
        "register" => register(who, version),
        "blend" => blend(version),
        "tuning" => tuning(version),
        "section" => section(version),
        "breathing" => breathing(version),
        "overtone" => overtone(who, version),
        "stops" => syllables(who, version, true),
        "hisses" => syllables(who, version, false),
        "ending" => ending(version),
        "hum" => hum(who, version),
        "nasal" => nasal(who, version),
        "room" => room(version),
        "lock" => lock(version),
        "drift" => drift(version),
        "straw" => exercise(version).sound,
        "whistle" => whistle(who, version),
        _ => unreachable!("no take is called {name}"),
    }
}
