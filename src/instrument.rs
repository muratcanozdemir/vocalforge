//! What can be played: keys, numbered controls and a stream of samples.

pub trait Instrument {
    /// `velocity` is above 0 and at most 1.
    fn note_on(&mut self, _note: u8, _velocity: f64) {}
    fn note_off(&mut self, _note: u8) {}
    /// Controls are numbered as they are declared. Unknown numbers and non-numbers are ignored.
    fn set(&mut self, control: usize, value: f64);
    /// The next sample, before [`crate::output::limit`].
    fn advance(&mut self) -> f64;
}

/// The frequency of a MIDI note number, with A4 (69) at 440 Hz.
pub fn frequency(note: u8) -> f64 {
    440.0 * 2.0_f64.powf((f64::from(note) - 69.0) / 12.0)
}

/// The value of each control, held inside its range.
#[derive(Clone, Copy)]
pub struct Controls<const N: usize> {
    ranges: [(f64, f64); N],
    values: [f64; N],
}

impl<const N: usize> Controls<N> {
    /// Each control is (lowest, highest, starting value).
    pub fn new(controls: [(f64, f64, f64); N]) -> Self {
        Controls {
            ranges: controls.map(|(low, high, _)| (low, high)),
            values: controls.map(|(_, _, start)| start),
        }
    }

    pub fn set(&mut self, control: usize, value: f64) {
        if let (Some(&(low, high)), true) = (self.ranges.get(control), value.is_finite()) {
            self.values[control] = value.clamp(low, high);
        }
    }

    pub fn get(&self, control: usize) -> f64 {
        self.values[control]
    }
}
