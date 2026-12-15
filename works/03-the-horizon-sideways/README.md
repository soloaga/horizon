<a href="the-horizon-sideways.png"><img src="the-horizon-sideways.png" width="100%" alt="the horizon, sideways: almost level with the disk"></a>

# the horizon, sideways

**no. 03** · 2026 · silver

*almost level with the disk.*

seen almost along the plane of the disk, 1.4° above it. the far side of the disk should be hidden
behind the hole. it is not: gravity bends its light over the top and under the bottom, so the back
of the disk is seen twice.

the hole is not hiding anything. it shows you both of its faces.

| | |
|---|---|
| medium | light, followed backwards through the Kerr metric, in 64-bit floating point |
| spin | a = 0 |
| camera | 60 M from the hole, 88.6° from the spin axis |
| disk | from 6.00 M, the innermost stable orbit, to 25 M |
| colour | silver |
| frame | 1728 × 1117 here, the shape of the screen it was made on. 3456 × 2234 and 7680 × 4320 in the release |
| cost | 82.6 million rays at 7680 × 4320 |
| edition | unlimited. every copy is the original: the same numbers always give the same image |

## detail

<a href="detail.png"><img src="detail.png" width="100%" alt="the horizon, sideways, detail"></a>

*the horizon, sideways*, detail. a window of 1200 × 800 at 100% of the 7680 × 4320 render, chosen where the
image is busiest.

## in motion

[*the horizon, sideways*, the film](the-horizon-sideways.mov): 30 seconds at 3456 × 2234, looping. the rays are traced once.
then each frame only moves the gas, every radius at its own orbital speed, and the last frame leads
back into the first. nobody will notice the seam, and a test makes sure of it.

## marginalia

- this is the picture most people know from the films. the equations had it first, and did not ask for credit.
- silver is the palette with almost no colour in it. the hole did not ask for one, and it did not get one.
- next to the shadow, one pixel can hold light from both sides of the disk. that is why pixels at the edge get six times more rays. the edge is where the work is, as in most projects.
- if the disk were a value in Rust, this image would be one shared borrow, read twice, never moved. the borrow checker approves of the composition.
- 1.4° is the angle of a table that wobbles a little. the light did not notice the table.

## to make it again

```sh
horizon draw 3 out --size 8k --rays 12
```

[the experiment, in the lab notebook](../../lab/README.md#03--the-horizon-sideways) · [all twelve](../README.md)
