//! The vocal tract as a tube in short sections, after Kelly and Lochbaum (1962). Waves run both
//! ways along it and are partly turned back wherever its width changes. Its resonances are not
//! set anywhere: they follow from its shape.

use std::f64::consts::TAU;

use crate::instrument::{Controls, Instrument};
use crate::voice::{self, Voice};

/// The speed of sound in warm, moist air, in cm a second.
pub const SOUND: f64 = 35_000.0;
/// Widths are set at this many places, from the folds to the lips. Controls 0 to 7 are their
/// areas in cm².
pub const PLACES: usize = 8;
pub const LENGTH: usize = 8;
pub const EFFORT: usize = 9;
pub const VIBRATO: usize = 10;
pub const BREATH: usize = 11;
pub const VOLUME: usize = 12;
/// What it sings by itself, numbered from 1. 0 leaves it to the keys.
pub const PLAYS: usize = 13;
/// Above this, in Hz, the folds' closing dulls the buzz.
pub const CLOSING: usize = 14;

// ANCHOR: vowels
/// The first three resonances of five vowels, in Hz: the averages for men that Peterson and
/// Barney measured in 1952. In order: "ee", "eh", "ah", "aw", "oo".
pub const VOWELS: [[f64; 3]; 5] = [
    [270.0, 2290.0, 3010.0],
    [530.0, 1840.0, 2480.0],
    [730.0, 1090.0, 2440.0],
    [570.0, 840.0, 2410.0],
    [300.0, 870.0, 2240.0],
];
// ANCHOR_END: vowels

// ANCHOR: shapes
/// Areas that give roughly each vowel, in the same order, fitted to the resonances in [`VOWELS`]. None is measured from anybody's throat.
pub const SHAPES: [[f64; PLACES]; 5] = [
    [1.1, 2.3, 8.0, 5.2, 1.3, 0.5, 0.5, 3.7],
    [1.2, 1.9, 4.6, 5.5, 3.1, 2.5, 4.2, 4.8],
    [1.8, 0.5, 0.3, 1.7, 4.0, 7.8, 7.4, 5.4],
    [2.0, 0.3, 0.3, 0.9, 2.3, 7.2, 4.0, 1.0],
    [4.5, 2.1, 6.9, 1.0, 0.4, 2.5, 6.0, 0.4],
];
// ANCHOR_END: shapes

/// A syllable: its note, the vowel in [`SHAPES`] and its length in beats.
type Sung = (u8, usize, f64);
const EE: usize = 0;
const EH: usize = 1;
const AH: usize = 2;
const AW: usize = 3;
const OO: usize = 4;

/// The opening of Harry Dacre's *Daisy Bell* (1892), and the five vowels up and down a chord,
/// each with the seconds in its beat.
const TUNES: [(f64, &[Sung]); 2] = [
    (
        0.36,
        &[
            (62, EH, 3.0),
            (59, EE, 3.0),
            (55, EH, 3.0),
            (50, EE, 3.0),
            (52, EE, 1.0),
            (54, EE, 1.0),
            (55, AW, 1.0),
            (52, AH, 2.0),
            (55, EH, 1.0),
            (50, OO, 6.0),
            (57, AH, 3.0),
            (62, AH, 3.0),
            (59, EH, 3.0),
            (55, EE, 3.0),
            (52, AW, 1.0),
            (54, AW, 1.0),
            (55, EH, 1.0),
            (57, AH, 2.0),
            (59, AH, 1.0),
            (57, OO, 6.0),
        ],
    ),
    (
        0.5,
        &[
            (48, EE, 1.0),
            (52, EH, 1.0),
            (55, AH, 1.0),
            (60, AW, 1.0),
            (55, OO, 1.0),
            (52, AH, 1.0),
            (48, OO, 3.0),
        ],
    ),
];

/// Room for the longest tube at the highest sample rate.
const MOST: usize = 128;
/// What is left of a wave after a section.
const KEPT: f64 = 0.999;
/// How much the folds and the lips turn back.
const FOLDS: f64 = 0.97;
const LIPS: f64 = 0.9;
/// And how much they turn back when pursed as far as they go.
const PURSED: f64 = 0.99;
/// The seconds the mouth takes to cover most of the way to a new shape.
const GLIDE: f64 = 0.09;
/// How far each place wavers about its area, as a share: no mouth is held quite still.
const WOBBLE: f64 = 0.22;
/// Above this, in Hz, the soft walls of a real throat soak up more and more of the sound.
const SOFT: f64 = 3000.0;

