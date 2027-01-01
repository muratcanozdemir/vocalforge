# Singing together

Five voices, each with its own tube and its own unsteadiness. Pick a piece and press play.

<link rel="stylesheet" href="demo/demo.css">
<script type="module" src="demo/demo.js"></script>

<div class="demo" data-demo="choir"></div>

**Try this**

- Untick singers while it plays, to follow one line.
- In the round, listen to them arrive one at a time, from the bass up.
- Choose the **fugue**: the notes make the shape of the tune visible as it passes between voices.

<details class="more">
<summary>How it works: the detail, the maths and the code</summary>

Five singers are not one singer five times over. Each has their own tube and tube length from
chapter 3, and their own wavering from chapter 4. What is left is to have them sing the same music
and to put the five sounds together.

### A line

Each singer sings their own line, start to finish, into their own file. A note is let go 40 ms
before the next, so that each is heard to begin, and every singer is a little late by their own
amount (chapter 4). Time is counted from the start of the piece, so that small roundings do not add
up and pull the lines apart:

```rust,ignore
{{#include ../examples/shared/music.rs:line}}
```

The soprano has two shapes and takes the lower one for a line that lies low (chapter 3).

### Who comes in when

With five voices of one kind of sound, a listener follows a line most easily when they hear it
start. So the pieces mostly bring singers in one at a time. In the round each begins two bars after
the last, from the bottom up, and only in octaves of one another, so that all stay in one key:

```rust,ignore
{{#include ../examples/shared/music.rs:round}}
```

### Equally loud, as heard

The tubes pass very unlike amounts of sound, so the files have to be brought to one level before
they are added. Equal power is not equal loudness: the ear hears 3000 Hz far more readily than
100 Hz. A bass given the same power as a soprano sounds much quieter. So each voice is weighed
first by the ear's sensitivity, roughly, with the standard *A* curve, and silences are not counted:

```python
{{#include ../scripts/level.py:heard}}
```

Each line is then divided by its loudness, the five are added, and the sum is scaled to just under
the loudest a file can hold:

```python
{{#include ../scripts/mix.py:mix}}
```

The chorale is older and simpler, and gives each singer equal power.

The listings above make the files. The page at the top mixes as it plays, more roughly: in place of
the *A* curve it only cuts the low end, and it counts the silences too.

### What is missing

The five stand in no room here: nothing echoes, and all are at the same spot. [Chapter
13](13-room.md) gives them walls. They do not listen to one
another. Real singers bend their tuning towards a chord and match their vowels and timing as they
go; these keep to equal temperament and to their own lines whatever the others do. [Chapter
7](07-choir.md) does some of that from the score, and [chapter 14](14-listening.md) lets
them hear.

</details>

<details class="more">
<summary>Exercises</summary>

1. Set every entry in `LATE` to 0. What changes at the start of a chord?
2. Mix by power and not by loudness. Which singer gets lost?
3. Tune the chorale's thirds 14 cents flat, towards a pure third. Is the difference audible here?
4. Give each singer their own side of a stereo file. Are the lines easier to follow?

</details>
