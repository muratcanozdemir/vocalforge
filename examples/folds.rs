//! Measures the self-oscillating folds, and with a directory as argument writes them as WAV files.

use vocalforge::folds::{Folds, Larynx};
use vocalforge::tube::{PLACES, SHAPES};

const RATE: f64 = 48_000.0;
/// A uniform tube, and the same with a narrow part next to the folds (the epilarynx).
const UNIFORM: [f64; PLACES] = [3.0; PLACES];
const NARROW: [f64; PLACES] = [0.5, 3.0, 3.0, 3.0, 3.0, 3.0, 3.0, 3.0];

struct Heard {
    hz: f64,
    open: f64,
    /// Mean change from one cycle to the next, of the period and of the flow's peak.
    jitter: f64,
    shimmer: f64,
    peak: f64,
}

/// Lets the folds settle, then listens for a second.
fn listen(larynx: Larynx, areas: &[f64; PLACES], rate: f64) -> Heard {
    let mut folds = Folds::new(rate, areas, 17.5);
    folds.larynx = larynx;
    for i in 0..rate as usize / 2 {
        // In open air the folds do not start from rest by themselves.
        if !larynx.coupled && i == rate as usize / 20 {
            folds.pluck();
        }
        folds.advance();
    }
    let (flow, gap): (Vec<f64>, Vec<f64>) = (0..rate as usize)
        .map(|_| {
            folds.advance();
            (folds.flow, folds.gap)
        })
        .unzip();
    let top = flow.iter().copied().fold(0.0, f64::max);
    let mean = flow.iter().sum::<f64>() / flow.len() as f64;
    let open = gap.iter().filter(|&&g| g > 0.0).count() as f64 / gap.len() as f64;
    // A cycle starts where the flow rises through its mean, having been well below it since.
    let (mut starts, mut peaks, mut ready, mut peak) = (Vec::new(), Vec::new(), false, 0.0_f64);
    for i in 1..flow.len() {
        ready |= flow[i] < 0.5 * mean;
        peak = peak.max(flow[i]);
        if ready && flow[i - 1] < mean && flow[i] >= mean {
            starts.push(i as f64 - (flow[i] - mean) / (flow[i] - flow[i - 1]));
            peaks.push(peak);
            (ready, peak) = (false, 0.0);
        }
    }
    let change = |v: &[f64]| {
        let mean = v.iter().sum::<f64>() / v.len() as f64;
        v.windows(2).map(|w| (w[1] - w[0]).abs()).sum::<f64>() / (v.len() - 1) as f64 / mean
    };
    if starts.len() < 5 || top < 10.0 {
        return Heard {
            hz: 0.0,
            open,
            jitter: 0.0,
            shimmer: 0.0,
            peak: top,
        };
    }
    let periods: Vec<f64> = starts.windows(2).map(|w| w[1] - w[0]).collect();
    Heard {
        hz: rate * periods.len() as f64 / (starts[starts.len() - 1] - starts[0]),
        open,
        jitter: change(&periods),
        shimmer: change(&peaks[1..]),
        peak: top,
    }
}

fn row(label: &str, larynx: Larynx, areas: &[f64; PLACES], rate: f64) {
    let h = listen(larynx, areas, rate);
    println!(
        "{label:<28} {:7.1} Hz  open {:.3}  jitter {:6.2}%  shimmer {:6.2}%  peak {:5.0} cm3/s",
        h.hz,
        h.open,
        100.0 * h.jitter,
        100.0 * h.shimmer,
        h.peak
    );
}

fn wav(path: &std::path::Path, samples: &[f64]) -> std::io::Result<()> {
    let top = samples.iter().fold(1e-9_f64, |m, s| m.max(s.abs()));
    let data = 2 * samples.len() as u32;
    let mut out = [b"RIFF".as_slice(), &(36 + data).to_le_bytes(), b"WAVEfmt "].concat();
    for part in [
        16u32,
        0x0001_0001,
        RATE as u32,
        2 * RATE as u32,
        0x0010_0002,
    ] {
        out.extend(part.to_le_bytes());
    }
    out.extend(b"data");
    out.extend(data.to_le_bytes());
    for s in samples {
        out.extend(((0.7 * s / top * 32767.0) as i16).to_le_bytes());
    }
    std::fs::write(path, out)
}

