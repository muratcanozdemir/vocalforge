# What makes it sound human

A perfectly steady voice sounds like a machine. No person can hold one still. Switch each kind of unsteadiness off and hear what it was doing.

<link rel="stylesheet" href="demo/demo.css">
<script type="module" src="demo/demo.js"></script>

<div class="demo" data-demo="life"></div>

**Try this**

- Play **A machine**, then **A person**. The pitch trace goes from a flat line to a living one.
- Untick one box at a time. Which do you miss most?
- Keep only **vibrato**. Is a regular wobble alone enough to sound like a person?

<details class="more">
<summary>How it works: the detail, the maths and the code</summary>

A buzz with a perfectly even pitch, through a perfectly still tube, sounds like a machine however
good the buzz and the tube are. No person can hold either still. This page lists what moves here,
and by how much.

### Never the same cycle twice

Folds are soft tissue driven by air, and each cycle comes out a little unlike the last. Its change
of length is called *jitter*, and of strength, *shimmer*. Here each new cycle draws both at
random: about half a percent for length and 4 % for strength.

### Slow wandering

On top of that, a singer's pitch and loudness drift over fractions of a second, and no two swings
of their vibrato are alike. Four wanderings do it, each noise slowed to about 1.5 turns a second:

| What wanders | Typical size |
| --- | --- |
| pitch | 4 cents (a cent is a hundredth of a semitone) |
| speed of the vibrato | 6 % |
| depth of the vibrato | 17 % |
| loudness | 17 % |

### The start of a note

A singer arrives from just below the pitch, here 40 cents, and is nearly there after 70 ms. The
vibrato waits a quarter of a second and then grows. The loudness rises at its own pace on every
note.

All of this is in the source:

```rust,ignore
{{#include ../src/voice.rs:sing}}
```

The breath in it is noise, loudest while the folds are apart, because that is when air can rush
between them.

### A mouth is not still either

Each of the eight places along the tube wavers about its area, by about a tenth:

```rust,ignore
{{#include ../src/tract.rs:wobble}}
```

This moves the resonances a little all the time, and with them the loudness of each harmonic near
a resonance, which is much of what a listener notices.

### Five people, not one person five times

Random numbers in a program are not random: from the same seed comes the same sequence. Five
singers with one seed would waver in step, and the ear hears that at once as one thing, thick and
artificial. So each is told which of the five they are:

```rust,ignore
{{#include ../src/voice.rs:join}}
```

```rust,ignore
{{#include ../tests/voice.rs:apart}}
```

They do not come in together either. Each starts and changes a few hundredths of a second after
the beat, by their own amount:

```rust,ignore
{{#include ../examples/shared/singers.rs:late}}
```

### What this is not

The sizes above were chosen, not measured from the
five singers. The wanderings are independent of one another; in a person, breath, pitch and
loudness move together.

</details>

<details class="more">
<summary>Exercises</summary>

1. Set `JITTER` and `SHIMMER` to 0, then `DRIFT` and `SWELL` instead. Which loss do you hear first?
2. Make `JITTER` ten times as large. At what size does it stop sounding like a healthy voice?
3. Remove the call to `join` in `examples/shared/singers.rs` and listen to the chorale.
4. Make the pitch and the loudness wander together. Does it help?

</details>
