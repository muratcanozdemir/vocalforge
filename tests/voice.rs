use vocalforge::fft::fft;
use vocalforge::voice::{self, Voice, glottis};

const RATE: f64 = 48_000.0;
const N: usize = 1 << 15;

#[test]
fn the_glottis_makes_no_net_flow() {
    let step = 110.0 / RATE;
    let flow: f64 = (0..48_000)
        .map(|i| glottis((f64::from(i) * step).fract(), step, 0.2))
        .sum::<f64>()
        / 48_000.0;
    assert!(flow.abs() < 1e-3, "{flow}");
}

#[test]
fn a_sung_note_is_in_tune() {
    let mut singer = Voice::new(RATE);
    singer.set(voice::VIBRATO, 0.0);
    singer.set(voice::BREATH, 0.0);
    singer.note_on(45, 1.0); // 110 Hz
    for _ in 0..24_000 {
        singer.buzz();
    }
    let mut re: Vec<f64> = (0..N).map(|_| singer.buzz()).collect();
    let mut im = vec![0.0; N];
    fft(&mut re, &mut im);
    let loudest = (1..N / 8)
        .max_by(|&a, &b| re[a].hypot(im[a]).total_cmp(&re[b].hypot(im[b])))
        .unwrap();
    // The loudest is one of the first few harmonics, each a whole multiple of 110 Hz.
    let found = loudest as f64 * RATE / N as f64;
    let harmonic = (found / 110.0).round();
    assert!((found / harmonic - 110.0).abs() < 2.0, "{found}");
}

#[test]
fn notes_release_to_silence() {
    let mut singer = Voice::new(RATE);
    let loud = |v: &mut Voice| (0..9600).fold(0.0_f64, |m, _| m.max(v.buzz().abs()));
    singer.note_on(48, 0.8);
    assert!(loud(&mut singer) > 0.1);
    singer.note_off(48);
    // The raw source is large, so give its tail a second to die away.
    for _ in 0..4 {
        loud(&mut singer);
    }
    assert!(loud(&mut singer) < 1e-3);
}

// ANCHOR: apart
/// The same number gives the same singer every time; different numbers, different ones.
#[test]
fn no_two_singers_waver_alike() {
    let held = |n: u32| -> Vec<f64> {
        let mut singer = Voice::new(RATE);
        singer.join(n);
        singer.note_on(48, 0.8);
        (0..48_000).map(|_| singer.buzz()).collect()
    };
    assert_eq!(held(1), held(1));
    let (first, second) = (held(1), held(2));
    let apart: f64 = first.iter().zip(&second).map(|(a, b)| (a - b).abs()).sum();
    let size: f64 = first.iter().map(|a| a.abs()).sum();
    assert!(apart > 0.5 * size, "{}", apart / size);
}
// ANCHOR_END: apart
