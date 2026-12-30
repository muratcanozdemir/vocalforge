//! Looks for irregular vibration of unequal folds, and whether it survives a shorter step.

use vocalforge::folds::{Folds, Larynx};
use vocalforge::tube::{PLACES, SHAPES};

/// Frequency and depth of the swing of the gap, and how well the flow repeats.
fn probe(l: Larynx, a: &[f64; PLACES], rate: f64, pluck: bool) -> (f64, f64, f64, f64) {
    let mut f = Folds::new(rate, a, 17.5);
    f.larynx = l;
    for i in 0..rate as usize {
        if pluck && i == (0.05 * rate) as usize {
            f.pluck();
        }
        f.advance();
    }
    let n = rate as usize;
    let (mut x, mut g) = (vec![0.0; n], vec![0.0; n]);
    for i in 0..n {
        f.advance();
        x[i] = f.flow;
        g[i] = f.gap;
    }
    let mean = x.iter().sum::<f64>() / n as f64;
    for v in &mut x {
        *v -= mean;
    }
    let swing = g.iter().copied().fold(0.0, f64::max) - g.iter().copied().fold(9.0, f64::min);
    let w = (0.4 * rate) as usize;
    let like = |lag: usize| {
        let (mut ab, mut aa, mut bb) = (0.0, 0.0, 0.0);
        for i in 0..w {
            let (p, q) = (x[i], x[i + lag]);
            ab += p * q;
            aa += p * p;
            bb += q * q;
        }
        ab / (aa * bb).sqrt().max(1e-30)
    };
    let lags: Vec<f64> = (0..(0.1 * rate) as usize).map(like).collect();
    let first_dip = (1..lags.len()).find(|&k| lags[k] < 0.0).unwrap_or(1);
    let best = lags[first_dip..].iter().copied().fold(-1.0, f64::max);
    // The shortest lag nearly as good as the best is the period.
    let t = (first_dip..lags.len() - 1)
        .find(|&k| lags[k] > best - 0.005 && lags[k] >= lags[k - 1] && lags[k] >= lags[k + 1])
        .unwrap_or(0);
    // And the first strong peak at all, which is the shorter cycle under a period-doubled one.
    let short = (first_dip..lags.len() - 1)
        .find(|&k| lags[k] > 0.4 && lags[k] >= lags[k - 1] && lags[k] >= lags[k + 1])
        .unwrap_or(0);
    (
        swing,
        rate / t.max(1) as f64,
        best,
        rate / short.max(1) as f64,
    )
}

fn main() {
    let ah = SHAPES[2];
    let base = Larynx::default();
    println!("irregular-looking points as the step shrinks: Hz long/short, repeat");
    for (lungs, b) in [
        (16.0, 0.45),
        (16.0, 0.55),
        (20.0, 0.44),
        (20.0, 0.52),
        (24.0, 0.45),
        (24.0, 0.42),
    ] {
        print!("p{lungs} b{b}:");
        for rate in [48_000.0, 96_000.0, 192_000.0] {
            // The tube has at most 128 sections, enough for 17.5 cm up to 256 kHz.
            let (_, hz, r, short) = probe(
                Larynx {
                    balance: b,
                    lungs,
                    ..base
                },
                &ah,
                rate,
                true,
            );
            print!("  {hz:.1}/{short:.1} {r:.3}");
        }
        println!();
    }
    for coupled in [false, true] {
        let (mut all, mut rough) = (0, Vec::new());
        for lungs in [8.0, 12.0, 16.0, 20.0, 24.0, 32.0] {
            for i in 0..=30 {
                let b = 0.4 + 0.01 * f64::from(i);
                let l = Larynx {
                    balance: b,
                    lungs,
                    coupled,
                    ..base
                };
                let (_, _, r, _) = probe(l, &ah, 96_000.0, true);
                all += 1;
                if r < 0.9 {
                    rough.push(format!("p{lungs}/b{b:.2}={r:.2}"));
                }
            }
        }
        println!(
            "coupled {coupled}: {} of {all} do not repeat (r < 0.9): {rough:?}",
            rough.len()
        );
    }
}
