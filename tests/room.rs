use vocalforge::room::{CHURCH, PRACTICE, Room, Walls};

const RATE: f64 = 48_000.0;

/// The room's answer to a click.
fn click(walls: Walls, seconds: f64) -> Vec<f64> {
    let mut room = Room::new(walls, RATE);
    (0..(seconds * RATE) as usize)
        .map(|i| room.advance(f64::from(u8::from(i == 0))))
        .collect()
}

/// The seconds to fall by 60 dB, from how long the energy still to come takes from -5 to -25 dB
/// (Schroeder, 1965).
fn dies(answer: &[f64]) -> f64 {
    let mut left = 0.0;
    let mut still: Vec<f64> = answer
        .iter()
        .rev()
        .map(|s| {
            left += s * s;
            left
        })
        .collect();
    still.reverse();
    let down = |db: f64| {
        still
            .iter()
            .position(|e| 10.0 * (e / still[0]).log10() < db)
            .unwrap() as f64
    };
    // The voice itself and the first echoes come before the tail: measure the tail alone.
    3.0 * (down(-25.0) - down(-5.0)) / RATE
}

#[test]
fn each_room_dies_away_in_its_own_time() {
    for walls in [PRACTICE, CHURCH] {
        let answer = click(walls, 2.0 * walls.dies);
        let found = dies(&answer[2000..]);
        assert!(
            (found / walls.dies - 1.0).abs() < 0.3,
            "{} {found}",
            walls.dies
        );
    }
}

#[test]
fn a_church_answers_louder_than_a_practice_room_and_nothing_blows_up() {
    // What still sounds after a short low note has stopped, beside the note itself.
    let [practice, church] = [PRACTICE, CHURCH].map(|walls| {
        let mut room = Room::new(walls, RATE);
        let note = (0.2 * RATE) as usize;
        let answer: Vec<f64> = (0..(2.0 * RATE) as usize)
            .map(|i| {
                let hum = (std::f64::consts::TAU * 220.0 * i as f64 / RATE).sin();
                room.advance(if i < note { 0.3 * hum } else { 0.0 })
            })
            .collect();
        assert!(answer.iter().all(|s| s.is_finite() && s.abs() <= 1.0));
        let power = |s: &[f64]| s.iter().map(|x| x * x).sum::<f64>();
        power(&answer[note + note / 2..]) / power(&answer[..note])
    });
    assert!(church > 4.0 * practice, "{practice} {church}");
}