// ANCHOR: tube
/// A tube of equal sections, each as long as sound travels in one sample.
#[derive(Clone, Copy)]
pub struct Tube {
    sections: usize,
    /// The wave going to the lips and the wave coming back, in each section.
    out: [f64; MOST],
    back: [f64; MOST],
    /// Of each junction, how much of a wave is turned back.
    turned: [f64; MOST],
    last: f64,
    /// How much more than usual the lips turn back, from 0 to 1: see [`Tube::purse`].
    pursed: f64,
    nose: Nose,
    /// The area at the far end.
    end: f64,
}
// ANCHOR_END: tube

// ANCHOR: nose
/// The areas of the passage through the nose, from the soft palate to the nostrils, in cm².
pub const NOSE: [f64; PLACES] = [2.0, 3.5, 5.0, 4.5, 3.5, 2.5, 1.5, 1.2];
/// How far along the tube the nose branches off, and its length as a share of a 17.5 cm tube.
pub const BRANCH: f64 = 0.5;
pub const NOSE_LENGTH: f64 = 0.65;
/// What is left of a wave after a section of the nose, which is narrow, folded and damp.
const NOSE_KEPT: f64 = 0.99;

/// The second tube. It is joined only while the soft palate is down.
#[derive(Clone, Copy)]
struct Nose {
    /// The area of the way in, in cm²: 0 is shut.
    open: f64,
    out: [f64; NOSE_MOST],
    back: [f64; NOSE_MOST],
    last: f64,
    /// The areas of the mouth on each side of the join.
    mouth: [f64; 2],
    /// How much of the lips' opening a consonant leaves, from 0 to 1.
    lips: f64,
}
// ANCHOR_END: nose

const NOSE_MOST: usize = 96;

impl Tube {
    /// `length` in cm. The sections cannot be cut: the length is rounded to a whole number.
    pub fn sections(length: f64, sample_rate: f64) -> usize {
        ((length * sample_rate / SOUND).round() as usize).clamp(2, MOST)
    }

    /// Shapes the tube from areas at places spaced evenly from the folds to the lips.
    pub fn shape(&mut self, areas: &[f64; PLACES], sections: usize) {
        self.pinched(areas, sections, None);
    }

    // ANCHOR: pinch
    /// As [`Tube::shape`], but squeezed to no more than an area at one point, given as the share
    /// of the way from the folds to the lips: where the tongue or the lips make a consonant.
    pub fn pinched(&mut self, areas: &[f64; PLACES], sections: usize, pinch: Option<(f64, f64)>) {
        self.sections = sections.clamp(2, MOST);
        let area = |i: usize| {
            let at = i as f64 / (self.sections - 1) as f64 * (PLACES - 1) as f64;
            let below = (at as usize).min(PLACES - 2);
            let open = areas[below] + (at - below as f64) * (areas[below + 1] - areas[below]);
            match pinch {
                Some((point, most)) if i == section(point, self.sections) => open.min(most),
                _ => open,
            }
        };
        // ANCHOR: junctions
        for i in 0..self.sections - 1 {
            let (here, next) = (area(i), area(i + 1));
            self.turned[i] = (here - next) / (here + next);
        }
        // ANCHOR_END: junctions
        self.end = area(self.sections - 1);
        let join = section(BRANCH, self.sections).min(self.sections - 2);
        self.nose.mouth = [area(join), area(join + 1)];
        let last = self.sections - 1;
        self.nose.lips = match pinch {
            Some((point, most)) if section(point, self.sections) == last => {
                (most / areas[PLACES - 1]).min(1.0)
            }
            _ => 1.0,
        };
    }
    // ANCHOR_END: pinch

    // ANCHOR: hiss
    /// Adds a sound made inside the tube, at a point given as for [`Tube::pinched`]: the rush of
    /// air through a narrow place. It runs on towards the lips from there.
    pub fn stir(&mut self, point: f64, input: f64) {
        let just_past = section(point, self.sections) + 1;
        self.out[just_past.min(self.sections - 1)] += input;
    }
    // ANCHOR_END: hiss

    // ANCHOR: purse
    /// Purses the lips, from 0, as usual, to 1: a smaller, longer opening lets less of a wave
    /// out, so more comes back and the resonances are sharper.
    pub fn purse(&mut self, share: f64) {
        if share.is_finite() {
            self.pursed = share.clamp(0.0, 1.0);
        }
    }
    // ANCHOR_END: purse

