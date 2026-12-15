# the works

twelve works. each one is an image, a detail at full resolution, and a label. the labels are the
only place in this repository where the jokes outnumber the equations. the numbers on them are
still exact: [`tests/works.rs`](../tests/works.rs) checks the spin, the camera, the disk, the colour
and the command of each one against the code.

| no. | work | colour | what it shows |
|---:|---|---|---|
| 01 | [*a door that opens one way*](01-a-door-that-opens-one-way/README.md) | natural | a black hole that does not spin, and its disk |
| 02 | [*too close to forget*](02-too-close-to-forget/README.md) | gold | the same one, up close |
| 03 | [*the horizon, sideways*](03-the-horizon-sideways/README.md) | silver | almost level with the disk |
| 04 | [*light from the sky*](04-light-from-the-sky/README.md) | gold | from above, at an angle |
| 05 | [*every circle comes back*](05-every-circle-comes-back/README.md) | blue | down the axis: rings inside rings |
| 06 | [*the last possible speed*](06-the-last-possible-speed/README.md) | natural | spinning at 99.8% of the limit |
| 07 | [*against the turning*](07-against-the-turning/README.md) | blue | the disk turns against the hole |
| 08 | [*the first portrait, 1979*](08-the-first-portrait-1979/README.md) | silver | after the first computed image of a black hole, 1979 |
| 09 | [*the sky, folded*](09-the-sky-folded/README.md) | natural | no disk: only bent starlight |
| 10 | [*an eclipse of nothing*](10-an-eclipse-of-nothing/README.md) | blue | far away, almost alone |
| 11 | [*the shore*](11-the-shore/README.md) | gold | standing at the edge of the disk |
| 12 | [*the grammar of a disk*](12-the-grammar-of-a-disk/README.md) | silver | the disk as geometry: polar graph paper |

## how to read a label

- **spin.** `a` goes from 0, a hole that does not turn, to 1, the fastest a hole can turn. a minus
  sign means it turns against its disk.
- **M.** the mass of the hole, used as a ruler. it is the only ruler that never needs calibrating,
  because it is the thing being measured.
- **camera.** how far away it stands, and how far from the spin axis it looks: 0° is straight down
  the axis, 90° is level with the disk.
- **disk.** where the gas begins and ends. it begins at the innermost stable orbit: any closer and
  an orbit is no longer stable, and the gas falls in.
- **colour.** `natural` is a blackbody, seen through the shift of light by motion and gravity. blue,
  gold and silver are chosen: the brightness is physical, the hue is not. one colour each. a
  painting does not come in four flavours.
- **edition.** unlimited, and every copy is the original. in art that is a scandal. in software it
  is called determinism.

the full sizes, 3456 × 2234 and 7680 × 4320, are in the release. how each one was found is in
[the lab notebook](../lab/README.md).
