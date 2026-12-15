<a href="the-shore.png"><img src="the-shore.png" width="100%" alt="the shore: standing at the edge of the disk"></a>

# the shore

**no. 11** · 2026 · gold

*standing at the edge of the disk.*

the camera stands 24 M from the hole, just past the outer edge of the disk, almost level with it.
the gas starts a short walk away and runs in to 6 M, where orbits stop being an option, like a beach at low tide,
except that this tide only goes in.

| | |
|---|---|
| medium | light, followed backwards through the Kerr metric, in 64-bit floating point |
| spin | a = 0 |
| camera | 24 M from the hole, 84.5° from the spin axis |
| disk | from 6.00 M, the innermost stable orbit, to 23 M |
| colour | gold |
| frame | 1728 × 1117 here, the shape of the screen it was made on. 3456 × 2234 and 7680 × 4320 in the release |
| cost | 323.0 million rays at 7680 × 4320 |
| edition | unlimited. every copy is the original: the same numbers always give the same image |

## detail

<a href="detail.png"><img src="detail.png" width="100%" alt="the shore, detail"></a>

*the shore*, detail. a window of 1200 × 800 at 100% of the 7680 × 4320 render, chosen where the
image is busiest.

## in motion

[*the shore*, the film](the-shore.mov): 30 seconds at 3456 × 2234, looping. the rays are traced once.
then each frame only moves the gas, every radius at its own orbital speed, and the last frame leads
back into the first. nobody will notice the seam, and a test makes sure of it.

## marginalia

- the thin bright line around the top and the sides of the shadow is the photon ring: light that circled the hole before it found the camera. below, the disk covers it. it is in the detail above, bottom left.
- at 24 M a clock runs about 4% slow: while a minute passes far away, about 57.4 seconds pass here. deadlines arrive later. management has been informed.
- the camera is not orbiting. it hangs still, held in place by an engine nobody built. physics allows it; engineering would like a word.
- tracing it at 7680 × 4320 took 323.0 million rays and 84.4 seconds, in the run that made the detail above. the laptop has asked for a holiday. the request is pending.
- gold, as in sand, if sand were hot enough to glow in X-rays.

## to make it again

```sh
horizon draw 11 out --size 8k --rays 12
```

[the experiment, in the lab notebook](../../lab/README.md#11--the-shore) · [all twelve](../README.md)