    /// Lowers the soft palate to leave a way into the nose of an area in cm²: 0 shuts it.
    pub fn open_nose(&mut self, area: f64) {
        if area.is_finite() {
            self.nose.open = area.clamp(0.0, 4.0);
        }
    }

    // ANCHOR: straw
    /// Adds a narrow tube of one width to the end of the shape, as a drinking straw held in the
    /// lips does: its area in cm² and its length in sections. Call it after [`Tube::shape`].
    pub fn lengthen(&mut self, area: f64, more: usize) {
        let more = more.min(MOST - self.sections);
        if more == 0 || !area.is_finite() || area <= 0.0 {
            return;
        }
        self.turned[self.sections - 1] = (self.end - area) / (self.end + area);
        self.turned[self.sections..self.sections + more - 1].fill(0.0);
        self.sections += more;
        self.end = area;
    }
    // ANCHOR_END: straw

    /// The pressure just above the folds if they let no air through now.
    pub fn pressure_below(&self) -> f64 {
        (1.0 + FOLDS) * self.back[0]
    }

    // ANCHOR: advance
    /// Takes what the folds push in and gives what leaves the lips, one sample on.
    pub fn advance(&mut self, input: f64) -> f64 {
        let n = self.sections;
        let arriving = self.out[n - 1];
        // The open end turns the low frequencies back, upside down, and lets the high ones out.
        let lips = LIPS + (PURSED - LIPS) * self.pursed;
        let returned = -lips * 0.5 * (arriving + self.last);
        self.last = arriving;
        // At the nearly closed end the returning wave joins what the folds push in.
        let mut going = input + FOLDS * self.back[0];
        let join = (self.nose.open > 0.0).then(|| section(BRANCH, n).min(n - 2));
        let mut snorted = 0.0;
        for i in 0..n - 1 {
            if join == Some(i) {
                let (onward, returned);
                (onward, returned, snorted) = self.fork(self.out[i], self.back[i + 1]);
                self.back[i] = KEPT * returned;
                self.out[i] = going;
                going = KEPT * onward;
                continue;
            }
            // At each junction some of both waves turns round and the rest goes through.
            let turn = self.turned[i] * (self.out[i] - self.back[i + 1]);
            let onward = self.out[i] + turn;
            self.back[i] = KEPT * (self.back[i + 1] + turn);
            self.out[i] = going;
            going = KEPT * onward;
        }
        self.out[n - 1] = going;
        self.back[n - 1] = returned;
        // What leaves is the flow through the lips: what arrives, less what goes back. The
        // singers' buzz already counts how lips radiate a flow, so the pressure here, which
        // counts it again, would make every vowel a thin "ee".
        // Sealed lips let nothing out, whatever presses on them from inside. Only a hum keeps
        // them shut for long enough to matter.
        let lips = if join.is_some() { self.nose.lips } else { 1.0 };
        (arriving - returned) * lips + snorted
    }
    // ANCHOR_END: advance

    // ANCHOR: fork
    /// Where the tube forks. The three ways share one pressure, which each wave coming in adds to
    /// in proportion to the area it comes through, and each way takes away that pressure less
    /// what it brought. Also moves the waves in the nose on, and gives what leaves the nostrils.
    fn fork(&mut self, from_folds: f64, from_lips: f64) -> (f64, f64, f64) {
        let count = ((self.sections as f64 * NOSE_LENGTH).round() as usize).clamp(2, NOSE_MOST);
        let nose = &mut self.nose;
        let area = |i: usize| {
            let at = i as f64 / (count - 1) as f64 * (PLACES - 1) as f64;
            let below = (at as usize).min(PLACES - 2);
            NOSE[below] + (at - below as f64) * (NOSE[below + 1] - NOSE[below])
        };
        let ways = [nose.mouth[0], nose.mouth[1], nose.open];
        let brought = [from_folds, from_lips, nose.back[0]];
        let pressure =
            2.0 * (0..3).map(|i| ways[i] * brought[i]).sum::<f64>() / ways.iter().sum::<f64>();
        let arriving = nose.out[count - 1];
        let returned = -LIPS * 0.5 * (arriving + nose.last);
        nose.last = arriving;
        let mut going = pressure - nose.back[0];
        for i in 0..count - 1 {
            let (here, next) = (area(i), area(i + 1));
            let turn = (here - next) / (here + next) * (nose.out[i] - nose.back[i + 1]);
            let onward = nose.out[i] + turn;
            nose.back[i] = NOSE_KEPT * (nose.back[i + 1] + turn);
            nose.out[i] = going;
            going = NOSE_KEPT * onward;
        }
        nose.out[count - 1] = going;
        nose.back[count - 1] = returned;
        // The nostrils are smaller than the mouth, and so let less out for the same pressure.
        let out = (arriving - returned) * NOSE[PLACES - 1] / 4.0;
        (pressure - from_lips, pressure - from_folds, out)
    }
    // ANCHOR_END: fork
}

