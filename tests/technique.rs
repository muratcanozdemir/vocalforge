//! Each technique must do what the book says it does.
// The singers are numbered throughout, as the takes are asked for by number.
#![allow(clippy::needless_range_loop)]

use std::f64::consts::TAU;

use vocalforge::fft::fft;
use vocalforge::glide::Shape;
use vocalforge::glide::resonances;
use vocalforge::instrument::{Instrument, frequency};
use vocalforge::tract::{Tube, VIBRATO};
use vocalforge::voice::Life;

#[path = "../examples/shared/singers.rs"]
#[allow(dead_code)]
mod singers;
use singers::SINGERS;
#[path = "../examples/shared/music.rs"]
#[allow(dead_code)]
mod music;
#[path = "../examples/shared/technique.rs"]
mod technique;
use technique::{
    AFTER, BEAT_T, CHORDS, CLIMB, DRONE, HIGH, HISS, NOTE, OVERTONES, PEAK, SHUT, STEP, TAKES,
    WHISTLED, exercise, leaned, modified, pure, ringing, take,
};

const RATE: f64 = 48_000.0;

fn which(name: &str) -> usize {
    TAKES.iter().position(|t| t.name == name).unwrap()
}

fn part(sound: &[f64], from: f64, to: f64) -> &[f64] {
    &sound[(from * RATE) as usize..((to * RATE) as usize).min(sound.len())]
}

fn rms(sound: &[f64]) -> f64 {
    (sound.iter().map(|s| s * s).sum::<f64>() / sound.len() as f64).sqrt()
}

/// The power between two frequencies, in dB.
fn band(sound: &[f64], low: f64, high: f64) -> f64 {
    let n = sound.len().next_power_of_two() / 2;
    let mut re: Vec<f64> = (0..n)
        .map(|i| sound[i] * (0.5 - 0.5 * (TAU * i as f64 / n as f64).cos()))
        .collect();
    let mut im = vec![0.0; n];
    fft(&mut re, &mut im);
    let bin = |hz: f64| (hz / RATE * n as f64) as usize;
    let sum: f64 = (bin(low)..bin(high))
        .map(|k| re[k] * re[k] + im[k] * im[k])
        .sum();
    10.0 * sum.log10()
}

/// The pitch of a stretch of sound near `hz`, from how it matches itself shifted.
fn pitch(sound: &[f64], hz: f64) -> f64 {
    let (low, high) = ((RATE / (hz * 1.1)) as usize, (RATE / (hz * 0.9)) as usize);
    let off = |lag: usize| -> f64 {
        sound
            .windows(lag + 1)
            .map(|w| (w[0] - w[lag]).powi(2))
            .sum::<f64>()
            / (sound.len() - lag) as f64
    };
    let best = (low..=high)
        .min_by(|&a, &b| off(a).total_cmp(&off(b)))
        .unwrap();
    let (a, b, c) = (off(best - 1), off(best), off(best + 1));
    RATE / (best as f64 + 0.5 * (a - c) / (a - 2.0 * b + c))
}

#[test]
fn every_take_sounds_and_stays_inside_full_scale() {
    for (which, t) in TAKES.iter().enumerate() {
        let name = t.name;
        for &singer in t.who {
            for version in 0..t.versions.len() {
                let sound = take(which, version, singer);
                let peak = sound.iter().fold(0.0_f64, |m, s| m.max(s.abs()));
                assert!(peak > 0.02 && peak <= 1.0, "{name} {version}: {peak}");
                assert!(rms(part(&sound, sound.len() as f64 / RATE - 0.05, 99.0)) < 0.02);
            }
        }
    }
}

#[test]
fn breathy_is_noisier_and_loud_is_brighter() {
    for who in 0..5 {
        let [clear, breathy, soft, loud] =
            [0, 1, 2, 3].map(|v| take(which("tone"), v, who)[48_000..48_000 * 2].to_vec());
        // Noise is what sounds between the harmonics.
        let f0 = frequency(SINGERS[who].1);
        let noise = |s: &[f64]| {
            let power = |from: f64, to: f64| -> f64 {
                (1..20)
                    .map(|k| f64::from(k) * f0)
                    .map(|hz| 10f64.powf(band(s, hz + from * f0, hz + to * f0) / 10.0))
                    .sum()
            };
            10.0 * (power(0.35, 0.65) / power(-0.15, 0.15)).log10()
        };
        let (n, b) = (noise(&clear), noise(&breathy));
        assert!(b > n + 8.0, "{who}: {n} {b}");
        assert!(rms(&loud) > 1.5 * rms(&soft), "{who}");
        let bright = |s: &[f64]| band(s, 2000.0, 5000.0) - band(s, 50.0, 1500.0);
        assert!(bright(&loud) > bright(&soft) + 3.0, "{who}");
    }
}

