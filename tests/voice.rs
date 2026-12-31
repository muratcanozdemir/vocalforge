use dsp::fft::fft;
use dsp::instrument::Instrument;
use dsp::voice::{self, Formants, VOWELS, Voice, glottis, third};

const RATE: f64 = 48_000.0;
const N: usize = 1 << 15;

fn spectrum(mut next: impl FnMut() -> f64) -> Vec<f64> {
    let mut re: Vec<f64> = (0..N)
        .map(|i| next() * (std::f64::consts::PI * i as f64 / N as f64).sin().powi(2))
        .collect();
    let mut im = vec![0.0; N];
    fft(&mut re, &mut im);
    (0..N / 2).map(|k| re[k].hypot(im[k])).collect()
}

/// The frequency of the strongest bin between two frequencies.
fn peak(spectrum: &[f64], low: f64, high: f64) -> f64 {
    let bin = |hz: f64| (hz / RATE * N as f64).round() as usize;
    let k = (bin(low)..=bin(high))
        .max_by(|&a, &b| spectrum[a].total_cmp(&spectrum[b]))
        .unwrap();
    k as f64 * RATE / N as f64
}

#[test]
fn a_click_through_the_formants_peaks_at_each_vowel() {
    for [f1, f2, f3] in VOWELS {
        let mut formants = Formants::default();
        formants.tune(f1, f2, 1.0, RATE);
        let mut first = true;
        let mut re: Vec<f64> = (0..N)
            .map(|_| formants.advance(f64::from(u8::from(std::mem::take(&mut first)))))
            .collect();
        let mut im = vec![0.0; N];
        fft(&mut re, &mut im);
        let s: Vec<f64> = (0..N / 2).map(|k| re[k].hypot(im[k])).collect();
        // Where two formants are close, each pulls the other's peak a little.
        for hz in [f1, f2, f3] {
            let found = peak(&s, 0.85 * hz, 1.15 * hz);
            assert!((found / hz - 1.0).abs() < 0.08, "{hz}: {found}");
        }
    }
}

#[test]
fn the_third_formant_is_each_vowels_own() {
    for [f1, f2, f3] in VOWELS {
        assert!((third(f1, f2) - f3).abs() < 1.0);
    }
}

#[test]
fn the_glottis_makes_no_net_flow() {
    for closing in [0.08, 0.16, 0.3] {
        let n = 100_000;
        let flow: f64 = (0..n)
            .map(|i| glottis((f64::from(i) + 0.5) / f64::from(n), 1e-5, closing) / f64::from(n))
            .sum();
        assert!(flow.abs() < 1e-3, "{flow}");
    }
}

#[test]
fn a_sung_note_is_in_tune_and_shaped_by_its_vowel() {
    let mut singer = Voice::new(RATE);
    singer.set(voice::VIBRATO, 0.0);
    singer.set(voice::BREATH, 0.0);
    singer.note_on(45, 1.0); // 110 Hz
    for _ in 0..24_000 {
        singer.advance();
    }
    let ah = spectrum(|| singer.advance());
    assert!((peak(&ah, 80.0, 150.0) - 110.0).abs() < 2.0);
    // A singer's pitch drifts a little, which counts seven times over at the seventh harmonic.
    assert!(
        (peak(&ah, 500.0, 900.0) - 770.0).abs() < 8.0,
        "harmonic by F1"
    );
    singer.set(voice::F1, VOWELS[0][0]);
    singer.set(voice::F2, VOWELS[0][1]);
    for _ in 0..24_000 {
        singer.advance();
    }
    let ee = spectrum(|| singer.advance());
    let at = |s: &[f64], hz: f64| s[(hz / RATE * N as f64).round() as usize];
    assert!(
        at(&ah, 1100.0) > 4.0 * at(&ee, 1100.0),
        "the second formant has left"
    );
}

#[test]
fn keys_release_to_silence_and_the_talk_box_speaks() {
    let mut voice = Voice::new(RATE);
    let loud = |v: &mut Voice| (0..9600).fold(0.0_f64, |m, _| m.max(v.advance().abs()));
    for note in [48, 52, 55] {
        voice.note_on(note, 0.8);
    }
    assert!(loud(&mut voice) > 0.1);
    for note in [48, 52, 55] {
        voice.note_off(note);
    }
    loud(&mut voice);
    loud(&mut voice);
    assert!(loud(&mut voice) < 1e-3);
    voice.set(voice::SOURCE, 1.0);
    voice.set(voice::MOUTH, 2.0);
    voice.note_on(52, 0.8);
    let talking = loud(&mut voice);
    assert!(talking > 0.05 && talking < 1.0, "{talking}");
}
