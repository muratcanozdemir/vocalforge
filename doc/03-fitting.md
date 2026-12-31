# Fitting real singers

Five real singers held an "ah". For each, the computer searched for a tube that rings where theirs did. These are the five it found, and the voices they make.

<link rel="stylesheet" href="demo/demo.css">
<script type="module" src="demo/demo.js"></script>

<div class="demo" data-demo="singers"></div>

**Try this**

- Play all five in turn. Each has a tube of its own, and a length of its own.
- Compare a shape with the dashed one, the textbook "ah" for men.
- Look at how the bass's peaks crowd lower than the soprano's.

<details class="more">
<summary>How it works: the detail, the maths and the code</summary>

When our voice sounds wrong, is the buzz at fault or the tube? Changing both at once cannot say.
A recording of a singer can: take their mouth out of it, keep what is left, and send that through
our tube. What still sounds wrong then is the tube's doing.

### Taking the mouth out

A resonating tube makes each sample largely predictable from the few before it. *Linear
prediction* finds the weights $a_1 \dots a_p$ that predict a short stretch of sound best:

$$x_n \approx -(a_1 x_{n-1} + a_2 x_{n-2} + \dots + a_p x_{n-p}).$$

Those weights describe the mouth. What they fail to predict, mostly the sharp moment in each cycle
when the folds shut, is the singer's source. The best weights follow from how the sound matches
shifted copies of itself, one order at a time:

```python
{{#include ../scripts/borrow.py:lpc}}
```

A mouth moves, so a new set is found every 10 ms, and the recording is run backwards through them:

```python
{{#include ../scripts/borrow.py:inverse}}
```

The split is not perfect. Whatever the weights cannot describe stays in the "source", and a slice
of the singer's mouth may stay with it.

### Finding a shape

Linear prediction also gives resonances: one set of weights fitted to the whole held note has a
sharp peak at each. The tube's shape is then searched for, widening and narrowing one place at a
time in ever smaller steps, until it rings there:

```rust,ignore
{{#include ../examples/through.rs:fit}}
```

Many shapes ring alike, so the search starts from several and prefers the smoother of two that do
equally well. The limits of 0.2 and 8 cm² keep it from shapes no throat could make.

### Running it

With the recordings named in the README:

```sh
cargo build --release --example through
python3 -I scripts/borrow.py REFERENCE_DIR borrowed
```

For each singer this writes three files of the same held note:

| File | Source | Mouth |
| --- | --- | --- |
| `-recording` | theirs | theirs |
| `-ah` | theirs | our tube's "ah" for men |
| `-fitted` | theirs | our tube fitted to them |

Listen to them in that order. The step from `-recording` to `-fitted` is what our tube loses. The
step from `-ah` to `-fitted` is what fitting gains. The shapes it prints are the ones the five
singers use.

### What it showed

The source was duller than a real one: that is chapter 2. The tube has a shortfall of its own.
The share of the power from 3500 to 5000 Hz, with the singer's own source in both:

| Singer | Their mouth | Our fitted tube |
| --- | --- | --- |
| soprano | −25.5 dB | −24.6 dB |
| alto | −30.7 dB | −27.8 dB |
| tenor | −28.5 dB | −34.2 dB |
| baritone | −29.2 dB | −36.6 dB |
| bass | −34.2 dB | −46.4 dB |

The three lower voices lose between 6 and 12 dB there. The fit was asked to match at most four
resonances, the lowest ones, so nothing made the tube ring where these singers ring higher up.
Trained singers are known to gather several resonances near 3000 Hz, which helps them be heard
over an orchestra. That may be part of what is missing, but it has not been checked here.
[Chapter 9](09-ring-registers.md) makes such a cluster, with shapes found for that alone.

### What was chosen, not measured

- **Tube lengths**, 14.5 cm for the soprano to 18.5 cm for the bass, are assumed to suit each
  voice.
- **The alto's resonances.** The measurement missed their lowest. The four used were picked from
  those tried, as the ones that bring the tube's spectrum nearest the recording's.
- **The soprano's lower shape.** At F5 their harmonics are 700 Hz apart, too far apart to show
  where the mouth rings in between, and the shape fitted there sounds synthetic lower down. Lines
  that lie low use a second shape, with resonances of 850 and 1060 Hz picked by matching.

Each singer also has one shape for all their notes. Real singers change it as they go up and down.

</details>

<details class="more">
<summary>Exercises</summary>

1. Send a singer's source through a uniform tube. What is left of the singer?
2. Fit only the first two resonances, then all four. What do the upper two add?
3. Run `through` with `NARROWEST=1`. Which singer suffers most?
4. Linear prediction assumes nothing comes in while the mouth rings. When is that least true?

</details>
