# Straws and lip trills

Singers warm up by singing through a drinking straw, or with their lips flapping: "brrr". It looks
silly and it is meant to make singing easier on the folds. Why would blocking the mouth help?

<link rel="stylesheet" href="demo/demo.css">
<script type="module" src="demo/demo.js"></script>

<div class="demo" data-demo="technique" data-take="straw"></div>

**Try this**

- All three are the same note on the same breath.
- The straw and the trill hold air back. It piles up in the mouth and pushes down on the folds from
  above, so they are not flung together as hard. That cannot be heard; it is measured below.

<details class="more">
<summary>How it works: the detail, the maths and the code</summary>

### Folds that feel the tube

Everywhere else in this book the folds make the same wave whatever is above them. That cannot
answer this question. Here they are a mass on a spring whose top edge lags behind the bottom one,
after [Titze (1988)](https://doi.org/10.1121/1.395910). Nothing tells them when to open: they swing
by themselves once the breath is strong enough.

The flow through them depends on the pressure above, and the pressure above depends on what the
tube sends back:

```rust,ignore
{{#include ../src/folds.rs:folds}}
```

A straw is a long, narrow addition to the tube:

```rust,ignore
{{#include ../src/tract.rs:straw}}
```

```rust,ignore
{{#include ../examples/shared/technique.rs:exercise}}
```

### What comes out of it

At the same lung pressure, 8 cm of water, and the same note:

| | across the folds | collision |
| --- | --- | --- |
| open "a" | 7.9 cm of water | 50 cm/s |
| through a straw | 7.0 cm of water | 15 cm/s |
| lip trill | 6.9 cm of water | 37 cm/s |

The straw leaves less pressure across the folds, and they meet far more gently. That is the reason
[Titze (2006)](https://doi.org/10.1044/1092-4388%282006/035%29) gives for such exercises: much
movement, little battering.

You may also read that they help the folds to *start*. In this model they do not: the mouth holds
pressure that the lungs have to supply on top, and a straw raises the pressure needed. Theory has
both effects, the tube's inertia helping and its resistance hindering
([Titze, 1988](https://doi.org/10.1121/1.395910)), and here the second wins.

### What is missing

One mass is a crude fold: it has one way of moving, and its numbers are chosen, not measured. Real
folds are pressed together or apart by muscles, which is left fixed here, as is the narrow part
just above them that singers are said to adjust with a straw. Lips do not flap at a set rate; the
air makes them. The five singers do not use these folds.

</details>

<details class="more">
<summary>Exercises</summary>

1. Make the straw wider, then narrower. Where do the folds stop?
2. Turn the breath up with the mouth open. When do the collisions double?
3. Narrow the first place of the tube. Do the folds start more easily?

</details>
