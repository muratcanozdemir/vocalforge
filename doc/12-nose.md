# The nose

Behind the mouth there is a second way out. The soft palate hangs between them like a flap. Lift it
and all the sound goes by the mouth; let it down and some, or all, goes through the nose.

<link rel="stylesheet" href="demo/demo.css">
<script type="module" src="demo/demo.js"></script>

## Humming

<div class="demo" data-demo="technique" data-take="hum"></div>

**Try this**

- Each starts with the mouth shut somewhere and the nose open, then the mouth opens.
- The three hums are much alike. Listen to the moment of opening: that is where "m", "n" and "ng"
  part.

## Nasal or twang?

<div class="demo" data-demo="technique" data-take="nasal"></div>

**Try this**

- Both **through the nose** and **twang** get called "nasal". Only one of them uses the nose.
- In the picture, **through the nose** loses something near 1 kHz; **twang** gains above 2 kHz.

<details class="more">
<summary>How it works: the detail, the maths and the code</summary>

### A fork in the tube

The nose is a second tube, joined half way along the first. Its widths do not change, apart from
the way in:

```rust,ignore
{{#include ../src/tract.rs:nose}}
```

Where the three meet they share one pressure \\( p \\). With \\( A_i \\) the area of each way and
\\( p_i^+ \\) the wave arriving through it,

$$ p = \frac{2 \sum_i A_i\, p_i^+}{\sum_i A_i}, \qquad p_i^- = p - p_i^+ $$

and \\( p_i^- \\) is the wave that leaves by it. With two ways this is the junction of chapter 1.

```rust,ignore
{{#include ../src/tract.rs:fork}}
```

A nasal vowel sounds as it does mostly because of what the nose takes away: at some frequencies it
swallows what the mouth would have let out, which leaves a hole in the spectrum
(Stevens, *Acoustic Phonetics*, MIT Press, 1998).

```rust,ignore
{{#include ../examples/shared/technique.rs:hum}}
```

### Twang

Twang is the bright, cutting colour of some country and musical theatre singing. It is made low in
the throat, by narrowing the short tube just above the folds and often raising the larynx, which
shortens the whole ([Sundberg and Thalén, 2010](https://doi.org/10.1016/j.jvoice.2009.03.003)).

```rust,ignore
{{#include ../examples/shared/technique.rs:twang}}
```

### What is missing

A real nose has side chambers, the sinuses, which take further bites out of the sound. Its shape
differs from person to person, and nobody's was measured for this one. The soprano is left out:
at that singer's high held note this model's hum all but vanishes. So is the bass for twang, whose
fitted shape is already narrow there.

</details>

<details class="more">
<summary>Exercises</summary>

1. Open the nose a little at a time on "a". When do you first hear it?
2. Hum, and open the mouth without shutting the nose. What is that vowel?
3. Add twang to a singer and open the nose too. Can you still tell the two apart?

</details>
