//! A singing voice as a source and a filter: the vocal folds make a buzz, and the throat and
//! mouth colour it with a few resonances, the formants. The same resonances on a guitar make a
//! talk box.

use std::f64::consts::{PI, TAU};

use crate::guitar::{self, Guitar};
use crate::instrument::{Controls, Instrument, frequency};
use crate::osc::blep;

/// First and second formant, the two that name a vowel.
pub const F1: usize = 0;
pub const F2: usize = 1;
/// Scales every formant: a shorter throat has higher resonances.
pub const SIZE: usize = 2;
/// How sharply the folds snap shut, which sets how bright the buzz is.
pub const EFFORT: usize = 3;
/// How far the pitch swings, in cents, and how fast.
pub const VIBRATO: usize = 4;
pub const VIBRATO_HZ: usize = 5;
pub const BREATH: usize = 6;
pub const VOLUME: usize = 7;
/// 0 sings; 1 puts the mouth on a guitar, as a talk box does.
pub const SOURCE: usize = 8;
/// How many times a second the talk box's mouth opens and shuts by itself. 0 leaves it still.
pub const MOUTH: usize = 9;
/// What the talk box's guitar plays by itself.
pub const PHRASE: usize = 10;

// ANCHOR: vowels
/// The first three formants of five vowels, in Hz: the averages for men that Peterson and
/// Barney measured in 1952. In order: "ee", "eh", "ah", "aw", "oo".
pub const VOWELS: [[f64; 3]; 5] = [
    [270.0, 2290.0, 3010.0],
    [530.0, 1840.0, 2480.0],
    [730.0, 1090.0, 2440.0],
    [570.0, 840.0, 2410.0],
    [300.0, 870.0, 2240.0],
];
// ANCHOR_END: vowels

/// The third formant for any first and second: the vowels' own, each counting for more the
/// nearer it is.
pub fn third(f1: f64, f2: f64) -> f64 {
    let (mut sum, mut weights) = (0.0, 0.0);
    for [a, b, c] in VOWELS {
        let away = (f1 / a).ln().powi(2) + (f2 / b).ln().powi(2);
        let weight = 1.0 / (away * away + 1e-9);
        sum += weight * c;
        weights += weight;
    }
    sum / weights
}

// ANCHOR: resonator
/// One formant: a two-pole resonator that passes 0 Hz unchanged (Klatt, 1980).
#[derive(Clone, Copy, Default)]
pub struct Resonator {
    a: f64,
    b: f64,
    c: f64,
    past: [f64; 2],
}

impl Resonator {
    /// Rings at `hz`, with a peak `width` Hz across.
    pub fn tune(&mut self, hz: f64, width: f64, sample_rate: f64) {
        let radius = (-PI * width / sample_rate).exp();
        self.c = -radius * radius;
        self.b = 2.0 * radius * (TAU * hz / sample_rate).cos();
        self.a = 1.0 - self.b - self.c;
    }

    pub fn advance(&mut self, input: f64) -> f64 {
        let out = self.a * input + self.b * self.past[0] + self.c * self.past[1];
        self.past = [out, self.past[0]];
        out
    }
}
// ANCHOR_END: resonator

/// The widths of the five formants, in Hz.
const WIDTHS: [f64; 5] = [70.0, 90.0, 140.0, 220.0, 280.0];

// ANCHOR: tract
/// Five formants one after another: the sound goes through all of them.
#[derive(Clone, Copy, Default)]
pub struct Formants([Resonator; 5]);

impl Formants {
    pub fn tune(&mut self, f1: f64, f2: f64, size: f64, sample_rate: f64) {
        let hz = [f1, f2, third(f1, f2), 3300.0, 3750.0];
        for ((resonator, hz), width) in self.0.iter_mut().zip(hz).zip(WIDTHS) {
            resonator.tune((hz * size).min(0.45 * sample_rate), width, sample_rate);
        }
    }

    pub fn advance(&mut self, input: f64) -> f64 {
        self.0.iter_mut().fold(input, |x, r| r.advance(x))
    }
}
// ANCHOR_END: tract

// ANCHOR: glottis
/// The share of each cycle for which the folds are opening.
const OPENING: f64 = 0.4;

/// The change in the air let through by the vocal folds, after Rosenberg (1971). The flow rises
/// gently while they open and falls quickly as they shut, in the share `closing` of a cycle, then
/// stays at nothing. The lips radiate the change in flow, so that is what is made here. It ends
/// in a sharp jump, rounded like the saw's so that it does not alias.
pub fn glottis(phase: f64, step: f64, closing: f64) -> f64 {
    let shut = OPENING + closing;
    let slope = if phase < OPENING {
        0.5 * PI / OPENING * (PI * phase / OPENING).sin()
    } else if phase < shut {
        -0.5 * PI / closing * (0.5 * PI * (phase - OPENING) / closing).sin()
    } else {
        0.0
    };
    let jump = 0.5 * PI / closing;
    slope + 0.5 * jump * blep((phase - shut).rem_euclid(1.0), step)
}
// ANCHOR_END: glottis

