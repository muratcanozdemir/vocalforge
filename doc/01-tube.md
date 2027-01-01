# The tube

Your throat and mouth are one bent tube. Change its shape and the vowel changes. Here is that tube: press **Start sound**, hold a key, and reshape it while it sings.

<link rel="stylesheet" href="demo/demo.css">
<script type="module" src="demo/demo.js"></script>

<div class="demo" data-demo="tube"></div>

**Try this**

- Tick **Hold note**, press one key, then click through **ee**, **ah**, **oo**.
- Drag the straightened tube. Pinch it near the lips and listen.
- Watch the peaks in the last picture move. Those peaks are what your ear calls a vowel.
- Pick **plain tube**: a tube of one width sounds like the "uh" in "about".

<details class="more">
<summary>How it works: the detail, the maths and the code</summary>

Above the vocal folds is the throat, and then the mouth. Together they are one bent tube, about
17 cm long in a man and shorter in a woman or a child. The folds at the bottom make a buzz; the
tube decides which parts of that buzz come out loud. Widening or narrowing it in places is most of
what making a vowel is.

This page builds the tube. The buzz comes later.

### A tube in pieces

Cut the tube into short equal sections, each as long as sound travels in one sample: about 7 mm at
48,000 samples a second, so 24 of them make 17.5 cm. In each section there is one wave going
towards the lips and one coming back. The idea is John Kelly and Carol Lochbaum's, who in 1962
made a computer at Bell Labs speak and sing with it.

The shape is given as areas in cm² at eight places, spaced evenly from the folds to the lips. The
sections take their areas from the line drawn between those places.

### A change of width

Where a section of area $A_k$ meets one of area $A_{k+1}$, part of each wave turns back.
For pressure waves the share is

$$r_k = \frac{A_k - A_{k+1}}{A_k + A_{k+1}},$$

nothing where the widths match, and nearly all at a nearly closed gap. With $f$ the wave
arriving from the folds' side and $b$ the one arriving from the lips' side, what leaves is
$f + r(f - b)$ onwards and $b + r(f - b)$ back. That takes one multiplication for each
junction.

At the folds the tube is nearly closed, and returning waves turn round there. At the lips it opens
to the room: low frequencies turn back upside down, and high ones mostly get out.

```rust,ignore
{{#include ../src/tract.rs:tube}}
```

Giving it a shape sets how much each junction turns back:

```rust,ignore
{{#include ../src/tract.rs:junctions}}
```

And one sample on, both waves move one section:

```rust,ignore
{{#include ../src/tract.rs:advance}}
```

What these do for pursed lips, and for the fork into the nose, belongs to chapters 10 and 12.

What is heard is the flow through the lips, $f - b$ there. The buzz fed in is the *change* in
the flow through the folds, which already counts what lips do on the way out to the room. Count it
twice and the high frequencies drown the first two resonances, so that every vowel sounds like a
thin "ee".

### Finding the resonances

Nothing in the tube names a frequency. To find where it rings, send in one click and look at the
spectrum of what comes out: each peak is a resonance.

```rust,ignore
{{#include ../tests/tract.rs:resonances}}
```

A uniform tube, closed at one end and open at the other, holds a quarter of a wave, three
quarters, five quarters and so on. At 17.5 cm that is 500, 1500 and 2500 Hz, and the model gives
495, 1484 and 2474. It is the neutral "uh" of "about".

### Where the vowels come from

Narrowing the tube where a resonance's pressure swings most raises that resonance, and narrowing
it where the air moves most lowers it. Each vowel is a different set of such pushes and pulls.

The targets are the first three resonances that Gordon Peterson and Harold Barney measured in
1952, averaged over the men they recorded:

```rust,ignore
{{#include ../src/tract.rs:vowels}}
```

The shapes were then found by adjusting the eight areas until the tube rang there:

```rust,ignore
{{#include ../src/tract.rs:shapes}}
```

So these are not anybody's throat. Many shapes ring at nearly the same frequencies, and the
resonances alone cannot say which one a person used.

### What is simpler than the real thing

The tube is straight and has no tongue tip or teeth. Chapter 11 pinches it to make consonants and
chapter 12 gives it a nose; until then it makes vowels only. Its walls are
rigid; one gentle filter above 3 kHz, outside the tube, stands in for what soft flesh soaks up.
Length changes in steps of one section. The folds do not feel the waves that come back to them, as
real ones do a little: chapter 15 has folds that do.

One thing to watch: a mouth slides from vowel to vowel, but sliding these areas from one shape to
another can pass through shapes whose resonances swing far from both, and that is heard as a
sweep. Where the shapes differ a lot, the recordings made here fade from one vowel's sound to the
next instead.

</details>

<details class="more">
<summary>Exercises</summary>

1. Make the tube uniform and read off its resonances. Halve its length on paper first: where
   should they go?
2. Starting uniform, narrow only the lips. Which way do the resonances move? Narrow only next to
   the folds. Which way now?
3. Why does a tube with all its areas doubled sound the same?
4. What would the program need to add a nose? Compare your answer with chapter 12.

</details>
