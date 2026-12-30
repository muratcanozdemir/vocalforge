//! Vocal folds that move by themselves, as two masses on each side (Ishizaka and Flanagan, 1972,
//! in the shorter form of Steinecke and Herzel, 1995), under the tube of [`crate::tube`]. No
//! pitch is set anywhere and no noise is added: the breath pushes the folds apart, they swing
//! shut again, and the waves that come back down the tube push on them too.
//!
//! Units are cm, g and seconds, so pressures are in dyn/cm², 980.665 to a cm of water.

use crate::tube::{PLACES, Tube, Walls};

const AIR: f64 = 0.001_14;
/// A cm of water, in dyn/cm².
pub const CM_WATER: f64 = 980.665;

/// Lower and upper mass, in g, and their springs and the spring between them, in dyn/cm.
const MASS: [f64; 2] = [0.125, 0.025];
const SPRING: [f64; 2] = [80_000.0, 8_000.0];
const BETWEEN: f64 = 25_000.0;
/// How strongly each is damped, as a share of critical damping.
const DAMPING: [f64; 2] = [0.1, 0.6];
/// Thickness of each mass along the flow, and the length of the folds, in cm.
const THICK: [f64; 2] = [0.25, 0.05];
const LONG: f64 = 1.4;
/// Opening at rest, in cm².
const REST: f64 = 0.05;
/// Steps of the folds to each sample of the tube.
const STEPS: usize = 2;

/// What the singer does with the folds.
#[derive(Clone, Copy, Debug)]
pub struct Larynx {
    /// Pressure from the lungs, in cm of water.
    pub lungs: f64,
    /// Scales the springs up and the masses down, so that the pitch goes with it.
    pub tension: f64,
    /// The right fold's tension as a share of the left's. 1 is a healthy pair.
    pub balance: f64,
    /// Whether the tube's pressure reaches the folds. Without it they work into open air.
    pub coupled: bool,
    /// Turbulence in the flow, as a share of it. 0 is none.
    pub breath: f64,
    /// How much the tension, and the lung pressure, stray from one cycle to the next.
    pub jitter: f64,
    pub shimmer: f64,
    /// Above this, in Hz, the source falls away by a further 6 dB an octave. 0 leaves it as it is.
    pub soft: f64,
}

impl Default for Larynx {
    fn default() -> Self {
        Larynx {
            lungs: 8.0,
            tension: 1.0,
            balance: 1.0,
            coupled: true,
            breath: 0.0,
            jitter: 0.0,
            shimmer: 0.0,
            soft: 0.0,
        }
    }
}

/// Where the two masses of one fold are, and how fast they move. Positive is apart.
#[derive(Clone, Copy, Default)]
struct Fold {
    at: [f64; 2],
    speed: [f64; 2],
}

impl Fold {
    /// Moves on by `dt` under the air's and the other fold's forces.
    fn advance(&mut self, tension: f64, force: [f64; 2], dt: f64) {
        let link = BETWEEN * tension * (self.at[0] - self.at[1]);
        for (i, link) in [link, -link].into_iter().enumerate() {
            let (mass, spring) = (MASS[i] / tension, SPRING[i] * tension);
            let drag = 2.0 * DAMPING[i] * (spring * mass).sqrt();
            let pull = force[i] - drag * self.speed[i] - spring * self.at[i] - link;
            self.speed[i] += dt * pull / mass;
        }
        for (at, speed) in self.at.iter_mut().zip(self.speed) {
            *at += dt * speed;
        }
    }
}

/// The flow through a gap of `gap` cm² into a tube that answers with `z` of pressure for each
/// unit of flow, when `drop` is the pressure across the gap before any flows. Bernoulli's law and
/// the tube's answer make a quadratic.
fn flow(drop: f64, gap: f64, z: f64) -> f64 {
    if gap <= 0.0 {
        return 0.0;
    }
    let speed = gap * gap / AIR * ((z * z + 2.0 * AIR * drop.abs() / (gap * gap)).sqrt() - z);
    speed.copysign(drop)
}

pub struct Folds {
    pub larynx: Larynx,
    folds: [Fold; 2],
    tube: Tube,
    walls: Walls,
    /// The last sample's flow through the lips.
    lips: f64,
    /// Pressure from the lungs as it is now: it comes on over a few milliseconds.
    lungs: f64,
    /// Area of the tube where it meets the folds, in cm².
    entrance: f64,
    dt: f64,
    /// The last sample's glottal flow, in cm³/s, and narrowest gap, in cm².
    pub flow: f64,
    /// The change in that flow, softened: what a mouth other than this tube would be given.
    pub source: f64,
    /// How this cycle strays in tension and in lung pressure.
    stray: [f64; 2],
    seed: u64,
    /// What the softening holds, for the source and for the lips.
    held: [f64; 2],
    pub gap: f64,
}

