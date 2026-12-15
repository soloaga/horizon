<a href="too-close-to-forget.png"><img src="too-close-to-forget.png" width="100%" alt="too close to forget: the same one, up close"></a>

# too close to forget

**no. 02** · 2026 · gold

*the same one, up close.*

the same hole as no. 01, framed tighter. the camera barely moved: still 60 M away, one degree
closer to the plane of the disk. only the frame got braver.

zoom is not travel. ask anyone who tried to reach the moon with a longer lens.

| | |
|---|---|
| medium | light, followed backwards through the Kerr metric, in 64-bit floating point |
| spin | a = 0 |
| camera | 60 M from the hole, 82° from the spin axis |
| disk | from 6.00 M, the innermost stable orbit, to 25 M |
| colour | gold |
| frame | 1728 × 1117 here, the shape of the screen it was made on. 3456 × 2234 and 7680 × 4320 in the release |
| cost | 283.8 million rays at 7680 × 4320 |
| edition | unlimited. every copy is the original: the same numbers always give the same image |

## detail

<a href="detail.png"><img src="detail.png" width="100%" alt="too close to forget, detail"></a>

*too close to forget*, detail. a window of 1200 × 800 at 100% of the 7680 × 4320 render, chosen where the
image is busiest.

## in motion

[*too close to forget*, the film](too-close-to-forget.mov): 30 seconds at 3456 × 2234, looping. the rays are traced once.
then each frame only moves the gas, every radius at its own orbital speed, and the last frame leads
back into the first. nobody will notice the seam, and a test makes sure of it.

## marginalia

- the gold is chosen, the brightness is not. gold, because it is the only colour that makes curved spacetime look expensive.
- the bright side is the gas coming towards you. relativity calls it Doppler beaming. the code calls it `g.powi(4)`, which is less poetic and more correct.
- the thin line hugging the shadow is light that went around the hole once before it reached you. some went around twice. it is in there. it is just very small.
- whether anything that falls in is truly forgotten is still argued: the information paradox, open since 1976, depending on whom you ask and how much coffee they have had.
- magnification is free. resolution is not: the full 7680 × 4320 is in the release.

## to make it again

```sh
horizon draw 2 out --size 8k --rays 12
```

[the experiment, in the lab notebook](../../lab/README.md#02--too-close-to-forget) · [all twelve](../README.md)
