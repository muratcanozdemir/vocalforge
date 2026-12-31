# Consonants

A vowel is an open mouth that rings. A consonant is the mouth getting in the way: shutting for a
moment, or leaving a gap so narrow that the air hisses through it.

<link rel="stylesheet" href="demo/demo.css">
<script type="module" src="demo/demo.js"></script>

## Shut and let go

<div class="demo" data-demo="technique" data-take="stops"></div>

**Try this**

- **pa**, **ta** and **ka** end in the same vowel. All that differs is where the mouth shut.
- In the picture, look at the short streak before each syllable: low for "p", high for "t".

## Narrow and hiss

<div class="demo" data-demo="technique" data-take="hisses"></div>

**Try this**

- Compare **sa** and **sha**. Say them yourself and feel the tongue move back a little for "sha".
- **fa** is much the faintest, as it is in life.

## The last "t"

<div class="demo" data-demo="technique" data-take="ending"></div>

**Try this**

- Which choir was watching its conductor?

<details class="more">
<summary>How it works: the detail, the maths and the code</summary>

### A pinch in the tube

The tube is squeezed at one point, on top of whatever shape it has:

```rust,ignore
{{#include ../src/tract.rs:pinch}}
```

Noise is let in just beyond that point, and runs on to the lips:

```rust,ignore
{{#include ../src/tract.rs:hiss}}
```

In a real mouth the small space in front of the tongue rings and colours the noise. This tube's open
end reflects too little at high frequencies for that to happen, so each noise is coloured by a
band-pass filter, whose centre and width were chosen by hand. Speech synthesisers have long done the
same ([Klatt, 1980](https://doi.org/10.1121/1.383940)).

```rust,ignore
{{#include ../src/tract.rs:band}}
```

```rust,ignore
{{#include ../examples/shared/technique.rs:places}}
```

### A plosive

The mouth is shut and silent. It opens with a puff of noise, then the folds start and the mouth
finishes opening. The vowel's resonances glide as it does, and that glide is much of what tells the
ear where the mouth had been.

```rust,ignore
{{#include ../examples/shared/technique.rs:stop}}
```

### A fricative

```rust,ignore
{{#include ../examples/shared/technique.rs:fricative}}
```

### Together

A consonant is so short that a choir's members can each be heard making their own. These are the
seconds by which each singer misses the beat in the second take:

```rust,ignore
{{#include ../examples/shared/technique.rs:ragged}}
```

### What is missing

There are six consonants here and no words; "m", "n" and "ng" are in the next chapter. Voiced
ones ("b", "z") and the
gliding "l", "r", "w" and "y" are not made. Real mouths shut and open with a tongue, lips and jaw
that each move at their own speed; here one number opens.

</details>

<details class="more">
<summary>Exercises</summary>

1. Move the "s" back towards the "sh". Where does it stop sounding like either?
2. Start the folds with the burst, not after it. Does "ta" turn towards "da"?
3. How ragged can the last "t" be before it sounds like two?

</details>
