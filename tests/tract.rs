use std::f64::consts::TAU;

use vocalforge::fft::fft;
use vocalforge::instrument::Instrument;
use vocalforge::tract::{CLOSING, EFFORT, PLACES, PLAYS, SHAPES, Tract, Tube, VOWELS};

const RATE: f64 = 48_000.0;
const N: usize = 1 << 15;

// ANCHOR: resonances
/// The frequencies of the peaks in the answer to a click, lowest first.
fn resonances(areas: &[f64; PLACES]) -> Vec<f64> {
    let mut tube = Tube::default();
    tube.shape(areas, Tube::sections(17.5, RATE));
    let mut re: Vec<f64> = (0..N)
        .map(|i| tube.advance(f64::from(u8::from(i == 0))))
        .collect();
    let mut im = vec![0.0; N];
    fft(&mut re, &mut im);
    let s: Vec<f64> = (0..N / 2).map(|k| re[k].hypot(im[k])).collect();
    (2..(5000.0 / RATE * N as f64) as usize)
        .filter(|&k| s[k] > s[k - 1] && s[k] >= s[k + 1])
        .map(|k| k as f64 * RATE / N as f64)
        .collect()
}
// ANCHOR_END: resonances

#[test]
fn a_uniform_tube_resonates_at_odd_quarter_waves() {
    assert_eq!(Tube::sections(17.5, RATE), 24);
    let found = resonances(&[3.0; PLACES]);
    for (found, wanted) in found.iter().zip([500.0, 1500.0, 2500.0]) {
        assert!((found / wanted - 1.0).abs() < 0.03, "{wanted}: {found}");
    }
}

#[test]
fn each_shape_sounds_its_vowel() {
    let all = SHAPES.map(|shape| resonances(&shape));
    for found in &all {
        println!("{:?}", &found[..3]);
    }
    let [ee, eh, ah, aw, oo] = all.map(|r| (r[0], r[1]));
    assert!(ee.0 < 400.0 && ee.1 > 1800.0, "ee {ee:?}");
    assert!((400.0..650.0).contains(&eh.0) && eh.1 > 1500.0, "eh {eh:?}");
    assert!(ah.0 > 600.0 && (900.0..1400.0).contains(&ah.1), "ah {ah:?}");
    assert!((450.0..750.0).contains(&aw.0) && aw.1 < 1100.0, "aw {aw:?}");
    assert!(oo.0 < 450.0 && oo.1 < 1100.0, "oo {oo:?}");
}

/// Vowels run together unless each is close to its own.
#[test]
fn the_vowels_keep_apart() {
    for v in 0..5 {
        let found = resonances(&SHAPES[v]);
        for (found, wanted) in found.iter().zip(&VOWELS[v][..2]) {
            assert!(
                (found / wanted - 1.0).abs() < 0.05,
                "{v}, {wanted}: {found}"
            );
        }
    }
}

/// The peaks can be in the right places and the vowels still all sound alike, if the top of the
/// spectrum is as loud as the bottom.
#[test]
fn the_top_stays_well_under_the_vowel() {
    for (v, shape) in SHAPES.iter().enumerate() {
        let mut tract = Tract::new(RATE);
        for (i, area) in shape.iter().enumerate() {
            tract.set(i, *area);
        }
        tract.note_on(43, 0.8);
        for _ in 0..N {
            tract.advance();
        }
        let mut re: Vec<f64> = (0..N)
            .map(|i| tract.advance() * (0.5 - 0.5 * (TAU * i as f64 / N as f64).cos()))
            .collect();
        let mut im = vec![0.0; N];
        fft(&mut re, &mut im);
        let loudest = |from: f64, to: f64| {
            let bin = |hz: f64| (hz / RATE * N as f64) as usize;
            (bin(from)..bin(to)).fold(0.0_f64, |m, k| m.max(re[k].hypot(im[k])))
        };
        let under = 20.0 * (loudest(50.0, 1500.0) / loudest(3500.0, 10_000.0)).log10();
        assert!(under > 18.0, "{v}: {under} dB");
    }
}

#[test]
fn it_sings_and_falls_silent() {
    let mut tract = Tract::new(RATE);
    let loud = |t: &mut Tract| (0..9600).fold(0.0_f64, |m, _| m.max(t.advance().abs()));
    tract.note_on(48, 0.8);
    let singing = loud(&mut tract);
    assert!(singing > 0.05 && singing < 1.0, "{singing}");
    tract.note_off(48);
    loud(&mut tract);
    loud(&mut tract);
    assert!(loud(&mut tract) < 1e-3);
}

