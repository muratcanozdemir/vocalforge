//! Vocal folds that move by themselves, and feel what the tube above does to them: one mass on a
//! spring, with a wave running up its surface, after Titze (1988). The flow through them follows
//! the pressure on both sides. Lengths are in cm, masses in g, times in s.

use crate::tract::{SOUND, Tube};

/// The density of the air, in g/cm³.
const AIR: f64 = 0.00114;
/// The length of the folds, and half the gap between them at rest.
const LONG: f64 = 1.4;
const GAP: f64 = 0.015;
/// The mass of a square cm of fold, and the share of critical damping it has.
const MASS: f64 = 0.35;
const DAMPING: f64 = 0.2;
/// The half width of swing beyond which the tissue soaks up much more.
const WIDE: f64 = 0.08;
/// How long the wave on the surface takes from the bottom of a fold to the top, half of it.
const SURFACE: f64 = 0.0012;
/// How much stiffer the folds are while they press on each other.
const PRESS: f64 = 3.0;

// ANCHOR: folds
pub struct Folds {
    step: f64,
    /// The natural frequency, in radians a second.
    spring: f64,
    /// How far the middle of a fold is from rest, outwards, and how fast it moves.
    out: f64,
    speed: f64,
    /// The pressure just above the folds.
    above: f64,
}

impl Folds {
    pub fn new(hz: f64, sample_rate: f64) -> Self {
        Folds {
            step: 1.0 / sample_rate,
            spring: std::f64::consts::TAU * hz,
            // A small push to start from.
            out: 0.001,
            speed: 0.0,
            above: 0.0,
        }
    }

    /// How far from rest the folds are, in cm.
    pub fn swing(&self) -> f64 {
        self.out
    }

    /// The pressure just above the folds, in dyn/cm², at the last sample.
    pub fn above(&self) -> f64 {
        self.above
    }

    /// How fast the folds are running into each other, in cm a second: 0 while they are apart.
    pub fn collision(&self) -> f64 {
        if self.out < -GAP {
            (-self.speed).max(0.0)
        } else {
            0.0
        }
    }

    /// Moves folds and tube on by one sample, with `lungs` the pressure below in dyn/cm² and
    /// `area` that of the tube just above. Gives what leaves the far end.
    pub fn advance(&mut self, tube: &mut Tube, lungs: f64, area: f64) -> f64 {
        // The bottom edge leads and the top follows.
        let below = 2.0 * LONG * (GAP + self.out + SURFACE * self.speed);
        let above = 2.0 * LONG * (GAP + self.out - SURFACE * self.speed);
        let open = below.min(above).max(0.0);
        // The air gets through as fast as the pressure across the gap drives it, and as it goes
        // in raises the pressure above, which drives it less.
        let resists = AIR * SOUND / area;
        let back = tube.pressure_below();
        let across = lungs - back;
        let lean = open * open * resists / AIR;
        let drive = 2.0 * open * open * across.abs() / AIR;
        let flow = across.signum() * ((lean * lean + drive).sqrt() - lean);
        let over = back + resists * flow;
        self.above = over;
        // Between the folds the pressure is higher when the gap narrows upwards, as it does
        // while they open, than when it widens, as while they close.
        let between = if below > 0.0 {
            over + (lungs - over) * (1.0 - above.max(0.0) / below).max(-1.0)
        } else {
            over
        };
        let touching = if open == 0.0 { PRESS } else { 0.0 };
        let stiff = self.spring * self.spring;
        let soak = 2.0 * DAMPING * self.spring * (1.0 + (self.out / WIDE).powi(2));
        let pushed = between / MASS
            - soak * self.speed
            - stiff * (self.out + touching * (self.out + GAP).min(0.0));
        self.speed += self.step * pushed;
        self.out += self.step * self.speed;
        tube.advance(resists * flow)
    }
}
// ANCHOR_END: folds
