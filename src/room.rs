//! A room around the singers: a few clear echoes off the nearest walls, then a great many faint
//! ones running together as they die away. The second part is a feedback delay network, after
//! Jot and Chaigne (1991).

/// The delay lines, and how long each is in the smallest room, in seconds. No two are in a
/// simple ratio, so that their echoes do not pile up.
const LINES: usize = 8;
const LONG: [f64; LINES] = [
    0.0113, 0.0131, 0.0149, 0.0167, 0.0181, 0.0199, 0.0223, 0.0241,
];
/// The first echoes: when each arrives in the smallest room, in seconds, and how strong it is
/// beside the voice.
const EARLY: [(f64, f64); 4] = [
    (0.0043, 0.45),
    (0.0079, -0.35),
    (0.0127, 0.3),
    (0.0173, -0.25),
];

// ANCHOR: rooms
/// What tells one room from another.
#[derive(Clone, Copy, Debug)]
pub struct Walls {
    /// How many times as far off the walls are as in the smallest room.
    pub size: f64,
    /// The seconds the sound takes to die away by 60 dB.
    pub dies: f64,
    /// Above this, in Hz, the walls and the air soak up more of each echo.
    pub soft: f64,
    /// How strong the dying echoes are: roughly their power beside the voice, for sounds below
    /// `soft`. Higher sounds lose more of it.
    pub echo: f64,
}

pub const PRACTICE: Walls = Walls {
    size: 1.0,
    dies: 0.4,
    soft: 5000.0,
    echo: 0.3,
};
pub const CHURCH: Walls = Walls {
    size: 4.0,
    dies: 2.5,
    soft: 4000.0,
    echo: 2.0,
};
// ANCHOR_END: rooms

struct Line {
    held: Vec<f64>,
    at: usize,
    /// What is left of a wave after one trip.
    kept: f64,
    dulled: f64,
}

pub struct Room {
    lines: [Line; LINES],
    early: [(usize, f64); 4],
    said: Vec<f64>,
    at: usize,
    take: f64,
    loud: f64,
}

impl Room {
    pub fn new(walls: Walls, sample_rate: f64) -> Self {
        let samples = |seconds: f64| ((seconds * walls.size * sample_rate) as usize).max(1);
        // Each trip through a line takes off its share of the 60 dB.
        let kept = |length: usize| 10f64.powf(-3.0 * length as f64 / (walls.dies * sample_rate));
        let lines = LONG.map(|seconds| {
            let length = samples(seconds);
            Line {
                held: vec![0.0; length],
                at: 0,
                kept: kept(length),
                dulled: 0.0,
            }
        });
        let usual = lines.iter().map(|l| l.kept * l.kept).sum::<f64>() / LINES as f64;
        let early = EARLY.map(|(seconds, strength)| (samples(seconds), strength));
        Room {
            lines,
            early,
            said: vec![0.0; early[early.len() - 1].0 + 1],
            at: 0,
            take: 1.0 - (-std::f64::consts::TAU * walls.soft / sample_rate).exp(),
            loud: (walls.echo * (1.0 - usual)).sqrt(),
        }
    }

    // ANCHOR: echo
    /// The voice and the room's answer to it, one sample on.
    pub fn advance(&mut self, voice: f64) -> f64 {
        let mut heard = voice;
        self.said[self.at] = voice;
        for &(ago, strength) in &self.early {
            heard += strength * self.said[(self.at + self.said.len() - ago) % self.said.len()];
        }
        self.at = (self.at + 1) % self.said.len();

        // What arrives back from the walls, each dulled and weakened by its trip.
        let back: [f64; LINES] = std::array::from_fn(|i| {
            let line = &mut self.lines[i];
            line.dulled += self.take * (line.held[line.at] - line.dulled);
            line.kept * line.dulled
        });
        // Every wall throws part of each echo towards all the others. Nothing is gained or lost
        // by the mixing itself.
        let shared = 2.0 / LINES as f64 * back.iter().sum::<f64>();
        let share = (1.0 / LINES as f64).sqrt();
        for (line, echo) in self.lines.iter_mut().zip(back) {
            line.held[line.at] = share * voice + echo - shared;
            line.at = (line.at + 1) % line.held.len();
        }
        // Each line's echo counts in or against, so that they do not add up to a hum.
        let tail: f64 = back
            .iter()
            .enumerate()
            .map(|(i, b)| if i % 2 == 0 { *b } else { -b })
            .sum();
        heard + self.loud * tail
    }
    // ANCHOR_END: echo
}
