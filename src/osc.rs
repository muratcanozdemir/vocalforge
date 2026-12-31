//! Rounding off jumps, so that they do not alias.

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
// ANCHOR_END: blep