/// Which of `sections` lies a share `point` of the way from the folds to the lips.
fn section(point: f64, sections: usize) -> usize {
    (point.clamp(0.0, 1.0) * (sections - 1) as f64).round() as usize
}

impl Default for Tube {
    fn default() -> Self {
        Tube {
            sections: 2,
            out: [0.0; MOST],
            back: [0.0; MOST],
            turned: [0.0; MOST],
            last: 0.0,
            pursed: 0.0,
            end: 1.0,
            nose: Nose {
                open: 0.0,
                out: [0.0; NOSE_MOST],
                back: [0.0; NOSE_MOST],
                last: 0.0,
                mouth: [1.0; 2],
                lips: 1.0,
            },
        }
    }
}

// ANCHOR: band
/// A band-pass filter about `hz`: what it takes of the new noise, and of its last two outputs.
fn band(hz: f64, sharp: f64, sample_rate: f64) -> [f64; 3] {
    let at = TAU * hz / sample_rate;
    let width = at.sin() / (2.0 * sharp);
    let whole = 1.0 + width;
    [
        width / whole,
        -2.0 * at.cos() / whole,
        (1.0 - width) / whole,
    ]
}
// ANCHOR_END: band

// ANCHOR: closing
/// How much of the new each sample adds to a buzz rounded off above `hz`.
fn closing(hz: f64, sample_rate: f64) -> f64 {
    1.0 - (-TAU * hz / sample_rate).exp()
}
// ANCHOR_END: closing

/// How a mouth stands at one moment, for drawing it.
#[derive(Clone, Copy)]
pub struct Mouth {
    /// The areas at the places, before their wobble, and the length in cm.
    pub areas: [f64; PLACES],
    pub length: f64,
    /// Where it is squeezed and to what area, and where noise is made.
    pub pinch: Option<(f64, f64)>,
    pub hiss: Option<f64>,
    /// The area of the way into the nose, and how far the lips are pursed.
    pub nose: f64,
    pub pursed: f64,
}

/// Singers with a tube for a mouth.
pub struct Tract {
    sample_rate: f64,
    controls: Controls<15>,
    voice: Voice,
    tube: Tube,
    /// The buzz with its snap rounded off, and how much of the new each sample adds to it.
    buzz: f64,
    round: f64,
    /// What has got past the soft walls, and how much of the new each sample adds to it.
    soft: f64,
    take: f64,
    /// The areas now: they glide to where the controls put them.
    areas: [f64; PLACES],
    /// Where they are gliding to: the controls' areas, or the vowel a tune is on.
    mouth: [f64; PLACES],
    /// The seconds the areas take to cover most of the way there.
    glide: f64,
    /// The syllable a tune comes to next, the samples left of this one, and the note sounding.
    next: usize,
    left: f64,
    sung: Option<u8>,
    clock: u32,
    /// Each place's slow wandering between about -1 and 1, and the noise that drives it.
    wobble: [f64; PLACES],
    /// How much of that wandering shows, from 0 to 1.
    loose: f64,
    seed: u32,
    /// Where the mouth is squeezed and to what area, and how strong the noise made where.
    pinch: Option<(f64, f64)>,
    hiss: (f64, f64),
    hiss_seed: u32,
    /// The filter that colours the noise, and its last two inputs and outputs.
    colour: [f64; 3],
    hissed: [f64; 4],
}

