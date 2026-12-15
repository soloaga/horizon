<a href="the-last-possible-speed.png"><img src="the-last-possible-speed.png" width="100%" alt="the last possible speed: spinning at 99.8% of the limit"></a>

# the last possible speed

**no. 06** · 2026 · natural

*spinning at 99.8% of the limit.*

the hole spins at 99.8% of the fastest a black hole can spin. in 1974 Kip Thorne showed that gas
falling in would push a real hole about this far and no further: the hole swallows enough of the
disk's own light to slow itself down.

so this is not the maximum. it is the maximum anyone gets.

| | |
|---|---|
| medium | light, followed backwards through the Kerr metric, in 64-bit floating point |
| spin | a = 0.998 |
| camera | 60 M from the hole, 80° from the spin axis |
| disk | from 1.24 M, the innermost stable orbit, to 22 M |
| colour | natural |
| frame | 1728 × 1117 here, the shape of the screen it was made on. 3456 × 2234 and 7680 × 4320 in the release |
| cost | 164.5 million rays at 7680 × 4320 |
| edition | unlimited. every copy is the original: the same numbers always give the same image |

## detail

<a href="detail.png"><img src="detail.png" width="100%" alt="the last possible speed, detail"></a>

*the last possible speed*, detail. a window of 1200 × 800 at 100% of the 7680 × 4320 render, chosen where the
image is busiest.

## in motion

[*the last possible speed*, the film](the-last-possible-speed.mov): 30 seconds at 3456 × 2234, looping. the rays are traced once.
then each frame only moves the gas, every radius at its own orbital speed, and the last frame leads
back into the first. nobody will notice the seam, and a test makes sure of it.

## marginalia

- the inner edge of the disk moves in from 6 M to 1.24 M. the gas lives dangerously close, and it is brighter for it.
- the shadow is no longer round: it is flattened on the side that turns towards you. the spin is written into its outline.
- natural colour: a blackbody at the temperature of the gas, seen through g. no palette was involved.
- 0.998 is not 1 for roughly the same reason a progress bar waits at 99%.
- a spinning hole drags space around with it. the code calls the camera a ZAMO, an observer with zero angular momentum: the only one in the room not spinning, and still being dragged.

## to make it again

```sh
horizon draw 6 out --size 8k --rays 12
```

[the experiment, in the lab notebook](../../lab/README.md#06--the-last-possible-speed) · [all twelve](../README.md)
