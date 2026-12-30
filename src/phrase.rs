//! Short pieces for the guitar to play by itself. A key held on a computer is nothing like a
//! hand: these strum across the strings, lean on some strokes and are never quite on the beat.
//! All are made up for these pages.

/// One movement of the hand.
pub struct Stroke {
    /// When, in eighth notes from the start.
    pub at: f64,
    /// Lowest first. What sounds and is not among them is damped.
    pub notes: &'static [u8],
    /// An up-stroke meets the highest string first.
    pub up: bool,
    pub force: f64,
}

pub struct Phrase {
    /// Seconds in an eighth note.
    pub eighth: f64,
    /// Seconds from one string to the next.
    pub spread: f64,
    /// Eighth notes before it comes round again.
    pub length: f64,
    pub strokes: &'static [Stroke],
}

const fn down(at: f64, notes: &'static [u8], force: f64) -> Stroke {
    Stroke {
        at,
        notes,
        up: false,
        force,
    }
}

const fn up(at: f64, notes: &'static [u8], force: f64) -> Stroke {
    Stroke {
        at,
        notes,
        up: true,
        force,
    }
}

const EM: &[u8] = &[40, 47, 52, 55, 59, 64];
const C: &[u8] = &[48, 52, 55, 60, 64];
const G: &[u8] = &[43, 47, 50, 55, 59, 67];
const D: &[u8] = &[50, 57, 62, 66];

// ANCHOR: phrases
/// Strummed chords, a picked arpeggio and a single-line lead, numbered from 1.
pub const PHRASES: [Phrase; 3] = [
    Phrase {
        eighth: 0.31,
        spread: 0.014,
        length: 32.0,
        strokes: &[
            down(0.0, EM, 0.9),
            down(2.0, EM, 0.6),
            up(3.0, EM, 0.45),
            up(5.0, EM, 0.5),
            down(6.0, EM, 0.7),
            up(7.0, EM, 0.45),
            down(8.0, C, 0.9),
            down(10.0, C, 0.6),
            up(11.0, C, 0.45),
            up(13.0, C, 0.5),
            down(14.0, C, 0.7),
            up(15.0, C, 0.45),
            down(16.0, G, 0.9),
            down(18.0, G, 0.6),
            up(19.0, G, 0.45),
            up(21.0, G, 0.5),
            down(22.0, G, 0.7),
            up(23.0, G, 0.45),
            down(24.0, D, 0.9),
            down(26.0, D, 0.6),
            up(27.0, D, 0.45),
            up(29.0, D, 0.5),
            down(30.0, D, 0.7),
            up(31.0, D, 0.45),
        ],
    },
    Phrase {
        eighth: 0.28,
        spread: 0.0,
        length: 32.0,
        strokes: &[
            down(0.0, &[45], 0.8),
            down(1.0, &[45, 57], 0.5),
            down(2.0, &[45, 57, 60], 0.55),
            down(3.0, &[45, 57, 60, 64], 0.65),
            down(4.0, &[45, 57, 60], 0.5),
            down(5.0, &[45, 57, 64], 0.55),
            down(6.0, &[45, 57, 60], 0.5),
            down(7.0, &[45, 57, 64], 0.45),
            down(8.0, &[41], 0.8),
            down(9.0, &[41, 57], 0.5),
            down(10.0, &[41, 57, 60], 0.55),
            down(11.0, &[41, 57, 60, 65], 0.65),
            down(12.0, &[41, 57, 60], 0.5),
            down(13.0, &[41, 57, 65], 0.55),
            down(14.0, &[41, 57, 60], 0.5),
            down(15.0, &[41, 57, 65], 0.45),
            down(16.0, &[48], 0.8),
            down(17.0, &[48, 55], 0.5),
            down(18.0, &[48, 55, 60], 0.55),
            down(19.0, &[48, 55, 60, 64], 0.65),
            down(20.0, &[48, 55, 60], 0.5),
            down(21.0, &[48, 55, 64], 0.55),
            down(22.0, &[48, 55, 60], 0.5),
            down(23.0, &[48, 55, 64], 0.45),
            down(24.0, &[43], 0.8),
            down(25.0, &[43, 55], 0.5),
            down(26.0, &[43, 55, 59], 0.55),
            down(27.0, &[43, 55, 59, 62], 0.65),
            down(28.0, &[43, 55, 59], 0.5),
            down(29.0, &[43, 55, 62], 0.55),
            down(30.0, &[43, 55, 59], 0.5),
            down(31.0, &[43, 55, 62], 0.45),
        ],
    },
    Phrase {
        eighth: 0.26,
        spread: 0.006,
        length: 24.0,
        strokes: &[
            down(0.0, &[52], 0.8),
            up(1.0, &[55], 0.55),
            down(2.0, &[57], 0.7),
            down(3.5, &[59], 0.9),
            down(6.0, &[62], 0.75),
            up(7.0, &[59], 0.5),
            down(8.0, &[57, 64], 0.9),
            down(11.0, &[55, 62], 0.6),
            down(12.0, &[57], 0.7),
            up(13.0, &[55], 0.5),
            down(14.0, &[52], 0.65),
            up(15.0, &[50], 0.5),
            down(16.0, &[52], 0.9),
            down(20.0, &[40, 47, 52], 1.0),
        ],
    },
];
// ANCHOR_END: phrases