#[test]
fn it_sings_by_itself_until_told_to_stop() {
    let mut tract = Tract::new(RATE);
    let loud = |t: &mut Tract| (0..9600).fold(0.0_f64, |m, _| m.max(t.advance().abs()));
    for tune in [1.0, 2.0] {
        tract.set(PLAYS, tune);
        let singing = loud(&mut tract);
        assert!(singing > 0.05 && singing < 1.0, "tune {tune}: {singing}");
        tract.set(PLAYS, 0.0);
        loud(&mut tract);
        loud(&mut tract);
        assert!(loud(&mut tract) < 1e-3, "tune {tune} did not stop");
    }
}

// ANCHOR: brightness
/// How loud a held note's harmonics above 2500 Hz are beside its fundamental, 131 Hz, in dB.
fn brightness(effort: f64, corner: f64) -> f64 {
    let mut tract = Tract::new(RATE);
    tract.set(EFFORT, effort);
    tract.set(CLOSING, corner);
    tract.note_on(48, 0.8);
    for _ in 0..N {
        tract.advance();
    }
    let mut re: Vec<f64> = (0..N).map(|_| tract.advance()).collect();
    let mut im = vec![0.0; N];
    fft(&mut re, &mut im);
    let power = |from: f64, to: f64| -> f64 {
        let bin = |hz: f64| (hz / RATE * N as f64) as usize;
        (bin(from)..bin(to))
            .map(|k| re[k] * re[k] + im[k] * im[k])
            .sum()
    };
    10.0 * (power(2500.0, RATE / 2.0) / power(100.0, 165.0)).log10()
}

#[test]
fn folds_that_shut_faster_and_sharper_are_brighter() {
    let usual = brightness(0.5, 2000.0);
    let faster = brightness(0.9, 2000.0);
    let sharper = brightness(0.5, 7000.0);
    let both = brightness(0.9, 7000.0);
    println!("{usual:.1} {faster:.1} {sharper:.1} {both:.1}");
    assert!(faster > usual + 2.0 && sharper > usual + 2.0);
    assert!(both > faster && both > sharper);
}
// ANCHOR_END: brightness

#[test]
fn pursed_lips_ring_sharper() {
    // How far the lowest peak of a plain tube stands above the dip before the next, in dB.
    let depth = |share: f64| {
        let mut tube = Tube::default();
        tube.shape(&[3.0; PLACES], 24);
        tube.purse(share);
        let mut re: Vec<f64> = (0..N)
            .map(|i| tube.advance(f64::from(u8::from(i == 0))))
            .collect();
        let mut im = vec![0.0; N];
        fft(&mut re, &mut im);
        let at = |hz: f64| {
            let k = (hz / RATE * N as f64) as usize;
            20.0 * re[k].hypot(im[k]).log10()
        };
        at(500.0) - at(1000.0)
    };
    assert!(
        depth(1.0) > depth(0.0) + 6.0,
        "{} {}",
        depth(0.0),
        depth(1.0)
    );
}

#[test]
fn a_shut_soft_palate_changes_nothing() {
    let answer = |open: f64| -> Vec<f64> {
        let mut tube = Tube::default();
        tube.shape(&SHAPES[2], 24);
        tube.open_nose(open);
        (0..2000)
            .map(|i| tube.advance(f64::from(u8::from(i == 0))))
            .collect()
    };
    let untouched: Vec<f64> = {
        let mut tube = Tube::default();
        tube.shape(&SHAPES[2], 24);
        (0..2000)
            .map(|i| tube.advance(f64::from(u8::from(i == 0))))
            .collect()
    };
    assert_eq!(answer(0.0), untouched);
    assert!(answer(2.0) != untouched);
}

#[test]
fn a_mouth_glides_unless_told_to_follow_at_once() {
    // How far the areas still are from a new shape, a hundredth of a second after it is set.
    let behind = |follow: Option<f64>| {
        let mut tract = Tract::new(RATE);
        tract.advance();
        if let Some(seconds) = follow {
            tract.follow(seconds);
        }
        for (i, area) in SHAPES[0].into_iter().enumerate() {
            tract.set(i, area);
        }
        for _ in 0..480 {
            tract.advance();
        }
        (0..PLACES).fold(0.0_f64, |m, i| {
            m.max((tract.areas()[i] - SHAPES[0][i]).abs())
        })
    };
    assert!(behind(None) > 1.0, "{}", behind(None));
    assert!(behind(Some(0.0)) < 1e-9, "{}", behind(Some(0.0)));
}