#[test]
fn onsets_differ_in_how_they_begin() {
    for who in 0..5 {
        let [balanced, breathy, hard] = [0, 1, 2].map(|v| take(which("onset"), v, who));
        // Loudness of the first twentieth of a second beside that of the held note.
        let start = |s: &[f64]| rms(part(s, 0.01, 0.06)) / rms(part(s, 0.6, 0.85));
        assert!(start(&hard) > 1.6 * start(&balanced), "{who}");
        assert!(start(&breathy) < start(&balanced), "{who}");
    }
}

#[test]
fn staccato_leaves_gaps_and_legato_does_not() {
    for who in 0..5 {
        let [legato, staccato, slide] = [0, 1, 2].map(|v| take(which("join"), v, who));
        let quietest = |s: &[f64]| {
            (10..330)
                .map(|i| rms(part(s, f64::from(i) * 0.01, f64::from(i) * 0.01 + 0.03)))
                .fold(f64::MAX, f64::min)
        };
        assert!(quietest(&legato) > 5.0 * quietest(&staccato), "{who}");
        // Just after the second note begins, the slide has not got there.
        let root = frequency(SINGERS[who].1 - 7);
        let soon = |s: &[f64]| 1200.0 * (pitch(part(s, 0.53, 0.58), root * 1.06) / root).log2();
        assert!(soon(&legato) > soon(&slide) + 30.0, "{who}");
    }
}

#[test]
fn the_modified_vowel_keeps_its_resonance_above_the_note() {
    let length = SINGERS[1].2;
    let shapes = modified(1);
    for (note, shape) in CLIMB.into_iter().zip(shapes) {
        assert!(resonances(&shape, length)[0] >= frequency(note), "{note}");
    }
    // Unmodified, the top of the climb is far above it, and weaker for that.
    let held = resonances(&singers::VOWEL_SHAPES[1][1], length)[0];
    assert!(frequency(CLIMB[4]) > 1.5 * held, "{held}");
    let [fixed, moved] = [0, 1].map(|v| take(which("modify"), v, 1));
    assert!(rms(part(&moved, 4.6, 5.3)) > 1.4 * rms(part(&fixed, 4.6, 5.3)));
}

#[test]
fn the_ring_keeps_the_vowel_and_lifts_the_top() {
    // What each singer's shape gains, in dB: little for the soprano, whose harmonics at F5 lie too
    // far apart to gather.
    for (who, gain) in [1.0, 7.0, 9.0, 4.5, 9.0].into_iter().enumerate() {
        let (_, _, length, shape) = SINGERS[who];
        let (rung, longer, nose) = ringing(who);
        let found = peaks(&rung, length + longer, nose);
        for want in &resonances(&shape, length)[..2] {
            let near = found.iter().any(|f| (f / want - 1.0).abs() < 0.05);
            assert!(near, "{who}: nothing near {want} in {found:?}");
        }
        let [without, with] = [0, 1].map(|v| take(which("ring"), v, who));
        let share = |s: &[f64]| band(s, 2400.0, 3600.0) - band(s, 50.0, 12_000.0);
        let (a, b) = (
            share(part(&without, 0.5, 2.5)),
            share(part(&with, 0.5, 2.5)),
        );
        assert!(b > a + gain, "{who}: {a} {b}");
    }
}

/// The resonances of a tube with its way into the nose, which `resonances` leaves shut.
fn peaks(shape: &Shape, length: f64, nose: f64) -> Vec<f64> {
    const N: usize = 8192;
    let mut tube = Tube::default();
    tube.shape(shape, Tube::sections(length, RATE));
    tube.open_nose(nose);
    let mut re: Vec<f64> = (0..N)
        .map(|i| tube.advance(f64::from(u8::from(i == 0))))
        .collect();
    let mut im = vec![0.0; N];
    fft(&mut re, &mut im);
    let s: Vec<f64> = (0..N / 2).map(|k| re[k].hypot(im[k])).collect();
    (8..N / 2 - 1)
        .filter(|&k| s[k] > s[k - 1] && s[k] >= s[k + 1])
        .map(|k| k as f64 * RATE / N as f64)
        .collect()
}