const SINGERS: usize = 8;

/// How unsteady a singer is: the change of each cycle's length and strength from the next, as
/// shares, and how far the pitch drifts, in cents.
const JITTER: f64 = 0.005;
const SHIMMER: f64 = 0.04;
const DRIFT: f64 = 8.0;
/// How far the loudness wavers, as a share.
const SWELL: f64 = 0.35;
/// How far below a note a singer starts it, in cents.
const SCOOP: f64 = 40.0;

#[derive(Clone, Copy, Default)]
struct Singer {
    note: u8,
    held: bool,
    force: f64,
    level: f64,
    phase: f64,
    vibrato: f64,
    /// Samples since the note began.
    age: f64,
    /// How much of the way to full voice each sample goes while the note begins.
    attack: f64,
    /// This cycle's own length and strength, as differences from the usual.
    jitter: f64,
    shimmer: f64,
    /// Slow wanderings between about -1 and 1: of pitch, vibrato speed, vibrato depth and
    /// loudness.
    wander: [f64; 4],
}

/// Noise between -1 and 1.
fn random(seed: &mut u32) -> f64 {
    *seed ^= *seed << 13;
    *seed ^= *seed >> 17;
    *seed ^= *seed << 5;
    f64::from(*seed) / f64::from(u32::MAX) * 2.0 - 1.0
}

pub struct Voice {
    sample_rate: f64,
    controls: Controls<11>,
    singers: [Singer; SINGERS],
    /// Which singer takes the next note when all are busy.
    turn: usize,
    formants: Formants,
    /// Where the formants are now: they glide to where the controls put them, as a mouth does.
    shape: [f64; 2],
    clock: u32,
    mouth: f64,
    seed: u32,
    /// Where in its swing this voice's vibrato starts.
    start: f64,
    guitar: Guitar,
}

impl Voice {
    pub fn new(sample_rate: f64) -> Self {
        let ah = VOWELS[2];
        Voice {
            sample_rate,
            controls: Controls::new([
                (250.0, 850.0, ah[0]),
                (600.0, 2500.0, ah[1]),
                (0.8, 1.5, 1.0),    // size
                (0.0, 1.0, 0.5),    // effort
                (0.0, 100.0, 40.0), // vibrato depth, cents
                (3.0, 8.0, 5.5),    // vibrato speed, Hz
                (0.0, 1.0, 0.15),   // breath
                (0.0, 1.0, 0.6),    // volume
                (0.0, 1.0, 0.0),    // source
                (0.0, 4.0, 0.0),    // mouth
                (0.0, 3.0, 0.0),    // guitar phrase
            ]),
            singers: [Singer::default(); SINGERS],
            turn: 0,
            formants: Formants::default(),
            shape: [ah[0], ah[1]],
            clock: 0,
            mouth: 0.0,
            seed: 0x2545_F491,
            start: 0.0,
            guitar: Guitar::new(sample_rate),
        }
    }

    /// Makes this the `n`th of several voices, so that no two waver alike.
    pub(crate) fn join(&mut self, n: u32) {
        self.seed = (0x2545_F491 ^ n.wrapping_mul(0x9E37_79B9)) | 1;
        self.start = (f64::from(n) * 0.381_966).fract();
    }

    fn talking(&self) -> bool {
        self.controls.get(SOURCE) >= 0.5
    }

    fn noise(&mut self) -> f64 {
        random(&mut self.seed)
    }

