<a href="light-from-the-sky.png"><img src="light-from-the-sky.png" width="100%" alt="light from the sky: from above, at an angle"></a>

# light from the sky

**no. 04** · 2026 · gold

*from above, at an angle.*

the author's favourite. the other eleven were told the order is alphabetical. it is not.

seen from 32° above the disk, so the disk shows most of its face, and the light from its far side
climbs over the shadow like a second horizon. behind it is the real sky: the stars towards
Sagittarius, where the black hole at the centre of our galaxy lives.

| | |
|---|---|
| medium | light, followed backwards through the Kerr metric, in 64-bit floating point |
| spin | a = 0 |
| camera | 60 M from the hole, 58° from the spin axis |
| disk | from 6.00 M, the innermost stable orbit, to 25 M |
| colour | gold |
| frame | 1728 × 1117 here, the shape of the screen it was made on. 3456 × 2234 and 7680 × 4320 in the release |
| cost | 197.0 million rays at 7680 × 4320 |
| edition | unlimited. every copy is the original: the same numbers always give the same image |

## detail

<a href="detail.png"><img src="detail.png" width="100%" alt="light from the sky, detail"></a>

*light from the sky*, detail. a window of 1200 × 800 at 100% of the 7680 × 4320 render, chosen where the
image is busiest.

## in motion

[*light from the sky*, the film](light-from-the-sky.mov): 30 seconds at 3456 × 2234, looping. the rays are traced once.
then each frame only moves the gas, every radius at its own orbital speed, and the last frame leads
back into the first. nobody will notice the seam, and a test makes sure of it.

## marginalia

- the title is literal. every star in the background is in the Hipparcos catalogue, at its measured position, moved by the hole. some appear twice. the catalogue has no entry for that.
- the texture of the gas is invented, and so is the gold. its speed is not. every ring of it turns at its own orbital speed.
- light that grazes the hole arrives late, bent, and shifted bluer or redder. it is not lying. it is relativistic.
- a favourite is not a bug. it is an undocumented feature.
- if you are reading this on the screen it was made on, you are looking at it at exactly its shape. that is not a coincidence.

## to make it again

```sh
horizon draw 4 out --size 8k --rays 12
```

[the experiment, in the lab notebook](../../lab/README.md#04--light-from-the-sky) · [all twelve](../README.md)