impl Tract {
    pub fn new(sample_rate: f64) -> Self {
        let ah = SHAPES[2];
        let place = |i: usize| (0.2, 8.0, ah[i]);
        Tract {
            sample_rate,
            controls: Controls::new([
                place(0),
                place(1),
                place(2),
                place(3),
                place(4),
                place(5),
                place(6),
                place(7),
                (13.0, 20.0, 17.5), // length, cm
                (0.0, 1.0, 0.5),    // effort
                (0.0, 100.0, 40.0), // vibrato, cents
                (0.0, 1.0, 0.15),   // breath
                (0.0, 1.0, 0.6),    // volume
                (0.0, 2.0, 0.0),    // plays
                // Real folds take a moment to stop the air.
                (1000.0, 16_000.0, 2000.0), // closing corner, Hz
            ]),
            voice: Voice::new(sample_rate),
            tube: Tube::default(),
            buzz: 0.0,
            round: closing(2000.0, sample_rate),
            soft: 0.0,
            take: 1.0 - (-TAU * SOFT / sample_rate).exp(),
            areas: ah,
            mouth: ah,
            glide: GLIDE,
            next: 0,
            left: 0.0,
            sung: None,
            clock: 0,
            wobble: [0.0; PLACES],
            loose: 1.0,
            seed: 0x9E37_79B9,
            pinch: None,
            hiss: (0.0, 0.0),
            hiss_seed: 0x6C07_8965,
            colour: band(4000.0, 1.0, sample_rate),
            hissed: [0.0; 4],
        }
    }

    /// Makes this the `n`th of several singers, so that no two waver alike.
    pub fn join(&mut self, n: u32) {
        self.voice.join(n);
        self.seed = (0x9E37_79B9 ^ n.wrapping_mul(0x2545_F491)) | 1;
    }

    /// Turns the voice's unsteadiness down, as [`Voice::liven`] does.
    pub fn liven(&mut self, what: voice::Life, amount: f64) {
        self.voice.liven(what, amount);
    }

    /// Turns the mouth's wobble down: 0 holds it still, 1 is as usual.
    pub fn loosen(&mut self, amount: f64) {
        if amount.is_finite() {
            self.loose = amount.clamp(0.0, 1.0);
        }
    }

    /// Sets the seconds the mouth takes to cover most of the way to a new shape: 0 is at once,
    /// for a caller that moves it bit by bit itself.
    pub fn follow(&mut self, seconds: f64) {
        if seconds.is_finite() {
            self.glide = seconds.clamp(0.0, 1.0);
        }
    }

    /// The areas of the mouth as it is now, before its wobble.
    pub fn areas(&self) -> [f64; PLACES] {
        self.areas
    }

    /// The mouth as it is now.
    pub fn mouth(&self) -> Mouth {
        Mouth {
            areas: self.areas,
            length: self.controls.get(LENGTH),
            pinch: self.pinch,
            hiss: (self.hiss.1 > 0.0).then_some(self.hiss.0),
            nose: self.tube.nose.open,
            pursed: self.tube.pursed,
        }
    }

    /// Squeezes the mouth, as [`Tube::pinched`] does, until told otherwise.
    pub fn pinch(&mut self, pinch: Option<(f64, f64)>) {
        self.pinch = pinch.filter(|(at, most)| at.is_finite() && *most > 0.0);
    }

    /// Makes noise of a strength at a point of the tube, until told otherwise: 0 is none. The
    /// noise is loudest near `hz`, and the lower `sharp` is the wider it spreads about it.
    pub fn hiss(&mut self, point: f64, strength: f64, (hz, sharp): (f64, f64)) {
        if [point, strength, hz, sharp].iter().all(|x| x.is_finite()) {
            self.hiss = (point, strength.clamp(0.0, 40.0));
            let hz = hz.clamp(20.0, 0.45 * self.sample_rate);
            self.colour = band(hz, sharp.clamp(0.1, 20.0), self.sample_rate);
        }
    }

    /// Opens the way into the nose, as [`Tube::open_nose`] does.
    pub fn open_nose(&mut self, area: f64) {
        self.tube.open_nose(area);
    }

    /// Purses the lips, as [`Tube::purse`] does.
    pub fn purse(&mut self, share: f64) {
        self.tube.purse(share);
    }

    /// Moves every note's pitch, as [`Voice::bend`] does.
    pub fn bend(&mut self, cents: f64) {
        self.voice.bend(cents);
    }

    /// Sets how much of the buzz there is beside the breath, as [`Voice::voiced`] does.
    pub fn voiced(&mut self, share: f64) {
        self.voice.voiced(share);
    }

    /// Sets how much breath, as [`Voice::airy`] does.
    pub fn airy(&mut self, times: f64) {
        self.voice.airy(times);
    }

    /// Sets how long new notes take to swell, as [`Voice::onset`] does.
    pub fn onset(&mut self, seconds: Option<f64>) {
        self.voice.onset(seconds);
    }

    /// Lightens the voice, as [`Voice::head`] does.
    pub fn head(&mut self, share: f64) {
        self.voice.head(share);
    }