/// A head voice has little besides its lowest harmonic.
#[test]
fn head_voice_is_duller_than_chest() {
    for who in [1, 2] {
        let f0 = frequency(SINGERS[who].1 - 5);
        let [chest, head, flip, _] = [0, 1, 2, 3].map(|v| take(which("register"), v, who));
        let above = |s: &[f64]| band(s, 3.0 * f0, 8000.0) - band(s, 0.5 * f0, 1.5 * f0);
        let first = |s: &[f64]| above(part(s, 0.1, 0.5));
        assert!(first(&chest) > first(&head) + 8.0, "{who}");
        // Flipping starts as the chest voice does and ends as the head voice does.
        assert_eq!(part(&flip, 0.0, 2.0), part(&chest, 0.0, 2.0));
    }
}

#[test]
fn leaning_mouths_ring_apart() {
    for who in [0, 1, 3, 4] {
        let length = SINGERS[who].2;
        let (a, own) = (
            resonances(&leaned(who, 0.0), length),
            resonances(&leaned(who, 0.8), length),
        );
        assert!((0..2).any(|i| (own[i] / a[i]).log2().abs() > 0.1), "{who}");
    }
}

#[test]
fn pure_chords_have_pure_intervals() {
    for (notes, root) in CHORDS {
        let tuned = notes.map(|n| frequency(n) * (pure(n, root) / 1200.0).exp2());
        assert_eq!((notes[4] + 12 - root) % 12, 0, "the bass has the root");
        for (hz, note) in tuned.iter().zip(notes) {
            // Each is a simple fraction of the root: a third of 5/4 or a fifth of 3/2.
            let octaves = (hz / tuned[4]).log2();
            let within = (octaves - octaves.floor()).exp2();
            assert!(
                [1.0, 1.25, 1.5, 2.0]
                    .iter()
                    .any(|r| (within / r - 1.0).abs() < 2e-4),
                "{note}: {within}"
            );
        }
    }
}

#[test]
fn a_bend_moves_the_pitch() {
    let mut tract = singers::singer(3, 48_000);
    tract.set(VIBRATO, 0.0);
    for life in [Life::Cycles, Life::Wander] {
        tract.liven(life, 0.0);
    }
    tract.bend(-13.7);
    tract.note_on(57, 0.8);
    let sound: Vec<f64> = (0..48_000).map(|_| tract.advance()).collect();
    let found = pitch(&sound[24_000..36_000], 220.0);
    let cents = 1200.0 * (found / 220.0).log2();
    assert!((cents + 13.7).abs() < 3.0, "{cents}");
}

#[test]
fn breathing_in_turn_leaves_no_hole() {
    let [together, turns] = [0, 1].map(|v| take(which("breathing"), v, 0));
    let quietest = |s: &[f64]| {
        (20..90)
            .map(|i| rms(part(s, f64::from(i) * 0.1, f64::from(i) * 0.1 + 0.1)))
            .fold(f64::MAX, f64::min)
    };
    assert!(quietest(&turns) > 2.5 * quietest(&together));
}

/// How much the level of a narrow band rises and falls: its spread beside its mean.
fn beating(sound: &[f64], hz: f64) -> f64 {
    let keep = (-TAU * 8.0 / RATE).exp();
    let (mut re, mut im) = (0.0, 0.0);
    // The first half second is left for the band to settle.
    let level: Vec<f64> = sound
        .iter()
        .enumerate()
        .map(|(i, x)| {
            let at = TAU * hz * i as f64 / RATE;
            re = keep * re + (1.0 - keep) * x * at.cos();
            im = keep * im + (1.0 - keep) * x * at.sin();
            f64::hypot(re, im)
        })
        .skip(24_000)
        .collect();
    let mean = level.iter().sum::<f64>() / level.len() as f64;
    let spread = level.iter().map(|l| (l - mean).powi(2)).sum::<f64>() / level.len() as f64;
    spread.sqrt() / mean
}

