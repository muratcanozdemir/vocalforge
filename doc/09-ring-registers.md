# Ring and registers

The brightness that carries a voice over an orchestra, and the change of gear between a full "chest"
voice and a light "head" voice. Both are harder to model than what came before, so both are sketches.

<link rel="stylesheet" href="demo/demo.css">
<script type="module" src="demo/demo.js"></script>

## Ring

<div class="demo" data-demo="technique" data-take="ring"></div>

**Try this**

- The two versions are equally strong. Which would you hear across a hall?
- In the picture, look between 2 and 4 kHz.

## Registers

<div class="demo" data-demo="technique" data-take="register"></div>

**Try this**

- Play **chest**, then **head**, and see how much higher the picture's dark bands reach in chest.
- **Flip half way** changes gear between two notes. **Mixed** goes over little by little.

<details class="more">
<summary>How it works: the detail, the maths and the code</summary>

### Ring

Many trained singers, men in particular, have a strong cluster of resonances near 3000 Hz, the
*singer's formant*. It comes from bringing the third to fifth resonances close together, which
[Sundberg (1974)](https://doi.org/10.1121/1.1914609) traced to the shape of the lower throat.

Here a search looked for shapes that keep the two lowest resonances, so the vowel stays, and bring
the third and fourth together:

```rust,ignore
{{#include ../examples/shared/technique.rs:ring}}
```

The share of the power between 2400 and 3600 Hz rises by about 6 dB for the tenor and 7 dB for the
bass. The same search did little for the baritone, so they are not offered.

These shapes are an acoustic demonstration, not a lesson in how to do it. Their narrowest place is
half way up the tube, not just above the folds as in Sundberg's account, and a tube with only eight
places to set cannot describe the lower throat finely.

### Registers

Folds can vibrate in different ways, with a jump in pitch and a change of tone between them
([Roubeau, Henrich and Castellengo, 2009](https://doi.org/10.1016/j.jvoice.2007.10.014)). In the
fuller way they shut firmly and stay shut for part of each cycle. In the lighter way they are apart
for longer and close gently, which leaves little but the lowest harmonics.

The model has one number for this, from chest to head:

```rust,ignore
{{#include ../src/voice.rs:head}}
```

```rust,ignore
{{#include ../examples/shared/technique.rs:register}}
```

A real change of register is a change in how the tissue moves, and can crack or jump in pitch
unbidden. This one only changes the shape of the pulse, when told to. That "mixed" is a gradual
blend of two pulses is a simplification: what singers call a mixed voice is still argued about.

</details>

<details class="more">
<summary>Exercises</summary>

1. Narrow only the first place of the tube. Does that alone make a ring here?
2. Change register on each of the eight notes in turn. Where is the flip least audible?
3. Give the head voice more breath. Does it become more convincing?

</details>
