//! Saw and square waves without the worst of their aliasing.

// ANCHOR: blep
/// What to subtract around a jump so that it is no longer instantaneous ("PolyBLEP").
///
/// An ideal jump has harmonics without end, and those above half the sample rate fold back as
/// wrong notes. Rounding the one sample on each side of the jump removes most of them.
/// `phase` runs from 0 to 1, with the jump at 0, and moves by `step` each sample.
pub(crate) fn blep(phase: f64, step: f64) -> f64 {
    if phase < step {
        let t = phase / step;
        -(1.0 - t) * (1.0 - t)
    } else if phase > 1.0 - step {
        let t = (phase - 1.0) / step;
        (1.0 + t) * (1.0 + t)
    } else {
        0.0
    }
}

/// A saw wave from −1 to 1.
pub fn saw(phase: f64, step: f64) -> f64 {
    2.0 * phase - 1.0 - blep(phase, step)
}

/// A square wave of ±1: two saws' worth of jumps, up at 0 and down at one half.
pub fn square(phase: f64, step: f64) -> f64 {
    let naive = if phase < 0.5 { 1.0 } else { -1.0 };
    naive + blep(phase, step) - blep((phase + 0.5).fract(), step)
}
// ANCHOR_END: blep

/// A wave that is 1 for the first `width` of each cycle and −1 for the rest, less its average.
pub fn pulse(phase: f64, step: f64, width: f64) -> f64 {
    let naive = if phase < width { 1.0 } else { -1.0 };
    let edges = blep(phase, step) - blep((phase + 1.0 - width).fract(), step);
    naive + edges - (2.0 * width - 1.0)
}
