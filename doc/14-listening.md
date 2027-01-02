# Listening

So far every singer has sung as if alone. A real singer hears themselves and the others, and
corrects all the time.

<link rel="stylesheet" href="demo/demo.css">
<script type="module" src="demo/demo.js"></script>

## Locking a chord

<div class="demo" data-demo="technique" data-take="lock"></div>

**Try this**

- All three begin equally out of tune. Play **not listening**, then **listening**.
- **Too eager** singers correct harder. Why is that worse?

## Sinking

<div class="demo" data-demo="technique" data-take="drift"></div>

**Try this**

- Every chord the choir sings **on their own** is in tune. Now compare the first chord with the
  last.
- In the picture, follow the pieces of line down.

<details class="more">
<summary>How it works: the detail, the maths and the code</summary>

### Hearing, a little late

Between a pitch leaving the folds and a correction of it there is a delay of a tenth of a second or
more ([Burnett and others, 1998](https://doi.org/10.1121/1.423073)). So each singer compares what
they sang a moment ago with what they heard their neighbour sing then:

```rust,ignore
{{#include ../examples/shared/technique.rs:ears}}
```

A correction that is small beside the delay settles. A large one is still pushing when the error has
already gone, carries the pitch past, and has to push back. With a delay \\( D \\) and a correction
rate \\( k \\) this hunting never dies once \\( kD > \pi/2 \\). Here \\( D \\) is 0.15 s, so the
limit is about 10 a second. The eager singers here correct at 9, just short of it: they overshoot
and waver, and settle only late in the chord.

### The comma

```rust,ignore
{{#include ../examples/shared/technique.rs:progression}}
```

Each chord shares at least one note with the one before. The singer who has it holds it, and the
others tune pure intervals to that. Every step is in tune, and yet C, A minor, D minor, G, C
arrives 21.5 cents below where it set out: the *syntonic comma*, by which four pure fifths miss a
pure major third and two octaves. Twice round, it is twice that.

This is a fact of arithmetic about pure intervals, not of these singers. Real unaccompanied choirs
do drift, though by their own mixture of causes, and good ones spread the comma so that nobody
hears it ([Howard, 2007](https://doi.org/10.1016/j.jvoice.2005.12.005)).

### What is missing

These singers do not pick pitches out of the sound: each is simply told, late, what two voices
sang. Which note to tune to comes from the score. And they correct pitch only, not loudness, vowel
or timing.

</details>

<details class="more">
<summary>Exercises</summary>

1. Halve the delay. How eager may a singer then be?
2. Make the bass the leader in every chord. Does the choir still sink?
3. Find a progression that drifts upwards.

</details>
