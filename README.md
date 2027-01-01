# VocalForge

How a voice makes its sounds, and the techniques singers use, built from scratch in Rust.

**[Read the book](https://muratcanozdemir.github.io/vocalforge/)**

## Layout

- `doc/`: the book (mdBook source); `doc/demo/` is what makes its demos play
- `web/`: the voice compiled to WebAssembly for those demos
- `src/`: the voice. `voice.rs` is the buzz of the folds, `tract.rs` the tube above them, `room.rs` the walls
  around them, `folds.rs` folds that move by themselves
- `examples/sing.rs`: writes a tune, the five singers, their vowels and a chorale as WAV files
- `examples/shared/technique.rs`, `examples/techniques.rs`: choir and solo techniques and overtone
  singing, consonants, the nose, rooms, listening, warm-ups and the highest notes, each in versions to compare, and every one of them as a WAV file
- `examples/pieces.rs`, `scripts/mix.py`: four short pieces for the five, and their mix
- `scripts/borrow.py`, `examples/through.rs`: play a real singer's source through the tube, and fit
  the tube to them
- `scripts/vowels.py`: derives each singer's other vowels
- `examples/glide.rs`: compares ways of moving the mouth from one vowel to the next
- `scripts/level.py`: makes a folder of WAV files equally loud
- `scripts/bands.py`: compares the singers' held notes with the recordings, band by band

The Python scripts need NumPy.

## Build

Needs mdBook and mdbook-katex, and Node 22 or later for the checks. The demo check also needs Google
Chrome (or set `CHROME` to another Chromium).

```sh
scripts/build.sh              # the book with its demos, in book/
node scripts/check_demos.mjs  # every demo, in headless Chrome
cargo test
cargo run --release --example sing -- out
cargo run --release --example pieces -- out && python3 -I scripts/mix.py out
cargo run --release --example techniques -- out
cargo run --release --example glide -- out
cargo run --release --example sing -- out && node scripts/test_wasm.mjs out  # page = examples
```

## Recordings

No audio is in this repository. The five singers' shapes were fitted to these recordings, which
`scripts/borrow.py` expects in one folder under these names:

| File | Recording | Licence |
| --- | --- | --- |
| `soprano-f4-forte.wav` | [VocalSet](https://zenodo.org/records/1203819), female4, long tones, forte, "a" | CC BY 4.0 |
| `tenor-c4.wav` | VocalSet, male3, long tones, straight, "a" | CC BY 4.0 |
| `baritone-a-straight.wav` | VocalSet, male1, long tones, straight, "a" | CC BY 4.0 |
| `bass-a-straight.wav` | VocalSet, male8, long tones, straight, "a" | CC BY 4.0 |
| `alto-a4.wav` | [Choral Singing Dataset](https://zenodo.org/records/2649950), alto 1, "Locus Iste" | CC BY-NC 4.0 |

VocalSet is by Wilkins, Seetharaman, Wahl and Pardo (ISMIR 2018); the Choral Singing Dataset is by
Cuesta, Gómez, Martorell and Loáiciga (2018).

## Licence

The code is under the MIT licence (`LICENSE`), the book under CC BY 4.0 (`LICENSE-book`).
