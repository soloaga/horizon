<a href="the-first-portrait-1979.png"><img src="the-first-portrait-1979.png" width="100%" alt="the first portrait, 1979: after the first computed image of a black hole, 1979"></a>

# the first portrait, 1979

**no. 08** · 2026 · silver

*after the first computed image of a black hole, 1979.*

after Jean-Pierre Luminet, who in 1979 computed the first image of a black hole with its disk on an
IBM 7040, and drew the result by hand, dot by dot, in ink.

smooth gas, no texture, no stars, as in the original. the only thing added is 47 years.

| | |
|---|---|
| medium | light, followed backwards through the Kerr metric, in 64-bit floating point |
| spin | a = 0 |
| camera | 60 M from the hole, 80° from the spin axis |
| disk | from 6.00 M, the innermost stable orbit, to 32 M |
| colour | silver |
| frame | 1728 × 1117 here, the shape of the screen it was made on. 3456 × 2234 and 7680 × 4320 in the release |
| cost | 221.3 million rays at 7680 × 4320 |
| edition | unlimited. every copy is the original: the same numbers always give the same image |

## detail

<a href="detail.png"><img src="detail.png" width="100%" alt="the first portrait, 1979, detail"></a>

*the first portrait, 1979*, detail. a window of 1200 × 800 at 100% of the 7680 × 4320 render, chosen where the
image is busiest.

## marginalia

- in 1979, a typo in the program cost a stack of punched cards. today it costs a red underline. the physics has not changed at all, which is the point of physics.
- silver, because it is the nearest thing in the set to ink on paper.
- the original did not need a GPU, a cloud or a dependency. neither does this one: the CPU, 64-bit floats, and one library to write png files.
- it is a homage, not a copy. a copy would need his ink.
- no film: smooth gas turning looks exactly like smooth gas standing still. we rendered 900 frames to find that out. they were all the same frame.
- tracing it at 7680 × 4320 took 221.3 million rays and 50.7 seconds, in the run that made the detail above. the laptop has asked for a holiday. the request is pending.

## to make it again

```sh
horizon draw 8 out --size 8k --rays 12
```

[the experiment, in the lab notebook](../../lab/README.md#08--the-first-portrait-1979) · [all twelve](../README.md)
