use vocalforge::folds::{Folds, Larynx};
use vocalforge::tube::{PLACES, SHAPES};

const RATE: f64 = 48_000.0;

/// How often a second the flow rises through its mean, once the folds have settled.
fn pitch(larynx: Larynx, areas: &[f64; PLACES]) -> f64 {
    let mut folds = Folds::new(RATE, areas, 17.5);
    folds.larynx = larynx;
    for i in 0..24_000 {
        // Some shapes, and open air, do not start the folds from rest.
        if i == 2400 {
            folds.pluck();
        }
        folds.advance();
    }
    let flow: Vec<f64> = (0..48_000)
        .map(|_| {
            folds.advance();
            folds.flow
        })
        .collect();
    let mean = flow.iter().sum::<f64>() / flow.len() as f64;
    let (mut count, mut ready) = (0, false);
    for &f in &flow {
        ready |= f < 0.5 * mean;
        if ready && f >= mean {
            (count, ready) = (count + 1, false);
        }
    }
    f64::from(count)
}

#[test]
fn the_pitch_follows_the_tension_and_a_little_the_lungs() {
    let base = Larynx::default();
    let at = |tension, lungs| {
        pitch(
            Larynx {
                tension,
                lungs,
                ..base
            },
            &SHAPES[2],
        )
    };
    let octave = at(2.0, 8.0) / at(1.0, 8.0);
    assert!((1.7..2.3).contains(&octave), "{octave}");
    let pushed = at(1.0, 12.0) / at(1.0, 6.0);
    assert!((1.01..1.2).contains(&pushed), "{pushed}");
}

#[test]
fn the_tube_changes_how_the_folds_move_only_when_it_reaches_them() {
    for coupled in [true, false] {
        let larynx = Larynx {
            coupled,
            ..Larynx::default()
        };
        let [ah, oo] = [SHAPES[2], SHAPES[4]].map(|a| pitch(larynx, &a));
        assert!(ah > 100.0 && oo > 100.0, "{ah} {oo}");
        let apart = (ah / oo - 1.0).abs();
        assert_eq!(apart > 0.02, coupled, "{coupled}: {ah} {oo}");
    }
}
