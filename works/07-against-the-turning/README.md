<a href="against-the-turning.png"><img src="against-the-turning.png" width="100%" alt="against the turning: the disk turns against the hole"></a>

# against the turning

**no. 07** · 2026 · blue

*the disk turns against the hole.*

the hole spins one way. the disk turns the other. the universe allows it, and charges for it: a
disk that turns against the spin cannot come as close. its inner edge stays back at 8.86 M, further
out than around a hole that does not spin at all.

arguing with spacetime has a cost. here it is paid in radius.

| | |
|---|---|
| medium | light, followed backwards through the Kerr metric, in 64-bit floating point |
| spin | a = -0.95 |
| camera | 60 M from the hole, 76° from the spin axis |
| disk | from 8.86 M, the innermost stable orbit, to 28 M |
| colour | blue |
| frame | 1728 × 1117 here, the shape of the screen it was made on. 3456 × 2234 and 7680 × 4320 in the release |
| cost | 170.1 million rays at 7680 × 4320 |
| edition | unlimited. every copy is the original: the same numbers always give the same image |

## detail

<a href="detail.png"><img src="detail.png" width="100%" alt="against the turning, detail"></a>

*against the turning*, detail. a window of 1200 × 800 at 100% of the 7680 × 4320 render, chosen where the
image is busiest.

## in motion

[*against the turning*, the film](against-the-turning.mov): 30 seconds at 3456 × 2234, looping. the rays are traced once.
then each frame only moves the gas, every radius at its own orbital speed, and the last frame leads
back into the first. nobody will notice the seam, and a test makes sure of it.

## marginalia

- the spin is negative here: a = -0.95. it is the only sign error in the repository, and it is on purpose.
- near a spinning hole, space itself turns and drags everything with it, whether it agreed or not. this is frame dragging. it has no undo.
- compare it with no. 06: the shadow is flattened on the other side. same kind of hole, opposite opinion.
- `git revert` exists. for frame dragging, it does not.
- blue, the colour of a disagreement that is entirely physical.

## to make it again

```sh
horizon draw 7 out --size 8k --rays 12
```

[the experiment, in the lab notebook](../../lab/README.md#07--against-the-turning) · [all twelve](../README.md)
