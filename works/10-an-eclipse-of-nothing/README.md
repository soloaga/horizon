<a href="an-eclipse-of-nothing.png"><img src="an-eclipse-of-nothing.png" width="100%" alt="an eclipse of nothing: far away, almost alone"></a>

# an eclipse of nothing

**no. 10** · 2026 · blue

*far away, almost alone.*

far away, 120 M, small in a wide field of stars. this is closer to how real black holes are seen:
in 2019 and 2022 the Event Horizon Telescope showed the shadows of M87* and Sagittarius A*, using
telescopes spread across the Earth.

this one used a laptop. the laptop got the easier job.

| | |
|---|---|
| medium | light, followed backwards through the Kerr metric, in 64-bit floating point |
| spin | a = 0 |
| camera | 120 M from the hole, 81° from the spin axis |
| disk | from 6.00 M, the innermost stable orbit, to 25 M |
| colour | blue |
| frame | 1728 × 1117 here, the shape of the screen it was made on. 3456 × 2234 and 7680 × 4320 in the release |
| cost | 44.3 million rays at 7680 × 4320 |
| edition | unlimited. every copy is the original: the same numbers always give the same image |

## detail

<a href="detail.png"><img src="detail.png" width="100%" alt="an eclipse of nothing, detail"></a>

*an eclipse of nothing*, detail. a window of 1200 × 800 at 100% of the 7680 × 4320 render, chosen where the
image is busiest.

## in motion

[*an eclipse of nothing*, the film](an-eclipse-of-nothing.mov): 30 seconds at 3456 × 2234, looping. the rays are traced once.
then each frame only moves the gas, every radius at its own orbital speed, and the last frame leads
back into the first. nobody will notice the seam, and a test makes sure of it.

## marginalia

- an eclipse needs something in front. here the thing in front is the absence of everything.
- most of the frame is empty, and empty sky costs one ray a pixel. all of it at 7680 × 4320 took 44.3 million rays. the universe should be this efficient.
- whitespace is a design decision. in this case, blackspace.
- a small shadow in a big sky is still the same shadow. its radius, as light sees it, is about 5.2 M from any distance. how big it looks is up to the frame.
- if the image looks empty, it is working.

## to make it again

```sh
horizon draw 10 out --size 8k --rays 12
```

[the experiment, in the lab notebook](../../lab/README.md#10--an-eclipse-of-nothing) · [all twelve](../README.md)