/// In the first chord, the bass's fifth harmonic meets the baritone's fourth, a major third up,
/// and its sixth meets the tenor's fourth, a fifth up.
#[test]
fn pure_chords_beat_less() {
    let [piano, pure] = [0, 1].map(|v| take(which("tuning"), v, 0));
    for harmonic in [5.0, 6.0] {
        let hz = harmonic * frequency(CHORDS[0].0[4]);
        let (a, b) = (
            beating(part(&piano, 0.0, 2.4), hz),
            beating(part(&pure, 0.0, 2.4), hz),
        );
        assert!(a > 3.0 * b, "{harmonic}: {a} {b}");
    }
}

/// Each note of the whistled tune is one harmonic standing well above all the others from the
/// fourth up. In the plain drone none does.
#[test]
fn the_mouth_picks_one_harmonic_out_of_the_drone() {
    let f0 = frequency(SINGERS[4].1);
    let [plain, whistled] = [0, 1].map(|v| take(which("overtone"), v, 4));
    // How far harmonic `n` is above the strongest other, in dB.
    let above = |sound: &[f64], n: u8| {
        let level = |k: u8| {
            let hz = f64::from(k) * f0;
            band(sound, hz - 0.3 * f0, hz + 0.3 * f0)
        };
        let others = (4..=24).filter(|&k| k != n).map(level);
        level(n) - others.fold(f64::MIN, f64::max)
    };
    for (i, at) in WHISTLED.into_iter().enumerate() {
        let from = DRONE + i as f64 * NOTE;
        let (n, _) = OVERTONES[at];
        let (a, b) = (
            above(part(&plain, from + 0.35, from + NOTE), n),
            above(part(&whistled, from + 0.35, from + NOTE), n),
        );
        println!("note {i} harmonic {n}: plain {a:.1} whistled {b:.1}");
        assert!(b > 8.0 && a < 3.0, "{i}: {a} {b}");
    }
}

/// Where the weight of a stretch of sound lies, in Hz.
fn middle(sound: &[f64]) -> f64 {
    let n = 4096;
    let mut re: Vec<f64> = (0..n)
        .map(|i| sound.get(i).copied().unwrap_or(0.0))
        .collect();
    let mut im = vec![0.0; n];
    fft(&mut re, &mut im);
    let power = |k: usize| re[k] * re[k] + im[k] * im[k];
    let weighted: f64 = (10..n / 3).map(|k| power(k) * k as f64).sum();
    weighted / (10..n / 3).map(power).sum::<f64>() * RATE / n as f64
}

#[test]
fn each_plosive_shuts_the_mouth_and_bursts_in_its_own_colour() {
    for who in 0..5 {
        let [p, t, k] = [0, 1, 2].map(|v| {
            let sound = take(which("stops"), v, who);
            let burst = part(&sound, SHUT, SHUT + 0.012);
            // Nothing is heard while the mouth is shut.
            assert!(
                rms(part(&sound, 0.0, SHUT - 0.005)) < 0.01 * rms(burst),
                "{who} {v}"
            );
            middle(burst)
        });
        assert!(
            p < 1200.0 && k > 1.4 * p && t > 1.4 * k,
            "{who}: {p} {k} {t}"
        );
    }
}

#[test]
fn s_is_higher_than_sh_and_f_is_faint() {
    for who in 0..5 {
        let [f, s, sh] = [0, 1, 2].map(|v| {
            let sound = take(which("hisses"), v, who);
            let noise = part(&sound, 0.04, HISS - 0.04).to_vec();
            (middle(&noise), rms(&noise))
        });
        assert!(s.0 > sh.0 + 1000.0, "{who}: {} {}", s.0, sh.0);
        assert!(
            f.1 < 0.7 * s.1 && f.1 < 0.7 * sh.1,
            "{who}: {} {} {}",
            f.1,
            s.1,
            sh.1
        );
    }
}

#[test]
fn a_ragged_ending_takes_longer_than_one_together() {
    let [together, ragged] = [0, 1].map(|v| take(which("ending"), v, 0));
    // How long the chord takes to die, from three quarters of its level to a fifth.
    let dying = |sound: &[f64]| {
        let held = rms(part(sound, 1.0, 1.6));
        let level = |i: usize| {
            let from = 1.6 + i as f64 * 0.005;
            rms(part(sound, from, from + 0.02))
        };
        let first = (0..).find(|&i| level(i) < 0.75 * held).unwrap();
        let last = (first..).find(|&i| level(i) < 0.2 * held).unwrap();
        assert!(1.6 + last as f64 * 0.005 < BEAT_T + 0.2);
        (last - first) as f64 * 0.005
    };
    let (a, b) = (dying(&together), dying(&ragged));
    assert!(b > a + 0.08, "{a} {b}");
}