    /// Turns the voice towards a whistle, as [`Voice::whistle`] does.
    pub fn whistle(&mut self, share: f64) {
        self.voice.whistle(share);
    }

    /// Moves the tune on one sample.
    fn sing(&mut self) {
        let plays = self.controls.get(PLAYS).round() as usize;
        let Some(&(beat, tune)) = plays.checked_sub(1).and_then(|i| TUNES.get(i)) else {
            return;
        };
        if self.left <= 0.0 {
            let (note, vowel, beats) = tune[self.next % tune.len()];
            self.next = (self.next + 1) % tune.len();
            self.left = beats * beat * self.sample_rate;
            self.mouth = SHAPES[vowel];
            self.voice.note_on(note, 0.8);
            self.sung = Some(note);
        }
        self.left -= 1.0;
        // A short breath before the next syllable.
        if self.left < 0.06 * self.sample_rate
            && let Some(note) = self.sung.take()
        {
            self.voice.note_off(note);
        }
    }
}

impl Instrument for Tract {
    fn note_on(&mut self, note: u8, velocity: f64) {
        self.voice.note_on(note, velocity);
    }

    fn note_off(&mut self, note: u8) {
        self.voice.note_off(note);
    }

    fn set(&mut self, control: usize, value: f64) {
        let before = self.controls.get(PLAYS.min(control));
        self.controls.set(control, value);
        if control == CLOSING {
            self.round = closing(self.controls.get(CLOSING), self.sample_rate);
        }
        // A shape set by hand is taken up at once, and holds until a tune's next syllable.
        if control < PLACES {
            self.mouth[control] = self.controls.get(control);
        }
        // Another tune, or none, starts from the top with the mouth as the controls have it.
        if control == PLAYS && self.controls.get(PLAYS) != before {
            if let Some(note) = self.sung.take() {
                self.voice.note_off(note);
            }
            (self.next, self.left) = (0, 0.0);
            self.mouth = std::array::from_fn(|i| self.controls.get(i));
        }
        let theirs = match control {
            EFFORT => voice::EFFORT,
            VIBRATO => voice::VIBRATO,
            BREATH => voice::BREATH,
            _ => return,
        };
        self.voice.set(theirs, self.controls.get(control));
    }

    fn advance(&mut self) -> f64 {
        self.sing();
        if self.clock == 0 {
            let glide = 1.0 - (-32.0 / (self.glide * self.sample_rate)).exp();
            for (i, area) in self.areas.iter_mut().enumerate() {
                *area += (self.mouth[i] - *area) * glide;
            }
            let sections = Tube::sections(self.controls.get(LENGTH), self.sample_rate);
            // ANCHOR: wobble
            // Noise slowed to a few turns a second.
            let slow = 1.0 - (-TAU * 3.0 * 32.0 / self.sample_rate).exp();
            let mut shape = self.areas;
            for (area, w) in shape.iter_mut().zip(&mut self.wobble) {
                self.seed ^= self.seed << 13;
                self.seed ^= self.seed >> 17;
                self.seed ^= self.seed << 5;
                let noise = f64::from(self.seed) / f64::from(u32::MAX) * 2.0 - 1.0;
                *w = *w * (1.0 - slow) + noise * (1.5 * slow).sqrt();
                *area *= (1.0 + self.loose * WOBBLE * *w).max(0.5);
            }
            // ANCHOR_END: wobble
            self.tube.pinched(&shape, sections, self.pinch);
        }
        self.clock = (self.clock + 1) % 32;
        self.buzz += self.round * (self.voice.buzz() - self.buzz);
        let (point, strength) = self.hiss;
        if strength > 0.0 {
            self.hiss_seed ^= self.hiss_seed << 13;
            self.hiss_seed ^= self.hiss_seed >> 17;
            self.hiss_seed ^= self.hiss_seed << 5;
            let noise = f64::from(self.hiss_seed) / f64::from(u32::MAX) * 2.0 - 1.0;
            let [gain, once, twice] = self.colour;
            let [x1, x2, y1, y2] = self.hissed;
            let coloured = gain * (noise - x2) - once * y1 - twice * y2;
            self.hissed = [noise, x1, coloured, y1];
            self.tube.stir(point, strength * coloured);
        }
        self.soft += self.take * (self.tube.advance(self.buzz) - self.soft);
        0.035 * self.controls.get(VOLUME) * self.soft
    }
}
