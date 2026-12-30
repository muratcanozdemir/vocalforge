//! A two-pole filter with low-pass, band-pass and high-pass outputs, which can ring like a drum.

use std::f64::consts::PI;

#[derive(Clone, Copy, Default)]
pub struct Svf {
    one: f64,
    two: f64,
}

#[derive(Clone, Copy)]
pub struct Outputs {
    pub low: f64,
    pub band: f64,
    pub high: f64,
}

impl Svf {
    // ANCHOR: svf
    /// `q` sets how sharp the resonance is, and so how long it rings: about q ÷ (π·hz) seconds
    /// for the level to fall to a third.
    pub fn advance(&mut self, input: f64, hz: f64, q: f64, sample_rate: f64) -> Outputs {
        let g = (PI * hz.min(0.45 * sample_rate) / sample_rate).tan();
        let k = 1.0 / q;
        let high = (input - (k + g) * self.one - self.two) / (1.0 + g * (g + k));
        let band = g * high + self.one;
        self.one = g * high + band;
        let low = g * band + self.two;
        self.two = g * band + low;
        Outputs { low, band, high }
    }
    // ANCHOR_END: svf
}