impl Folds {
    /// A tube `length` cm long shaped by `areas`, with folds at rest under it.
    pub fn new(sample_rate: f64, areas: &[f64; PLACES], length: f64) -> Self {
        let mut tube = Tube::default();
        tube.shape(areas, Tube::sections(length, sample_rate));
        Folds {
            larynx: Larynx::default(),
            folds: [Fold::default(); 2],
            tube,
            walls: Walls::new(sample_rate),
            lips: 0.0,
            lungs: 0.0,
            entrance: areas[0],
            dt: 1.0 / (sample_rate * STEPS as f64),
            flow: 0.0,
            source: 0.0,
            stray: [0.0; 2],
            seed: 0x9e37_79b9_7f4a_7c15,
            held: [0.0; 2],
            gap: REST,
        }
    }

    /// A number around 0 with a spread of 1, near enough normal.
    fn chance(&mut self) -> f64 {
        (0..3)
            .map(|_| {
                self.seed ^= self.seed << 13;
                self.seed ^= self.seed >> 7;
                self.seed ^= self.seed << 17;
                (self.seed >> 11) as f64 / (1_u64 << 53) as f64 * 2.0 - 1.0
            })
            .sum()
    }

    /// Nudges one lower mass, to start folds that would otherwise sit at rest.
    pub fn pluck(&mut self) {
        self.folds[0].at[0] += 0.01;
    }

    /// One sample: gives the pressure that leaves the lips.
    pub fn advance(&mut self) -> f64 {
        let Larynx {
            lungs,
            tension,
            balance,
            coupled,
            breath,
            jitter,
            shimmer,
            soft,
        } = self.larynx;
        self.lungs += (lungs * CM_WATER - self.lungs) * (self.dt * STEPS as f64 / 0.005).min(1.0);
        let z = AIR * crate::tube::SOUND / self.entrance;
        let noise = if breath > 0.0 {
            breath * self.chance()
        } else {
            0.0
        };
        let tension = tension * (1.0 + jitter * self.stray[0]);
        let swing = self.folds[0].speed[0];
        let lungs = self.lungs * (1.0 + shimmer * self.stray[1]);
        let (folds, dt) = (&mut self.folds, self.dt);
        let (mut through, mut narrowest) = (0.0, 0.0);
        let out = self.tube.advance_with(|back| {
            // The wave coming down meets the folds. `going` is the one that leaves them.
            let mut going = back;
            for _ in 0..STEPS {
                let area: [f64; 2] =
                    std::array::from_fn(|i| REST + LONG * (folds[0].at[i] + folds[1].at[i]));
                let gap = area[0].min(area[1]).max(0.0);
                let drop = lungs - if coupled { 2.0 * back } else { 0.0 };
                let u = flow(drop, gap, if coupled { z } else { 0.0 });
                // Turbulence rides on the flow, and there is none without it.
                let u = u * (1.0 + noise);
                going = back + z * u;
                let above = if coupled { going + back } else { 0.0 };
                // The jet leaves the folds at the narrower mass, so only below that does the
                // moving air lower the pressure.
                let lower = if area[0] <= 0.0 {
                    lungs
                } else if area[0] < area[1] {
                    above
                } else {
                    lungs - (lungs - above) * (gap / area[0]).powi(2)
                };
                // Folds that meet push each other apart, three times as hard as their springs.
                let press: [f64; 2] = std::array::from_fn(|i| {
                    let overlap = (-area[i]).max(0.0) / (2.0 * LONG);
                    3.0 * SPRING[i] * overlap
                });
                let air = [lower, above];
                let force: [f64; 2] =
                    std::array::from_fn(|i| LONG * THICK[i] * air[i] + tension * press[i]);
                folds[0].advance(tension, force, dt);
                folds[1].advance(tension * balance, force, dt);
                (through, narrowest) = (u, gap);
            }
            going
        });
        // A new cycle starts where the first fold turns from parting to closing.
        if swing > 0.0 && self.folds[0].speed[0] <= 0.0 && (jitter > 0.0 || shimmer > 0.0) {
            self.stray = [self.chance(), self.chance()];
        }
        let step = through - self.flow;
        (self.flow, self.gap) = (through, narrowest);
        // The folds push a flow into the tube, so the sound is the change in what leaves.
        let change = out - self.lips;
        self.lips = out;
        let take = if soft > 0.0 {
            1.0 - (-std::f64::consts::TAU * soft * self.dt * STEPS as f64).exp()
        } else {
            1.0
        };
        self.held[0] += take * (step - self.held[0]);
        self.held[1] += take * (change - self.held[1]);
        self.source = self.held[0];
        self.walls.advance(self.held[1])
    }
}
