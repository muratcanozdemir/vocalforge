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

No two throats are alike, so each singer has a shape of their own. A search changed the mouth,
the length of the tube and the way into the nose, keeping the two lowest resonances about where
they were, so the vowel stays, and asking for as much of the sound as it could get between 2400 and
3600 Hz:

```rust,ignore
{{#include ../examples/shared/technique.rs:ring}}
```

The share of the power in that band rises by this much, each on the note the singer holds here:

| Singer | Note | Gain | Way into the nose |
| --- | --- | --- | --- |
| soprano | F5 | 1.5 dB | shut |
| alto | C4 | 8 dB | 0.07 cm² |
| tenor | C4 | 10 dB | 0.07 cm² |
| baritone | C3 | 6 dB | 0.6 cm² |
| bass | C3 | 10 dB | 0.07 cm² |

Do not read these as a ranking. F5 is high even for a soprano, while C3 is an easy note for a bass,
and the gain changes with the note. Sung over more than an octave with the same shape, the
gains of the bass and baritone stay within about 2 dB. The alto and tenor vary a great deal: the alto
gains about 2 dB on G4 and 11 on C5. The soprano gains less than 2 dB on every note tried, and
loses a little on C4. Nor does the model know effort: its folds work the same way on a strained
note as on an easy one.

Why so little for the soprano? At F5 the harmonics lie about 700 Hz apart, and few fall in the
band. That is not all of it, since lower notes gain no more: on its held note the soprano's plain
voice already sends more of its sound there than any of the others does on theirs.

A small way into the nose, which some classical singers leave open
([Sundberg and others, 2007](https://doi.org/10.1016/j.jvoice.2005.11.005)), adds little here
except for the baritone: in the search, about 1.5 dB.

These shapes are an acoustic demonstration, not a lesson in how to do it. Nobody's throat was
measured, and a tube with only eight places to set cannot describe the lower throat finely, which
is where Sundberg's account puts the change.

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