/// `seconds` of singing, the larynx set anew at each sample from the time, 0 to 1.
fn take(areas: &[f64; PLACES], seconds: f64, set: impl Fn(f64) -> Larynx) -> Vec<f64> {
    let mut folds = Folds::new(RATE, areas, 17.5);
    let n = (seconds * RATE) as usize;
    (0..n)
        .map(|i| {
            folds.larynx = set(i as f64 / n as f64);
            folds.advance()
        })
        .collect()
}

fn main() -> std::io::Result<()> {
    let base = Larynx::default();
    let ah = SHAPES[2];
    println!("1. tension (ah, 8 cm)");
    for tension in [0.6, 0.8, 1.0, 1.25, 1.5, 2.0, 2.5, 3.0, 4.0] {
        row(
            &format!("  tension {tension}"),
            Larynx { tension, ..base },
            &ah,
            RATE,
        );
    }
    println!("1. lungs (ah, tension 1)");
    for lungs in [1.0, 2.0, 3.0, 4.0, 6.0, 8.0, 10.0, 12.0, 16.0] {
        row(
            &format!("  lungs {lungs}"),
            Larynx { lungs, ..base },
            &ah,
            RATE,
        );
    }
    println!("2. balance (ah)");
    for balance in [1.0, 0.9, 0.8, 0.7, 0.65, 0.6, 0.55, 0.5, 0.45, 0.4] {
        for lungs in [8.0, 16.0] {
            let larynx = Larynx {
                balance,
                lungs,
                ..base
            };
            row(
                &format!("  balance {balance} lungs {lungs}"),
                larynx,
                &ah,
                RATE,
            );
        }
    }
    println!("3. tube (tension 1 and 3; coupled, then not)");
    let shapes = ["ee", "eh", "ah", "aw", "oo", "uniform", "narrow"];
    let areas = [
        SHAPES[0], SHAPES[1], SHAPES[2], SHAPES[3], SHAPES[4], UNIFORM, NARROW,
    ];
    for coupled in [true, false] {
        for tension in [1.0, 3.0] {
            for (name, a) in shapes.iter().zip(areas) {
                let larynx = Larynx {
                    coupled,
                    tension,
                    ..base
                };
                row(
                    &format!("  {name} q{tension} coupled {coupled}"),
                    larynx,
                    &a,
                    RATE,
                );
            }
        }
    }
    println!("onset pressure, cm of water");
    for (name, a) in shapes.iter().zip(areas) {
        let onset = (10..80)
            .map(|i| f64::from(i) * 0.1)
            .find(|&lungs| listen(Larynx { lungs, ..base }, &a, RATE).hz > 0.0);
        println!("  {name:<8} {onset:?}");
    }
    println!("step size check (96 kHz)");
    for tension in [1.0, 2.0, 4.0] {
        row(
            &format!("  tension {tension}"),
            Larynx { tension, ..base },
            &UNIFORM,
            RATE,
        );
        row(
            &format!("  tension {tension} at 96k"),
            Larynx { tension, ..base },
            &UNIFORM,
            96_000.0,
        );
    }

    if let Some(dir) = std::env::args().nth(1) {
        let dir = std::path::PathBuf::from(dir);
        std::fs::create_dir_all(&dir)?;
        wav(
            &dir.join("1-glide.wav"),
            &take(&ah, 4.0, |t| Larynx {
                tension: 0.7 * (3.0_f64 / 0.7).powf(t),
                ..base
            }),
        )?;
        wav(
            &dir.join("2-unequal.wav"),
            &take(&ah, 6.0, |t| Larynx {
                balance: 1.0 - 0.6 * ((t - 0.2) / 0.6).clamp(0.0, 1.0),
                lungs: 12.0,
                ..base
            }),
        )?;
        let shaped: Vec<f64> = areas[..5]
            .iter()
            .flat_map(|a| take(a, 0.8, |_| base))
            .collect();
        wav(&dir.join("3-vowels.wav"), &shaped)?;
    }
    Ok(())
}