#[test]
fn a_hum_is_quiet_and_dull_beside_the_vowel_it_opens_into() {
    for who in [1, 2, 3, 4] {
        for version in 0..3 {
            let sound = take(which("hum"), version, who);
            let (hum, vowel) = (part(&sound, 0.5, 1.1), part(&sound, 1.5, 2.3));
            let under = 20.0 * (rms(vowel) / rms(hum)).log10();
            assert!((6.0..30.0).contains(&under), "{who} {version}: {under}");
            let bright = |s: &[f64]| band(s, 1000.0, 5000.0) - band(s, 50.0, 600.0);
            assert!(bright(hum) < -10.0, "{who} {version}: {}", bright(hum));
        }
    }
}

#[test]
fn the_nose_takes_a_bite_out_and_twang_adds_top() {
    for who in [1, 2, 3] {
        let f0 = frequency(SINGERS[who].1);
        let [plain, nasal, twang] = [0, 1, 2].map(|v| {
            let sound = take(which("nasal"), v, who);
            part(&sound, 0.5, 2.5).to_vec()
        });
        // The harmonic nearest 1 kHz.
        let hz = (1000.0 / f0).round() * f0;
        let at = |s: &[f64]| band(s, hz - 0.4 * f0, hz + 0.4 * f0);
        assert!(
            at(&nasal) < at(&plain) - 4.0,
            "{who}: {} {}",
            at(&plain),
            at(&nasal)
        );
        let top = |s: &[f64]| band(s, 2000.0, 4000.0) - band(s, 50.0, 8000.0);
        assert!(
            top(&twang) > top(&plain) + 6.0,
            "{who}: {} {}",
            top(&plain),
            top(&twang)
        );
    }
}

#[test]
fn a_room_goes_on_ringing_after_the_singers_stop() {
    let [none, practice, church] = [0, 1, 2].map(|v| take(which("room"), v, 0));
    // A second after the last chord, beside the chords themselves.
    let after = |s: &[f64]| {
        let stopped = s.len() as f64 / RATE - AFTER;
        20.0 * (rms(part(s, stopped + 0.5, stopped + 0.9)) / rms(part(s, 1.0, stopped - 1.0)))
            .log10()
    };
    let (a, b, c) = (after(&none), after(&practice), after(&church));
    assert!(c > -30.0 && c > b + 20.0 && b >= a, "{a} {b} {c}");
}

#[test]
fn listening_locks_a_chord_and_eagerness_overshoots() {
    let [deaf, calm, eager] = [0, 1, 2].map(|v| take(which("lock"), v, 0));
    let rough =
        |s: &[f64], from: f64| beating(part(s, from, from + 1.6), 5.0 * frequency(CHORDS[0].0[4]));
    // Late in the chord both that listen have settled, and the deaf have not.
    let (a, b, c) = (rough(&deaf, 3.0), rough(&calm, 3.0), rough(&eager, 3.0));
    assert!(a > 3.0 * b && a > 3.0 * c, "{a} {b} {c}");
    // Earlier the eager are still going past the note, to and fro.
    let (b, c) = (rough(&calm, 1.0), rough(&eager, 1.0));
    assert!(c > 1.5 * b, "{b} {c}");
}

/// The bass ends the progression, sung twice, two syntonic commas below where it began.
#[test]
fn an_unaccompanied_choir_sinks() {
    let hz = frequency(48);
    let [held, sunk] = [0, 1].map(|v| take(which("drift"), v, 0));
    let moved = |s: &[f64]| {
        // The fourth harmonic of the bass, in the first chord and the last.
        let at = |from: f64| pitch_near(part(s, from, from + 0.4), 4.0 * hz);
        1200.0 * (at(8.0 * STEP + 0.6) / at(0.6)).log2()
    };
    let comma = 1200.0 * (81.0_f64 / 80.0).log2();
    assert!(moved(&held).abs() < 4.0, "{}", moved(&held));
    assert!((moved(&sunk) + 2.0 * comma).abs() < 5.0, "{}", moved(&sunk));
}

