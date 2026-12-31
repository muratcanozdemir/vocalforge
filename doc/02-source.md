# The source

The vocal folds open and snap shut hundreds of times a second. *How fast they shut* decides how bright a voice sounds.

<link rel="stylesheet" href="demo/demo.css">
<script type="module" src="demo/demo.js"></script>

<div class="demo" data-demo="source"></div>

**Try this**

- Set **Effort** to 0, then 1, and watch the orange drop get deeper.
- Play **As the singers sing**, then **With your settings**, and compare the two curves.
- Lower the **Corner** to 1000 Hz: the voice moves behind a curtain.

The settings it starts with come closer to the real singers' recordings in the highs. They are not what the singers here use: whether they sound *better* is for ears to say, so say.

<details class="more">
<summary>How it works: the detail, the maths and the code</summary>

The tube of chapter 1 only shapes what it is given. What it is given is the air that gets through
the vocal folds: they open, the air flows, they shut, it stops, a hundred to a thousand times a
second. This page builds that buzz, and finds out which part of it makes a voice bright.

### One cycle

A common way to make it is to describe the shape of one cycle of flow, without modelling the
folds themselves. This is one of the simplest such shapes, A. E. Rosenberg's of 1971. The flow
rises gently while the folds open, falls quickly while they shut, and stays at nothing until the
next cycle.

The tube is given the *change* in the flow (chapter 1 says why), so that is what is made:

```rust,ignore
{{#include ../src/voice.rs:glottis}}
```

The rise takes 40 % of the cycle. The fall takes `closing`, and it ends all at once: the change in
flow drops to its lowest and jumps back to nothing. That jump is where the high harmonics come
from. The `blep` rounds it over two samples, so that harmonics above half the sample rate do not
fold back as wrong notes.

### Effort

A singer who presses harder shuts the folds faster. Here `EFFORT` from 0 to 1 takes `closing` from
30 % of a cycle down to 8 %. The same change in flow happens in less time, so the drop is deeper
and the jump back is larger:

$$\text{jump} = \frac{\pi}{2 \cdot \text{closing}}.$$

### Rounding off

A real closing is not quite instant: the last of the air is stopped over a short time. One filter
after the buzz stands in for that. Below its corner it changes little; above, each doubling of the
frequency takes off about 6 dB more.

```rust,ignore
{{#include ../src/tract.rs:closing}}
```

Fant, Liljencrants and Lin gave this "return phase" a shape of its own in 1985. A filter is
simpler and does much the same to the spectrum.

Both settings change how loud the top is beside the fundamental:

```rust,ignore
{{#include ../tests/tract.rs:brightness}}
```

| Effort | Corner | Above 2500 Hz, beside the fundamental |
| --- | --- | --- |
| 0.5 | 2000 Hz | −17.5 dB |
| 0.9 | 2000 Hz | −10.9 dB |
| 0.5 | 7000 Hz | −12.1 dB |
| 0.9 | 7000 Hz | −5.5 dB |

### Against real singers

With effort 0.5 and a corner of 2000 Hz the five singers were duller than the recordings they were
shaped after. The first question is whether the tube or the source is at fault. Chapter 3 takes a
singer's own source out of a recording and sends it through our tube. With their source, the tube
is as bright from 5000 to 8000 Hz as the recording, or brighter, or within 2 dB of it. So the
fault was in our source.

The two settings were then tried together, and each held note set beside its recording band by
band. In numbers, one pair suits all five about as well as a pair each: effort 0.9 and a corner of
7000 Hz. The share of the power from 5000 to 8000 Hz:

| Singer | Recording | As sung here | Sharper |
| --- | --- | --- | --- |
| soprano | −33.7 dB | −43.8 dB | −35.0 dB |
| alto | −37.7 dB | −42.5 dB | −34.7 dB |
| tenor | −33.2 dB | −45.7 dB | −36.7 dB |
| baritone | −35.9 dB | −42.6 dB | −35.3 dB |
| bass | −37.6 dB | −42.8 dB | −36.1 dB |

The five singers are still sung with effort 0.5 and a corner of 2000 Hz. Those voices were judged
good by ear, and a better number is not a better voice. To hear the sharper pair, set it in
`singer` in `examples/shared/singers.rs`:

```rust,ignore
tract.set(EFFORT, 0.9);
tract.set(CLOSING, 7000.0);
```

To measure them, with the recordings named in the README:

```sh
cargo build --release --example through
python3 -I scripts/borrow.py REFERENCE_DIR borrowed
cargo run --release --example sing -- sung
python3 -I scripts/bands.py borrowed sung
```

### What this does not settle

Numbers in bands say how much power is where, not whether it sounds like a person. That takes
listening.

The faster closing that brightens the top also takes from the bottom: with it, below 500 Hz the
alto and the tenor fall well short of their recordings, by 7 dB or more. How long the folds stay open
was tried from 30 % to 70 % of a cycle and made little difference overall, so it stays at 40 %.

The folds here also take no notice of the tube, and shut the same way on every note.

</details>

<details class="more">
<summary>Exercises</summary>

1. Set effort to 0 and then 1 and listen. Which sounds as if the singer is further away?
2. Draw the flow itself by adding up what `glottis` returns over one cycle. Where is it steepest?
3. Leave out the `blep` and sing a high note. What appears in the spectrum that should not?
4. Real folds often do not shut completely. What would that add to the buzz?

</details>
