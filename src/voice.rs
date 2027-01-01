//! The source of the voice: what the vocal folds push into the tube. Up to eight notes at once,
//! each a little unsteady, as a singer is.

use std::f64::consts::{PI, TAU};

use crate::instrument::{Controls, frequency};
use crate::osc::blep;

/// How sharply the folds snap shut, which sets how bright the buzz is.
pub const EFFORT: usize = 0;
/// How far the pitch swings, in cents, and how fast.
pub const VIBRATO: usize = 1;
pub const VIBRATO_HZ: usize = 2;
pub const BREATH: usize = 3;

// ANCHOR: glottis
/// The share of each cycle for which the folds are opening.
const OPENING: f64 = 0.4;
/// How strong the pure tone of a whistle is beside the pulse.
const PURE: f64 = 2.0;

/// The change in the air let through by the vocal folds, after Rosenberg (1971). The flow rises
/// gently while they open and falls quickly as they shut, in the share `closing` of a cycle, then
/// stays at nothing. The lips radiate the change in flow, so that is what is made here. It ends
/// in a sharp jump, rounded like the saw's so that it does not alias.
pub fn glottis(phase: f64, step: f64, closing: f64) -> f64 {
    pulse(phase, step, OPENING, closing)
}

/// [`glottis`] with the folds opening for any share of the cycle.
fn pulse(phase: f64, step: f64, opening: f64, closing: f64) -> f64 {
    let shut = opening + closing;
    let slope = if phase < opening {
        0.5 * PI / opening * (PI * phase / opening).sin()
    } else if phase < shut {
        -0.5 * PI / closing * (0.5 * PI * (phase - opening) / closing).sin()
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

// ANCHOR: head
/// The cycle of a light "head" voice: how long the folds take to open and to close, as shares.
/// They are then apart for nearly all of it, and close gently.
const HEAD_OPENING: f64 = 0.55;
const HEAD_CLOSING: f64 = 0.4;
// ANCHOR_END: head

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

/// The kinds of unsteadiness that can be turned down, to hear what each one does.
#[derive(Clone, Copy)]
pub enum Life {
    /// Jitter and shimmer: each cycle unlike the last.
    Cycles,
    /// The slow drift of pitch, loudness and vibrato.
    Wander,
    /// Arriving at a note from below.
    Scoop,
}

pub struct Voice {
    sample_rate: f64,
    controls: Controls<4>,
    singers: [Singer; SINGERS],
    /// How much of its usual unsteadiness is left, from 0 to 1, for each kind of [`Life`].
    life: [f64; 3],
    /// Which singer takes the next note when all are busy.
    turn: usize,
    seed: u32,
    /// Where in its swing this voice's vibrato starts.
    start: f64,
    /// What a singer does on purpose: see [`Voice::bend`] and the methods after it.
    bend: f64,
    voicing: f64,
    air: f64,
    onset: Option<f64>,
    head: f64,
    whistle: f64,
}

impl Voice {
    pub fn new(sample_rate: f64) -> Self {
        Voice {
            sample_rate,
            controls: Controls::new([
                (0.0, 1.0, 0.5),    // effort
                (0.0, 100.0, 40.0), // vibrato depth, cents
                (3.0, 8.0, 5.5),    // vibrato speed, Hz
                (0.0, 1.0, 0.15),   // breath
            ]),
            singers: [Singer::default(); SINGERS],
            life: [1.0; 3],
            turn: 0,
            seed: 0x2545_F491,
            start: 0.0,
            bend: 0.0,
            voicing: 1.0,
            air: 1.0,
            onset: None,
            head: 0.0,
            whistle: 0.0,
        }
    }

    pub fn set(&mut self, control: usize, value: f64) {
        self.controls.set(control, value);
    }

    // ANCHOR: join
    /// Turns one kind of unsteadiness down: 0 takes it away, 1 is as usual.
    pub fn liven(&mut self, what: Life, amount: f64) {
        if amount.is_finite() {
            self.life[what as usize] = amount.clamp(0.0, 1.0);
        }
    }

    /// Makes this the `n`th of several voices, so that no two waver alike.
    pub fn join(&mut self, n: u32) {
        self.seed = (0x2545_F491 ^ n.wrapping_mul(0x9E37_79B9)) | 1;
        self.start = (f64::from(n) * 0.381_966).fract();
    }
    // ANCHOR_END: join

    // ANCHOR: technique
    /// Moves every note's pitch by `cents`, to tune a chord or to slide from note to note.
    pub fn bend(&mut self, cents: f64) {
        if cents.is_finite() {
            self.bend = cents.clamp(-4800.0, 4800.0);
        }
    }

    /// How much of the buzz there is beside the breath: 1 is as usual, 0 is breath alone.
    pub fn voiced(&mut self, share: f64) {
        if share.is_finite() {
            self.voicing = share.clamp(0.0, 1.0);
        }
    }

    /// How much breath, in times the usual most that the breath control gives.
    pub fn airy(&mut self, times: f64) {
        if times.is_finite() {
            self.air = times.clamp(0.0, 8.0);
        }
    }

    /// How long the notes that begin from now on take to swell. `None` is each singer's habit.
    pub fn onset(&mut self, seconds: Option<f64>) {
        self.onset = seconds
            .filter(|s| s.is_finite())
            .map(|s| s.clamp(0.002, 2.0));
    }

    /// From 0, the full "chest" voice the singers use, to 1, a light "head" voice.
    pub fn head(&mut self, share: f64) {
        if share.is_finite() {
            self.head = share.clamp(0.0, 1.0);
        }
    }
    // ANCHOR_END: technique

    // ANCHOR: whistle
    /// From 0, the usual pulse, to 1, a flow that swells and ebbs smoothly and is never shut off:
    /// one pure tone, as in the highest notes of all.
    pub fn whistle(&mut self, share: f64) {
        if share.is_finite() {
            self.whistle = share.clamp(0.0, 1.0);
        }
    }
    // ANCHOR_END: whistle

    fn noise(&mut self) -> f64 {
        random(&mut self.seed)
    }

    // ANCHOR: sing
    /// The buzz of every singer. Their notes differ, but they share one mouth: the tube of [`crate::tract`].
    pub fn buzz(&mut self) -> f64 {
        let c = self.controls;
        let [cycles, wander, scooping] = self.life;
        let rate = self.sample_rate;
        // More effort, faster closing, more high harmonics.
        let closing = 0.3 - 0.22 * c.get(EFFORT);
        // Towards a head voice the folds are apart for longer and close more gently.
        let (voicing, bend) = (self.voicing, self.bend);
        let opening = OPENING + (HEAD_OPENING - OPENING) * self.head;
        let closing = closing + (HEAD_CLOSING - closing) * self.head;
        let breath = c.get(BREATH) * self.air * self.noise();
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
            let [drift, speed, depth, swell] = s.wander.map(|w| w * wander);
            s.vibrato = (s.vibrato + c.get(VIBRATO_HZ) * (1.0 + 0.12 * speed) / rate).fract();
            let swing = c.get(VIBRATO) * (1.0 + 0.35 * depth) * (TAU * s.vibrato).sin();
            let scoop = scooping * SCOOP * (-s.age / (0.07 * rate)).exp();
            let cents = grown * swing + DRIFT * drift - scoop + bend;
            let step = frequency(s.note) * (cents / 1200.0).exp2() * (1.0 + s.jitter) / rate;
            s.phase += step;
            if s.phase >= 1.0 {
                s.phase -= 1.0;
                // A new cycle, a little longer or shorter and stronger or weaker.
                s.jitter = cycles * JITTER * 1.7 * random(&mut self.seed);
                s.shimmer = cycles * SHIMMER * 1.7 * random(&mut self.seed);
            }
            s.age += 1.0;
            // Breath is heard mostly while the folds are apart.
            let open = if s.phase < opening + closing {
                1.0
            } else {
                0.2
            };
            let mut flow = pulse(s.phase, step, opening, closing);
            if self.whistle > 0.0 {
                flow += self.whistle * (PURE * (TAU * s.phase).sin() - flow);
            }
            sum += s.level
                * (1.0 + SWELL * swell)
                * (1.0 + s.shimmer)
                * (voicing * flow + open * breath);
        }
        sum
    }
    // ANCHOR_END: sing

    /// `velocity` is above 0 and at most 1.
    pub fn note_on(&mut self, note: u8, velocity: f64) {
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
        let attack = 1.0 / (self.onset.unwrap_or(seconds) * self.sample_rate);
        let s = &mut self.singers[slot];
        (s.note, s.held, s.force, s.age) = (note, true, 0.3 + 0.7 * velocity.min(1.0), 0.0);
        (s.vibrato, s.attack) = (vibrato, attack);
    }

    pub fn note_off(&mut self, note: u8) {
        for s in self.singers.iter_mut().filter(|s| s.note == note) {
            s.held = false;
        }
    }
}
