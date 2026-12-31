//! Writes every take of `shared/technique.rs` as a WAV file:
//! `cargo run --release --example techniques -- DIR`.

use std::{env, fs, io, path::PathBuf};

#[path = "shared/singers.rs"]
mod singers;
use singers::{SINGERS, wav};
#[path = "shared/music.rs"]
#[allow(dead_code)]
mod music;
use music::RATE;
#[path = "shared/technique.rs"]
mod technique;
use technique::{TAKES, take};

fn main() -> io::Result<()> {
    let dir = PathBuf::from(env::args().nth(1).unwrap_or_else(|| "docs/audio".into()));
    fs::create_dir_all(&dir)?;
    for (which, (name, versions, who)) in TAKES.into_iter().enumerate() {
        for &part in who {
            for version in 0..versions {
                // A choir's take has no singer in its name.
                let by = if matches!(
                    name,
                    "blend"
                        | "tuning"
                        | "section"
                        | "breathing"
                        | "ending"
                        | "room"
                        | "lock"
                        | "drift"
                        | "straw"
                ) {
                    "choir"
                } else {
                    SINGERS[part].0
                };
                let file = dir.join(format!("{name}-{version}-{by}.wav"));
                fs::write(file, wav(&take(which, version, part), RATE))?;
            }
        }
    }
    Ok(())
}