/// The same for the bass guitar: roots and fifths, a walking line and a riff.
pub const BASS_PHRASES: [Phrase; 3] = [
    Phrase {
        eighth: 0.3,
        spread: 0.0,
        length: 32.0,
        strokes: &[
            down(0.0, &[28], 0.9),
            down(3.0, &[28], 0.5),
            down(4.0, &[35], 0.7),
            down(6.0, &[40], 0.6),
            down(8.0, &[36], 0.9),
            down(11.0, &[36], 0.5),
            down(12.0, &[43], 0.7),
            down(14.0, &[36], 0.6),
            down(16.0, &[31], 0.9),
            down(19.0, &[31], 0.5),
            down(20.0, &[38], 0.7),
            down(22.0, &[43], 0.6),
            down(24.0, &[38], 0.9),
            down(27.0, &[38], 0.5),
            down(28.0, &[33], 0.7),
            down(30.0, &[35], 0.8),
        ],
    },
    Phrase {
        eighth: 0.27,
        spread: 0.0,
        length: 32.0,
        strokes: &[
            down(0.0, &[33], 0.85),
            down(2.0, &[36], 0.7),
            down(4.0, &[40], 0.75),
            down(6.0, &[37], 0.65),
            down(8.0, &[38], 0.85),
            down(10.0, &[42], 0.7),
            down(12.0, &[45], 0.75),
            down(14.0, &[44], 0.65),
            down(16.0, &[43], 0.85),
            down(18.0, &[40], 0.7),
            down(20.0, &[38], 0.75),
            down(22.0, &[35], 0.65),
            down(24.0, &[33], 0.85),
            down(26.0, &[31], 0.7),
            down(28.0, &[28], 0.8),
            down(30.0, &[32], 0.7),
        ],
    },
    Phrase {
        eighth: 0.25,
        spread: 0.0,
        length: 16.0,
        strokes: &[
            down(0.0, &[28], 1.0),
            down(1.5, &[40], 0.6),
            down(3.0, &[38], 0.7),
            down(4.0, &[35], 0.8),
            down(6.0, &[31], 0.7),
            down(7.0, &[33], 0.8),
            down(8.0, &[28], 1.0),
            down(11.0, &[40], 0.6),
            down(12.0, &[43], 0.75),
            down(13.0, &[40], 0.6),
            down(14.0, &[35], 0.8),
        ],
    },
];

/// Where a player is in a phrase.
#[derive(Clone, Copy, Default)]
pub struct Player {
    /// Samples since the phrase last began.
    clock: f64,
    next: usize,
    /// The stroke under way, when it began, and how many of its strings have sounded.
    now: Option<(usize, f64, usize)>,
    seed: u32,
}

/// What the guitar should do.
pub enum Act {
    /// Damp everything that is not one of these.
    Keep(&'static [u8]),
    Pluck(u8, f64),
}

impl Player {
    /// A number from -1 to 1, different each time.
    fn wander(&mut self) -> f64 {
        self.seed = self
            .seed
            .wrapping_mul(1_664_525)
            .wrapping_add(1_013_904_223);
        f64::from(self.seed >> 16) / 32_768.0 - 1.0
    }

    /// Moves on one sample, and says what happens in it: at most one thing.
    pub fn advance(&mut self, phrase: &'static Phrase, sample_rate: f64) -> Option<Act> {
        if self.clock >= phrase.length * phrase.eighth * sample_rate {
            (self.clock, self.next) = (0.0, 0);
        }
        self.clock += 1.0;
        if let Some(stroke) = phrase.strokes.get(self.next)
            && self.clock >= stroke.at * phrase.eighth * sample_rate
        {
            // Up to 8 ms late.
            let late = (self.wander() + 1.0) * 0.004 * sample_rate;
            self.now = Some((self.next, self.clock + late, 0));
            self.next += 1;
            return Some(Act::Keep(stroke.notes));
        }
        let (at, began, strings) = self.now?;
        let stroke = &phrase.strokes[at];
        if self.clock < began + strings as f64 * phrase.spread * sample_rate {
            return None;
        }
        let count = stroke.notes.len();
        let string = if stroke.up {
            count - 1 - strings
        } else {
            strings
        };
        self.now = (strings + 1 < count).then_some((at, began, strings + 1));
        // In an arpeggio the notes already ringing are left to ring.
        if phrase.spread == 0.0 && strings + 1 < count {
            return None;
        }
        let force = stroke.force * (1.0 + 0.1 * self.wander());
        Some(Act::Pluck(stroke.notes[string], force.min(1.0)))
    }
}
