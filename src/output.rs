//! The last step before the loudspeaker.

/// Keeps a sample inside ±1, and turns anything that is not a number into silence.
///
/// It is linear up to 0.8 and bends smoothly above that.
pub fn limit(x: f64) -> f64 {
    const KNEE: f64 = 0.8;
    if !x.is_finite() {
        return 0.0;
    }
    if x.abs() <= KNEE {
        return x;
    }
    let over = (x.abs() - KNEE) / (1.0 - KNEE);
    x.signum() * (KNEE + (1.0 - KNEE) * over.tanh())
}
