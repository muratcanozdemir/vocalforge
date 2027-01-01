# Vowels

Going from one vowel to the next, the mouth passes through shapes in between, and some of those ring in surprising places.

<link rel="stylesheet" href="demo/demo.css">
<script type="module" src="demo/demo.js"></script>

<div class="demo" data-demo="vowels"></div>

**Try this**

- Play **Slide straight** and watch the orange lines bulge between vowels.
- Play **By fitted shapes**: the blue lines go directly. (The first press takes a moment.)
- Try the soprano going from "i" to "o".

<details class="more">
<summary>How it works: the detail, the maths and the code</summary>

A vowel is a shape of the mouth. Chapter 1 made five for a man from averages, and chapter 3 gave
each singer an "a" of their own. This page gives them the other four, and looks at what happens on
the way from one to the next.

### Vowels nobody sang

The recordings used here are of "a" only. The other vowels are derived: each of the singer's
resonances is moved by the same ratio as separates that vowel from "a" in the averages of chapter
1. A singer with a high "a" then has a high "ee" too.

```python
{{#include ../scripts/vowels.py:derive}}
```

Two rules keep the result singable. A singer does not let the pitch pass the first resonance, so a
resonance below the note is raised to it. And "oo" is not allowed to pinch narrower than 0.8 cm²,
which when tried as far as the fit allows sounded synthetic.

So these vowels are guesses that start from the right voice. Nobody's "ee" is in them.

Not every one is reached. The shapes for "e", "i" and "o" come within 4 % of what was asked, but
the "oo" of the alto, tenor, baritone and bass misses one resonance by 17 to 24 %.

### The way between

Changing the areas in a straight line from one vowel to another does not move the resonances in a
straight line. On the way, one can rise or fall beyond where it starts and ends, and that is heard
as a sweep. Over the five singers going "a", "e", "i", "o", "u", the worst a resonance strays from
the range between its ends, in octaves:

| Singer | Straight | By fitted shapes |
| --- | --- | --- |
| soprano | 0.31 | 0.01 |
| alto | 0.08 | 0.01 |
| tenor | 0.15 | 0.00 |
| baritone | 0.21 | 0.01 |
| bass | 0.18 | 0.03 |

An octave is a doubling, so 0.31 is nearly a quarter more, or a fifth less, than it should be.

### Two ways round it

**Do not move the mouth at all.** Sing each vowel with its own tube from start to end, and fade
from one sound into the next. Nothing can sweep, because no shape in between exists. The `-vowels`
files that `examples/sing.rs` writes are made this way:

```rust,ignore
{{#include ../examples/sing.rs:fade}}
```

It works for a recording made in advance. A mouth does not do it, and words will need one that
moves.

**Move it by a better road.** Fit shapes part of the way there, each asked for resonances a little
further along, and send the mouth through them in turn:

```rust,ignore
{{#include ../src/glide.rs:way}}
```

To compare the two ways of moving:

```sh
cargo run --release --example glide -- out
```

It prints the table above and writes `tenor-straight.wav`, `tenor-fitted.wav` and the same for the
others. The singers elsewhere in this book still move the straight way or fade, as before.

### What this does not settle

Only the first three resonances were asked for. The higher ones go where the shapes take them. The
shapes of the way are fitted afresh for each pair of vowels, so nothing says a throat passes
through them. And that the numbers are steadier does not show that it sounds better.

</details>

<details class="more">
<summary>Exercises</summary>

1. Listen to a singer's `-straight` and `-fitted` files. Can you hear which is which without
   looking?
2. Set `STEPS` to 2. How much of the gain is left?
3. Interpolate the logarithms of the areas, not the areas, in `between`. How far does that go
   towards the fitted way?
4. Derive an "a" for one singer from another's by the same ratio idea. How close does it come?

</details>
