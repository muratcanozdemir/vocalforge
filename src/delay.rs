//! A delay line: a ring of past samples that can be read between two of them.

pub struct Delay {
    ring: Vec<f64>,
    at: usize,
}

impl Delay {
    /// Holds up to `length` samples of the past. This is the only allocation.
    pub fn new(length: usize) -> Self {
        Delay {
            ring: vec![0.0; length + 2],
            at: 0,
        }
    }

    pub fn push(&mut self, sample: f64) {
        self.at = (self.at + 1) % self.ring.len();
        self.ring[self.at] = sample;
    }

    // ANCHOR: read
    /// The signal `delay` samples before the last one pushed, joining neighbours by a straight line.
    pub fn read(&self, delay: f64) -> f64 {
        let length = self.ring.len();
        let delay = delay.clamp(0.0, (length - 2) as f64);
        let (whole, part) = (delay as usize, delay.fract());
        let newer = self.ring[(self.at + length - whole) % length];
        let older = self.ring[(self.at + length - whole - 1) % length];
        newer + part * (older - newer)
    }
    // ANCHOR_END: read
}