/// The strongest frequency within a semitone of `hz`, to about a cent.
fn pitch_near(sound: &[f64], hz: f64) -> f64 {
    let power = |f: f64| {
        let (mut re, mut im) = (0.0, 0.0);
        for (i, x) in sound.iter().enumerate() {
            let window = 0.5 - 0.5 * (TAU * i as f64 / sound.len() as f64).cos();
            let at = TAU * f * i as f64 / RATE;
            re += window * x * at.cos();
            im += window * x * at.sin();
        }
        re * re + im * im
    };
    (-100..=60)
        .map(|cents| hz * (f64::from(cents) / 1200.0).exp2())
        .max_by(|&a, &b| power(a).total_cmp(&power(b)))
        .unwrap()
}

/// At the same breath and the same note, a straw and a trill spare the folds.
#[test]
fn a_straw_and_a_trill_soften_the_collisions() {
    let [open, straw, trill] = [0, 1, 2].map(exercise);
    let note = |sound: &[f64]| pitch_near(part(sound, 1.0, 1.4), 190.0);
    for felt in [&open, &straw, &trill] {
        println!(
            "{:.1} Hz, across {:.2}, hit {:.1}",
            note(&felt.sound),
            felt.across,
            felt.hit
        );
    }
    assert!((note(&straw.sound) / note(&open.sound) - 1.0).abs() < 0.04);
    assert!(straw.across < open.across - 0.5);
    assert!(straw.hit < 0.5 * open.hit && trill.hit < 0.8 * open.hit);
}

#[test]
fn folds_start_and_stop_with_the_breath() {
    use vocalforge::folds::Folds;
    use vocalforge::tract::{SHAPES, Tube};
    let swing = |lungs: f64| {
        let mut tube = Tube::default();
        tube.shape(&SHAPES[2], 24);
        let mut folds = Folds::new(162.0, RATE);
        let seen: Vec<f64> = (0..48_000)
            .map(|_| {
                folds.advance(&mut tube, lungs, SHAPES[2][0]);
                folds.swing()
            })
            .collect();
        rms(&seen[40_000..])
    };
    assert!(swing(100.0) < 0.001, "{}", swing(100.0));
    assert!(swing(8.0 * 980.0) > 0.01);
}

#[test]
fn a_straw_raises_the_pressure_needed_to_start() {
    use vocalforge::folds::Folds;
    use vocalforge::tract::{SHAPES, Tube};
    // The least lung pressure, in cm of water, at which the folds keep swinging.
    let needed = |straw: bool| {
        (1..100)
            .map(|tenths| f64::from(tenths) / 10.0)
            .find(|water| {
                let mut tube = Tube::default();
                tube.shape(&SHAPES[2], 24);
                if straw {
                    tube.lengthen(0.25, 19);
                }
                let mut folds = Folds::new(162.0, RATE);
                let seen: Vec<f64> = (0..48_000)
                    .map(|_| {
                        folds.advance(&mut tube, water * 980.0, SHAPES[2][0]);
                        folds.swing()
                    })
                    .collect();
                rms(&seen[40_000..]) > 0.003
            })
            .unwrap()
    };
    let (open, straw) = (needed(false), needed(true));
    assert!(straw > open, "{open} {straw}");
}

#[test]
fn a_mouth_that_follows_the_note_carries_it() {
    let [left, followed, pure] = [0, 1, 2].map(|v| take(which("whistle"), v, 0));
    let length = SINGERS[0].2;
    for (i, (note, shape)) in HIGH.into_iter().enumerate() {
        let hz = frequency(note);
        assert!(
            (resonances(&shape, length)[1] / hz - 1.0).abs() < 0.02,
            "{note}"
        );
        let from = i as f64 * PEAK + 0.3;
        let loud = |s: &[f64]| 20.0 * rms(part(s, from, from + 0.4)).log10();
        assert!(
            loud(&followed) > loud(&left) + 10.0,
            "{note}: {} {}",
            loud(&left),
            loud(&followed)
        );
        // A whistle's tone has all but nothing above the note.
        let over = |s: &[f64]| {
            let s = part(s, from, from + 0.4);
            band(s, 1.8 * hz, 2.2 * hz) - band(s, 0.9 * hz, 1.1 * hz)
        };
        assert!(
            over(&pure) < over(&followed) - 6.0 || over(&pure) < -40.0,
            "{note}: {} {}",
            over(&followed),
            over(&pure)
        );
    }
}