    // ANCHOR: sing
    /// The buzz of every singer. Their notes differ, but they share one mouth.
    pub(crate) fn buzz(&mut self) -> f64 {
        let c = self.controls;
        let rate = self.sample_rate;
        // More effort, faster closing, more high harmonics.
        let closing = 0.3 - 0.22 * c.get(EFFORT);
        let breath = c.get(BREATH) * self.noise();
        let release = 1.0 / (0.06 * rate);
        let mut sum = 0.0;
        for s in self.singers.iter_mut().filter(|s| s.held || s.level > 0.0) {
            let target = if s.held { s.force } else { 0.0 };
            s.level += (target - s.level) * if s.held { s.attack } else { release };
            if !s.held && s.level < 1e-4 {
                s.level = 0.0;
                continue;
            }
            // Vibrato comes in after the note has settled.
            let grown = ((s.age / rate - 0.25) / 0.4).clamp(0.0, 1.0);
            // No two swings are alike: noise slowed to a few turns a second pushes each about.
            let slow = 1.0 - (-TAU * 1.5 / rate).exp();
            for w in &mut s.wander {
                *w = *w * (1.0 - slow) + random(&mut self.seed) * (1.5 * slow).sqrt();
            }
            let [drift, speed, depth, swell] = s.wander;
            s.vibrato = (s.vibrato + c.get(VIBRATO_HZ) * (1.0 + 0.12 * speed) / rate).fract();
            let swing = c.get(VIBRATO) * (1.0 + 0.35 * depth) * (TAU * s.vibrato).sin();
            let scoop = SCOOP * (-s.age / (0.07 * rate)).exp();
            let cents = grown * swing + DRIFT * drift - scoop;
            let step = frequency(s.note) * (cents / 1200.0).exp2() * (1.0 + s.jitter) / rate;
            s.phase += step;
            if s.phase >= 1.0 {
                s.phase -= 1.0;
                // A new cycle, a little longer or shorter and stronger or weaker.
                s.jitter = JITTER * 1.7 * random(&mut self.seed);
                s.shimmer = SHIMMER * 1.7 * random(&mut self.seed);
            }
            s.age += 1.0;
            // Breath is heard mostly while the folds are apart.
            let open = if s.phase < OPENING + closing {
                1.0
            } else {
                0.2
            };
            sum += s.level
                * (1.0 + SWELL * swell)
                * (1.0 + s.shimmer)
                * (glottis(s.phase, step, closing) + open * breath);
        }
        sum
    }
    // ANCHOR_END: sing

    /// The guitar as a talk box hears it: loud and clipped, to fill the mouth with harmonics.
    fn talk_source(&mut self) -> f64 {
        0.6 * (8.0 * self.guitar.advance()).tanh()
    }

    /// Glides the mouth towards where it should be.
    fn shape_mouth(&mut self) {
        let c = self.controls;
        let rate = self.sample_rate;
        let (mut f1, mut f2) = (c.get(F1), c.get(F2));
        // A talk box's player keeps the mouth moving: here between the chosen vowel and "oo".
        let speed = c.get(MOUTH);
        if self.talking() && speed > 0.0 {
            self.mouth = (self.mouth + speed * 32.0 / rate).fract();
            let shut = 0.5 - 0.5 * (TAU * self.mouth).cos();
            f1 += (VOWELS[4][0] - f1) * shut;
            f2 += (VOWELS[4][1] - f2) * shut;
        }
        let glide = 1.0 - (-32.0 / (0.03 * rate)).exp();
        self.shape[0] += (f1 - self.shape[0]) * glide;
        self.shape[1] += (f2 - self.shape[1]) * glide;
        // A singer does not let the pitch pass the first formant: the mouth opens to follow it.
        let top = self
            .singers
            .iter()
            .filter(|s| s.held)
            .map(|s| frequency(s.note))
            .fold(0.0, f64::max);
        let f1 = if self.talking() {
            self.shape[0]
        } else {
            self.shape[0].max(top / c.get(SIZE))
        };
        self.formants.tune(f1, self.shape[1], c.get(SIZE), rate);
    }
}

impl Instrument for Voice {
    fn note_on(&mut self, note: u8, velocity: f64) {
        if self.talking() {
            return self.guitar.note_on(note, velocity);
        }
        if !velocity.is_finite() || velocity <= 0.0 {
            return self.note_off(note);
        }
        let slot = self
            .singers
            .iter()
            .position(|s| s.note == note && (s.held || s.level > 0.0))
            .or_else(|| self.singers.iter().position(|s| !s.held && s.level == 0.0))
            .unwrap_or_else(|| {
                self.turn = (self.turn + 1) % SINGERS;
                self.turn
            });
        // Each singer's vibrato starts somewhere else, so that a chord is not one voice.
        let vibrato = (slot as f64 * 0.618_034 + self.start).fract();
        // No two notes are taken up equally fast: 70 to 130 ms.
        let seconds = 0.1 + 0.03 * random(&mut self.seed);
        let attack = 1.0 / (seconds * self.sample_rate);
        let s = &mut self.singers[slot];
        (s.note, s.held, s.force, s.age) = (note, true, 0.3 + 0.7 * velocity.min(1.0), 0.0);
        (s.vibrato, s.attack) = (vibrato, attack);
    }

    fn note_off(&mut self, note: u8) {
        self.guitar.note_off(note);
        for s in self.singers.iter_mut().filter(|s| s.note == note) {
            s.held = false;
        }
    }

    fn set(&mut self, control: usize, value: f64) {
        self.controls.set(control, value);
        if control == PHRASE {
            self.guitar.set(guitar::PHRASE, self.controls.get(PHRASE));
        }
    }

    fn advance(&mut self) -> f64 {
        if self.clock == 0 {
            self.shape_mouth();
        }
        self.clock = (self.clock + 1) % 32;
        let (source, gain) = if self.talking() {
            (self.talk_source(), 0.15)
        } else {
            (self.buzz(), 0.012)
        };
        gain * self.controls.get(VOLUME) * self.formants.advance(source)
    }
}
