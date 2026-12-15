<a href="a-door-that-opens-one-way.png"><img src="a-door-that-opens-one-way.png" width="100%" alt="a door that opens one way: a black hole that does not spin, and its disk"></a>

# a door that opens one way

**no. 01** · 2026 · natural

*a black hole that does not spin, and its disk.*

the simplest black hole there is: no spin, no charge, nothing to declare. Karl Schwarzschild found
it in 1915 and sent it to Einstein in a letter from the eastern front, which is a harder place to do
mathematics than a laptop.

everything that crosses the horizon stays there. everything that does not gets the best view in
the universe, slightly bent.

| | |
|---|---|
| medium | light, followed backwards through the Kerr metric, in 64-bit floating point |
| spin | a = 0 |
| camera | 60 M from the hole, 81° from the spin axis |
| disk | from 6.00 M, the innermost stable orbit, to 25 M |
| colour | natural |
| frame | 1728 × 1117 here, the shape of the screen it was made on. 3456 × 2234 and 7680 × 4320 in the release |
| cost | 102.0 million rays at 7680 × 4320 |
| edition | unlimited. every copy is the original: the same numbers always give the same image |

## detail

<a href="detail.png"><img src="detail.png" width="100%" alt="a door that opens one way, detail"></a>

*a door that opens one way*, detail. a window of 1200 × 800 at 100% of the 7680 × 4320 render, chosen where the
image is busiest.

## in motion

[*a door that opens one way*, the film](a-door-that-opens-one-way.mov): 30 seconds at 3456 × 2234, looping. the rays are traced once.
then each frame only moves the gas, every radius at its own orbital speed, and the last frame leads
back into the first. nobody will notice the seam, and a test makes sure of it.

## marginalia

- the door in the title is the event horizon. it opens inwards. there is no handle on the inside.
- the dark disc is not the horizon. it is the shadow, about 2.6 times wider: the place where light came close enough to never leave.
- a black hole has no hair: mass, spin and charge are its whole description. this one uses one of the three. minimalism, enforced by a theorem.
- there is no test called `nothing_escapes`. it would pass, and it would be the only test in the repository that could not fail for an interesting reason.
- the room got warmer while it rendered, by an amount nobody measured. this repository only states what it measures.

## to make it again

```sh
horizon draw 1 out --size 8k --rays 12
```

[the experiment, in the lab notebook](../../lab/README.md#01--a-door-that-opens-one-way) · [all twelve](../README.md)
