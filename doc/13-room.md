# A room

Nobody sings in nothing. What reaches the ear is the voice, then its echo off the nearest wall,
then thousands of echoes of echoes, too close together to tell apart, dying away.

<link rel="stylesheet" href="demo/demo.css">
<script type="module" src="demo/demo.js"></script>

<div class="demo" data-demo="technique" data-take="room"></div>

**Try this**

- The singing is exactly the same in all three. Only the walls differ.
- In the picture, look at what happens after the last chord.
- In the church, listen to one chord running into the next.

<details class="more">
<summary>How it works: the detail, the maths and the code</summary>

### What a room is here

Three numbers say most of it: how far off the walls are, how long the sound takes to die away, and
how strong the echoes are beside the voice. High sounds die first, soaked up by surfaces and air.

```rust,ignore
{{#include ../src/room.rs:rooms}}
```

The time to die away by 60 dB is called the reverberation time, after
[Sabine](https://en.wikipedia.org/wiki/Reverberation#Reverberation_time), who tied it to a room's
size and what its surfaces soak up.

### Echoes of echoes

Following every bounce would be far too much work. Instead eight delay lines of unlike lengths feed
one another, each echo from one shared among all of them
(Jot and Chaigne, 1991, at the 90th Audio Engineering Society convention). To die away by
60 dB in \\( T \\) seconds, a line \\( d \\) seconds long must keep \\( 10^{-3d/T} \\) of each wave.

```rust,ignore
{{#include ../src/room.rs:echo}}
```

```rust,ignore
{{#include ../examples/shared/technique.rs:room}}
```

### What is missing

The singers all stand on one spot and the sound has one channel, so nothing comes from the left or
right. No wall of any real building was measured. And the singers do not hear the room: real choirs
slow down and clean up their endings in a church.

</details>

<details class="more">
<summary>Exercises</summary>

1. Keep the church's size and give it the practice room's time to die. What does it sound like?
2. Where do the consonants of chapter 11 go in a church?
3. Make all eight lines the same length. What is heard?

</details>
