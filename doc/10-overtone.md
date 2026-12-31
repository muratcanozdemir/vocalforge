# Overtone singing

One singer holds a low note, and a tune appears high above it, like someone whistling along. It is
the same singer. Nothing new is made: the mouth picks one of the harmonics already in the note and
makes it far louder than its neighbours.

<link rel="stylesheet" href="demo/demo.css">
<script type="module" src="demo/demo.js"></script>

<div class="demo" data-demo="technique" data-take="overtone"></div>

**Try this**

- Play **plain drone**, then **whistled tune**. The low note is the same in both.
- In the picture, follow the dark line that steps up and down. The other lines do not move: they are
  the harmonics, and the mouth only chooses among them.

<details class="more">
<summary>How it works: the detail, the maths and the code</summary>

### A tune from one note

A note with its lowest frequency at \\( f \\) also has \\( 2f, 3f, 4f \\) and so on. The bass here
holds C3, about 131 Hz. Its 6th, 8th, 9th, 10th and 12th harmonics are G, C, D, E and G, two to
three octaves up: enough for a tune of five notes.

To be heard as a note of its own, a harmonic has to stand well above the others. A single resonance
is too broad for that. Overtone singers bring two resonances together on the harmonic
([Bloothooft and others, 1992](https://doi.org/10.1121/1.403839)). The model also purses the lips,
which sends more of each wave back into the mouth and sharpens both.

The tube gets one new setting for the lips. It is off for everyone else:

```rust,ignore
{{#include ../src/tract.rs:purse}}
```

The five shapes were found by a search that changed the tube a little at a time, listened to what
came out, and kept a change if the wanted harmonic stood higher and the shape stayed near its
neighbours:

```rust,ignore
{{#include ../examples/shared/technique.rs:overtones}}
```

```rust,ignore
{{#include ../examples/shared/technique.rs:drone}}
```

In the take each wanted harmonic stands at least 8 dB above every other from the 4th up. In the
plain drone none of them does.

### What a model cannot show

Real overtone singers, in Tuva and Mongolia among other places, shape the mouth with the tongue,
often with its tip raised so that a small space forms in front of it, and press the folds and the
parts just above them together. The tube has eight places and no tongue, so its shapes are not
instructions. They are also touchy: a small change to one can lose the note. The styles with a
second, very low voice, made by those parts above the folds, are not here at all.

</details>

<details class="more">
<summary>Exercises</summary>

1. Take the pursing away. Which notes of the tune survive?
2. Try to add the 7th harmonic. Why might a singer leave it out?
3. Give the drone back its vibrato. What happens to the tune?

</details>
