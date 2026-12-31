# With a coach

Tone, the start of a note, the way from one note to the next, and what to do with a vowel up high.
These are things a singing teacher works on. Here a synthetic singer does each on request.

A model can show what a technique sounds like. It cannot hear you, and it cannot say how your own
throat should feel. If singing hurts, or your voice stays hoarse, stop, and see a voice teacher or
a doctor who treats voices.

<link rel="stylesheet" href="demo/demo.css">
<script type="module" src="demo/demo.js"></script>

## Tone: breath and weight

<div class="demo" data-demo="technique" data-take="tone"></div>

**Try this**

- Compare **clear** and **breathy**, which are played equally strong. The difference is the hiss
  between the harmonics.
- Compare **soft** and **loud**. Loud is not only louder: look at what grows on the right of the
  picture.

## The start of a note

<div class="demo" data-demo="technique" data-take="onset"></div>

**Try this**

- **Breathy**: the air is heard before the note.
- **Hard**: the note is there at once, with an edge.
- **Balanced**, in between, is the one teachers usually ask for.

## From note to note

<div class="demo" data-demo="technique" data-take="join"></div>

**Try this**

- Watch the pitch: **legato** steps, **slide** curves, **staccato** breaks.

## A vowel up high

<div class="demo" data-demo="technique" data-take="modify"></div>

**Try this**

- The alto climbs on "i". With the **mouth held still** the upper notes fade. With the **mouth
  opening** they carry, and sound less like "i" the higher they go.

<details class="more">
<summary>How it works: the detail, the maths and the code</summary>

### Tone

```rust,ignore
{{#include ../examples/shared/technique.rs:tone}}
```

Breath is noise let through with the buzz. A breathy voice has more of it and less buzz. A loud one
shuts its folds faster and more sharply, which strengthens the high harmonics (chapter 2), and that
is most of why it carries.

### Onsets

```rust,ignore
{{#include ../examples/shared/technique.rs:onset}}
```

The hard onset is often called a glottal stroke. What is modelled is only its sound: a note that
reaches full strength in a few thousandths of a second. The folds pressed together and bursting
apart are not.

### Joining notes

```rust,ignore
{{#include ../examples/shared/technique.rs:join}}
```

Legato and slide are one note whose pitch is moved. They differ only in how quickly it moves.

### Modifying a vowel

A resonance can only strengthen a harmonic that is near it, and the lowest harmonic is the note
itself. When the note climbs past the lowest resonance, nothing is left to strengthen it. Trained
sopranos have been measured raising that resonance to follow the note
([Joliveau, Smith and Wolfe, 2004](https://doi.org/10.1121/1.1791717)), at the price of vowels that
are harder to tell apart. For "i", whose lowest resonance is about 260 Hz here, the climb passes it
almost at once.

```rust,ignore
{{#include ../examples/shared/technique.rs:modify}}
```

By the top note the still mouth is about 26 dB quieter than the opening one. That is the size of
the effect in this tube, with a derived "i" (chapter 5). It is not a measurement of a person.

### What a model cannot show

- **Breath support.** There are no lungs here: the air never runs out and its pressure is not a
  thing that can be set.
- **Posture, jaw and tongue tension.** There is no body. A tube has a shape, not a feeling.
- **Diction.** The singers have vowels only. Consonants would need noise made at places along the
  tube, and movements far quicker than these.
- **Your voice.** Nothing here listens to you.

</details>

<details class="more">
<summary>Exercises</summary>

1. Make the breathy tone with more air but the full buzz. Is it breathy, or a voice with a hiss
   beside it?
2. Slide with a time of 0.3 seconds. Where does a slide stop sounding like singing?
3. Modify the vowel towards "e" instead of "a". Which keeps more of the "i"?

</details>
