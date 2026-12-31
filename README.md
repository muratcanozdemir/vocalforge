# VocalForge

How a voice makes its sounds, and the techniques singers use, built from scratch in Rust.

## Layout

- `doc/`: the book (mdBook source)
- `src/`: SignalForge's vocal tract, the starting point
- `examples/sing.rs`: writes what it sings as WAV files
- `examples/pieces.rs`, `scripts/mix.py`: three short pieces for the five, and their mix
- `scripts/borrow.py`: plays a real singer's source through the tube (needs NumPy)
- `scripts/vowels.py`: derives each singer's other vowels
- `scripts/level.py`: makes a folder of WAV files equally loud (needs NumPy)

## Build

Needs mdBook and mdbook-katex.

```sh
mdbook build
cargo test
cargo run --release --example sing -- docs/audio
```

## Licence

The code is under the MIT licence (`LICENSE`), the book under CC BY 4.0 (`LICENSE-book`).
