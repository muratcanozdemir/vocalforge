//! The vocal tract as a tube in short sections, after Kelly and Lochbaum (1962). From SignalForge.

/// The speed of sound in warm, moist air, in cm a second.
pub const SOUND: f64 = 35_000.0;
/// Widths are set at this many places, from the folds to the lips. Controls 0 to 7 are their
/// areas in cm².
pub const PLACES: usize = 8;

/// Areas that give roughly each vowel, in the order "ee", "eh", "ah", "aw", "oo", fitted to the
/// resonances in SignalForge's vowel table. None is measured from anybody's throat.
pub const SHAPES: [[f64; PLACES]; 5] = [
    [1.1, 2.3, 8.0, 5.2, 1.3, 0.5, 0.5, 3.7],
    [1.2, 1.9, 4.6, 5.5, 3.1, 2.5, 4.2, 4.8],
    [1.8, 0.5, 0.3, 1.7, 4.0, 7.8, 7.4, 5.4],
    [2.0, 0.3, 0.3, 0.9, 2.3, 7.2, 4.0, 1.0],
    [4.5, 2.1, 6.9, 1.0, 0.4, 2.5, 6.0, 0.4],
];

/// The soft walls of a real throat soak up more and more of the sound above about 3 kHz.
#[derive(Clone, Copy)]
pub struct Walls {
    soft: f64,
    take: f64,
}

impl Walls {
    pub fn new(sample_rate: f64) -> Self {
        Walls {
            soft: 0.0,
            take: 1.0 - (-std::f64::consts::TAU * 3000.0 / sample_rate).exp(),
        }
    }

    pub fn advance(&mut self, input: f64) -> f64 {
        self.soft += self.take * (input - self.soft);
        self.soft
    }
}

/// Room for the longest tube at the highest sample rate.
const MOST: usize = 128;
/// What is left of a wave after a section.
const KEPT: f64 = 0.999;
/// How much the folds and the lips turn back.
const FOLDS: f64 = 0.97;
const LIPS: f64 = 0.9;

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
}

impl Tube {
    /// `length` in cm. The sections cannot be cut: the length is rounded to a whole number.
    pub fn sections(length: f64, sample_rate: f64) -> usize {
        ((length * sample_rate / SOUND).round() as usize).clamp(2, MOST)
    }

    /// Shapes the tube from areas at places spaced evenly from the folds to the lips.
    pub fn shape(&mut self, areas: &[f64; PLACES], sections: usize) {
        self.sections = sections.clamp(2, MOST);
        let area = |i: usize| {
            let at = i as f64 / (self.sections - 1) as f64 * (PLACES - 1) as f64;
            let below = (at as usize).min(PLACES - 2);
            areas[below] + (at - below as f64) * (areas[below + 1] - areas[below])
        };
        for i in 0..self.sections - 1 {
            let (here, next) = (area(i), area(i + 1));
            self.turned[i] = (here - next) / (here + next);
        }
    }

    /// Takes what the folds push in and gives what leaves the lips, one sample on.
    pub fn advance(&mut self, input: f64) -> f64 {
        self.advance_with(|back| input + FOLDS * back)
    }

    /// The same with the folds' end left to the caller, who is given the wave arriving there and
    /// gives the one that leaves.
    pub fn advance_with(&mut self, folds: impl FnOnce(f64) -> f64) -> f64 {
        let n = self.sections;
        let arriving = self.out[n - 1];
        // The open end turns the low frequencies back, upside down, and lets the high ones out.
        let returned = -LIPS * 0.5 * (arriving + self.last);
        self.last = arriving;
        // At the nearly closed end the returning wave joins what the folds push in.
        let mut going = folds(self.back[0]);
        for i in 0..n - 1 {
            // At each junction some of both waves turns round and the rest goes through.
            let turn = self.turned[i] * (self.out[i] - self.back[i + 1]);
            let onward = self.out[i] + turn;
            self.back[i] = KEPT * (self.back[i + 1] + turn);
            self.out[i] = going;
            going = KEPT * onward;
        }
        self.out[n - 1] = going;
        self.back[n - 1] = returned;
        // The flow through the lips: what arrives, less what goes back. Fed the change in the
        // folds' flow, this is the sound. Fed the flow itself, its change is.
        arriving - returned
    }
}
// ANCHOR_END: tube

impl Default for Tube {
    fn default() -> Self {
        Tube {
            sections: 2,
            out: [0.0; MOST],
            back: [0.0; MOST],
            turned: [0.0; MOST],
            last: 0.0,
        }
    }
}
