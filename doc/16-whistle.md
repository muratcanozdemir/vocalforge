# The highest notes

Some sopranos can sing far above the staff, thin and flute-like. It is called the *whistle*
register. Up there the note is higher than most of what gives a vowel its shape, and the mouth has
a new job.

<link rel="stylesheet" href="demo/demo.css">
<script type="module" src="demo/demo.js"></script>

<div class="demo" data-demo="technique" data-take="whistle"></div>

Four notes: C6, D6, E6 and G6.

**Try this**

- Play **mouth left on a**, then **mouth following**. The folds do the same in both.
- **whistle tone** takes away everything but the note itself. How much changes?

<details class="more">
<summary>How it works: the detail, the maths and the code</summary>

### Move the resonance to the note

A note of 1,319 Hz has no harmonics below it and only a few above. A vowel cannot be made out of so
little, and a resonance that sits between harmonics is wasted. Sopranos move one onto the note:
usually the first up to about C6 or D6, and above that often the second
([Garnier and others, 2010](https://doi.org/10.1121/1.3419907)). Here the second is used for all
four, with shapes found by search:

```rust,ignore
{{#include ../examples/shared/technique.rs:high}}
```

```rust,ignore
{{#include ../examples/shared/technique.rs:climb}}
```

The following mouth makes every one of the four notes more than 10 dB stronger, for the same work
by the folds. This is the same trick as chapter 8's vowel modification, taken to its end.

### Does anything whistle?

The name suggests that the larynx stops vibrating and whistles. High-speed video of a singer up to
G6 showed folds still vibrating, much as they do lower down
([Švec, Sundberg and Hertegård, 2008](https://doi.org/10.1121/1.2804939)). That was one singer, and
how these notes are made has not been settled for everyone.

The third version is a simplification to listen to, not a claim about folds: a flow that swells and
ebbs smoothly and is never shut off, which gives one pure tone.

```rust,ignore
{{#include ../src/voice.rs:whistle}}
```

### What is missing

Nothing here makes the jump in the voice that many singers feel going into this register. The folds
are told their note; the model does not show what stops most voices from reaching it. Its shapes
are not a real soprano's mouth.

</details>

<details class="more">
<summary>Exercises</summary>

1. Keep the shape for C6 and climb. Where does the note fade?
2. Find a shape with the *first* resonance on C6. Is it louder or softer?
3. Let the mouth waver as much as usual. What happens to the top note?

</details>
