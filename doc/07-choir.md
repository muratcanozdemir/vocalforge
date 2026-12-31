# In a choir

What a choir director asks for: blend, tune, more of you, and don't all breathe at once. Each can
be heard here by switching it on and off.

<link rel="stylesheet" href="demo/demo.css">
<script type="module" src="demo/demo.js"></script>

## Blend: vibrato and vowels

<div class="demo" data-demo="technique" data-take="blend"></div>

**Try this**

- Play **straight, matched**, then **wide vibrato, matched**. When does the chord stop sounding
  like one thing?
- Keep the vibrato and switch the mouths apart. Each singer now leans towards a vowel of their own.

## Tune

<div class="demo" data-demo="technique" data-take="tuning"></div>

**Try this**

- Listen to one chord at a time, **as a piano** and then **pure**. The piano's chord throbs; the
  pure one lies still. The picture shows it in the first chord.
- Listen mostly to the chord's third, the note that moves most.

## More than one to a part

<div class="demo" data-demo="technique" data-take="section"></div>

**Try this**

- Compare one singer to a part with three. Which sounds like a choir?

## Staggered breathing

<div class="demo" data-demo="technique" data-take="breathing"></div>

**Try this**

- The chord lasts ten seconds, too long for this choir's one breath. Play both and watch the
  loudness.

<details class="more">
<summary>How it works: the detail, the maths and the code</summary>

### Vibrato and vowels

Vibrato moves every harmonic of a voice up and down. Five singers, each at their own speed, keep
sliding past one another. With none, the harmonics that two singers share stay put.

A vowel is where the resonances are (chapter 1). Here "mouths apart" means each singer's shape is
taken most of the way from their "a" towards another vowel, as habits and accents do:

```rust,ignore
{{#include ../examples/shared/technique.rs:blend}}
```

The other vowels are the derived ones of chapter 5, so what "apart" sounds like is this model's
guess.

### Pure and piano tuning

A pure major third has frequencies in the ratio 5 to 4, and a pure fifth 3 to 2. Then harmonics of
the two notes fall on the same frequencies, and nothing beats. A piano divides the octave in twelve
equal steps so that every key works, which puts its major third about 14 cents wide of pure (a cent
is a hundredth of a semitone).

```rust,ignore
{{#include ../examples/shared/technique.rs:just}}
```

Both versions are sung without vibrato, without the unsteadiness of chapter 4 and with the mouths
held still, so that the tuning is what is left to hear. With a little of that movement left in, the
difference is much harder to hear. The roots of the chords stay where the piano has them, so
the choir does not drift. Real choirs face that problem too when they tune every chord pure.

### A section

```rust,ignore
{{#include ../examples/shared/technique.rs:section}}
```

The offsets were chosen, not measured.

### Breathing

Together, or each at their own time:

```rust,ignore
{{#include ../examples/shared/technique.rs:breathing}}
```

The test for this takes the quietest tenth of a second in the middle of the chord. All breathing
together, it is silence. In turn, it keeps about 70 % of the loudness of the chord.

### Further reading

How loud a choir singer likes to hear their own voice beside the others differs a great deal from
one singer to the next, though each is quite particular about it
([Ternström, 1999](https://doi.org/10.1121/1.424680)). Singers have been found to sing differently
alone and in a choir, with more power near 3000 Hz when alone
([Rossing, Sundberg and Ternström, 1986](https://doi.org/10.1121/1.393205),
[1987](https://doi.org/10.1121/1.395281)).

### What is missing

These singers do not listen. The pure tuning is worked out from the score, where real singers find
it by ear: chapter 14 tries that. There is no conductor. Consonants have a chapter of their own (11), and so does the room (13).

</details>

<details class="more">
<summary>Exercises</summary>

1. Move only the thirds to pure and leave the fifths. Can you hear that anything is left out?
2. Give the three singers of a part the same seed. What happens to the section?
3. Let two singers of one section breathe at the same moment. Where can you hear it?

</details>
