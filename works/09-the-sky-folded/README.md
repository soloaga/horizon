<a href="the-sky-folded.png"><img src="the-sky-folded.png" width="100%" alt="the sky, folded: no disk: only bent starlight"></a>

# the sky, folded

**no. 09** · 2026 · natural

*no disk: only bent starlight.*

no gas, no disk, nothing glowing: only the hole and the sky behind it. the milky way near the shadow is
stretched into arcs, and some stars appear twice, once on each side. each copy is still a point:
a lens moves a star, it does not smear it.

gravity is a lens that cannot be cleaned, focused or taken off.

| | |
|---|---|
| medium | light, followed backwards through the Kerr metric, in 64-bit floating point |
| spin | a = 0 |
| camera | 40 M from the hole, 81° from the spin axis |
| disk | none |
| colour | natural |
| frame | 1728 × 1117 here, the shape of the screen it was made on. 3456 × 2234 and 7680 × 4320 in the release |
| cost | 40.4 million rays at 7680 × 4320 |
| edition | unlimited. every copy is the original: the same numbers always give the same image |

## detail

<a href="detail.png"><img src="detail.png" width="100%" alt="the sky, folded, detail"></a>

*the sky, folded*, detail. a window of 1200 × 800 at 100% of the 7680 × 4320 render, chosen where the
image is busiest.

## marginalia

- in 1919, during a solar eclipse, Eddington's expedition measured starlight bending around the Sun, close to the 1.75 arcseconds Einstein had predicted. here the bending is much stronger. there was no expedition. there was a `for` loop.
- the darkest thing in the picture is the only thing that is not there.
- 117,955 stars, and none of them were consulted.
- no film: with no disk there is nothing here that moves. the stars are not going anywhere either. they are stars.
- a black hole with no disk is the usual case: most of them are not eating anything. this one is between meals.
- Hawking radiation makes a hole as heavy as the Sun glow at about 60 billionths of a kelvin, colder than the empty space around it. the render ignores it. so, for now, does every telescope.

## to make it again

```sh
horizon draw 9 out --size 8k --rays 12
```

[the experiment, in the lab notebook](../../lab/README.md#09--the-sky-folded) · [all twelve](../README.md)
