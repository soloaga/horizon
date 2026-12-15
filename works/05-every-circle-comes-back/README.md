<a href="every-circle-comes-back.png"><img src="every-circle-comes-back.png" width="100%" alt="every circle comes back: down the axis: rings inside rings"></a>

# every circle comes back

**no. 05** · 2026 · blue

*down the axis: rings inside rings.*

looking almost down the spin axis, 17° off it. from here the disk is a target, and inside its
inner edge there are more rings: images of the same disk, carried by light that went half a turn
around the hole, then a whole turn, then one and a half.

each ring is about e^-π as wide as the one before, a little over 4%. in principle they never end. in
practice the pixels do.

| | |
|---|---|
| medium | light, followed backwards through the Kerr metric, in 64-bit floating point |
| spin | a = 0 |
| camera | 60 M from the hole, 17° from the spin axis |
| disk | from 6.00 M, the innermost stable orbit, to 25 M |
| colour | blue |
| frame | 1728 × 1117 here, the shape of the screen it was made on. 3456 × 2234 and 7680 × 4320 in the release |
| cost | 324.8 million rays at 7680 × 4320 |
| edition | unlimited. every copy is the original: the same numbers always give the same image |

## detail

<a href="detail.png"><img src="detail.png" width="100%" alt="every circle comes back, detail"></a>

*every circle comes back*, detail. a window of 1200 × 800 at 100% of the 7680 × 4320 render, chosen where the
image is busiest.

## in motion

[*every circle comes back*, the film](every-circle-comes-back.mov): 30 seconds at 3456 × 2234, looping. the rays are traced once.
then each frame only moves the gas, every radius at its own orbital speed, and the last frame leads
back into the first. nobody will notice the seam, and a test makes sure of it.

## marginalia

- a recursion with no base case, drawn. it stops only because the image runs out of pixels before the universe runs out of rings.
- e to the π is about 23.14. π to the e is about 22.46. neither of them asked to be here, and both of them are.
- every circle comes back, like a bug closed as *cannot reproduce*.
- the blue is chosen. the rings are not: they are where the equations put them, and the tests check that they shrink by e^-π.
- tracing it at 7680 × 4320 took 324.8 million rays and 83.9 seconds, in the run that made the detail above. the laptop has asked for a holiday. the request is pending.

## to make it again

```sh
horizon draw 5 out --size 8k --rays 12
```

[the experiment, in the lab notebook](../../lab/README.md#05--every-circle-comes-back) · [all twelve](../README.md)
