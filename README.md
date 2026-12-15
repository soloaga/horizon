<img src=".github/readme/cover.png" width="100%" alt="a door that opens one way: a black hole that does not spin, and its disk">

<p align="center"><picture><source media="(prefers-color-scheme: dark)" srcset=".github/readme/type/title-dark.svg"><img src=".github/readme/type/title-light.svg" height="110" alt="horizon: black holes, one light ray at a time"></picture></p>

<p align="center">
  <a href="#the-works">the works</a> ·
  <a href="#the-physics">the physics</a> ·
  <a href="#performance">performance</a> ·
  <a href="#getting-started">getting started</a> ·
  <a href="works/README.md">the labels</a> ·
  <a href="lab/README.md">the lab</a>
</p>

a renderer for spinning black holes, written from scratch in Rust. every pixel follows a ray of
light backwards from the camera, along the exact path that general relativity gives it, through a
disk of hot gas, to the real stars behind it.

nothing is drawn by hand. the shadow, the rings and the bright side come out of the equations. the
texture of the gas, the clouds of the milky way and the hues do not, and [the physics](#the-physics) says which is which. it
started as a question on a slow day. the slow day is still pending.

<a href="works/04-light-from-the-sky/README.md"><img src=".github/readme/cards/light-from-the-sky.png" width="100%" alt="light from the sky: a black hole seen from above, at an angle"></a>
<p align="center"><sub>04 · <i>light from the sky</i></sub></p>

## the works

twelve works. each one is a short list of numbers in [`src/scenes.rs`](src/scenes.rs), and the
same list always gives the same image. one colour each, and one frame: a painting does not come in
four flavours. the 8k version is wider, for screens that are not this one.

each work lives in its own folder in [`works/`](works/README.md), with its image, a detail at full
resolution and a label: what it shows, the numbers that make it, and some marginalia that the
numbers do not need. open a card to read its label.

| | | |
|:---:|:---:|:---:|
| <a href="works/01-a-door-that-opens-one-way/README.md"><img src=".github/readme/cards/a-door-that-opens-one-way.png" alt="a door that opens one way: a black hole that does not spin, and its disk"></a><br><sub>01 · <i>a door that opens one way</i></sub> | <a href="works/02-too-close-to-forget/README.md"><img src=".github/readme/cards/too-close-to-forget.png" alt="too close to forget: the same one, up close"></a><br><sub>02 · <i>too close to forget</i></sub> | <a href="works/03-the-horizon-sideways/README.md"><img src=".github/readme/cards/the-horizon-sideways.png" alt="the horizon, sideways: almost level with the disk"></a><br><sub>03 · <i>the horizon, sideways</i></sub> |
| <a href="works/04-light-from-the-sky/README.md"><img src=".github/readme/cards/light-from-the-sky.png" alt="light from the sky: from above, at an angle"></a><br><sub>04 · <i>light from the sky</i></sub> | <a href="works/05-every-circle-comes-back/README.md"><img src=".github/readme/cards/every-circle-comes-back.png" alt="every circle comes back: down the axis: rings inside rings"></a><br><sub>05 · <i>every circle comes back</i></sub> | <a href="works/06-the-last-possible-speed/README.md"><img src=".github/readme/cards/the-last-possible-speed.png" alt="the last possible speed: spinning at 99.8% of the limit"></a><br><sub>06 · <i>the last possible speed</i></sub> |
| <a href="works/07-against-the-turning/README.md"><img src=".github/readme/cards/against-the-turning.png" alt="against the turning: the disk turns against the hole"></a><br><sub>07 · <i>against the turning</i></sub> | <a href="works/08-the-first-portrait-1979/README.md"><img src=".github/readme/cards/the-first-portrait-1979.png" alt="the first portrait, 1979: after the first computed image of a black hole, 1979"></a><br><sub>08 · <i>the first portrait, 1979</i></sub> | <a href="works/09-the-sky-folded/README.md"><img src=".github/readme/cards/the-sky-folded.png" alt="the sky, folded: no disk: only bent starlight"></a><br><sub>09 · <i>the sky, folded</i></sub> |
| <a href="works/10-an-eclipse-of-nothing/README.md"><img src=".github/readme/cards/an-eclipse-of-nothing.png" alt="an eclipse of nothing: far away, almost alone"></a><br><sub>10 · <i>an eclipse of nothing</i></sub> | <a href="works/11-the-shore/README.md"><img src=".github/readme/cards/the-shore.png" alt="the shore: standing at the edge of the disk"></a><br><sub>11 · <i>the shore</i></sub> | <a href="works/12-the-grammar-of-a-disk/README.md"><img src=".github/readme/cards/the-grammar-of-a-disk.png" alt="the grammar of a disk: the disk as geometry: polar graph paper"></a><br><sub>12 · <i>the grammar of a disk</i></sub> |

| no. | work | colour | what it shows |
|---:|---|---|---|
| 01 | [*a door that opens one way*](works/01-a-door-that-opens-one-way/README.md) | natural | a black hole that does not spin, and its disk |
| 02 | [*too close to forget*](works/02-too-close-to-forget/README.md) | gold | the same one, up close |
| 03 | [*the horizon, sideways*](works/03-the-horizon-sideways/README.md) | silver | almost level with the disk |
| 04 | [*light from the sky*](works/04-light-from-the-sky/README.md) | gold | from above, at an angle |
| 05 | [*every circle comes back*](works/05-every-circle-comes-back/README.md) | blue | down the axis: rings inside rings |
| 06 | [*the last possible speed*](works/06-the-last-possible-speed/README.md) | natural | spinning at 99.8% of the limit |
| 07 | [*against the turning*](works/07-against-the-turning/README.md) | blue | the disk turns against the hole |
| 08 | [*the first portrait, 1979*](works/08-the-first-portrait-1979/README.md) | silver | after the first computed image of a black hole, 1979 |
| 09 | [*the sky, folded*](works/09-the-sky-folded/README.md) | natural | no disk: only bent starlight |
| 10 | [*an eclipse of nothing*](works/10-an-eclipse-of-nothing/README.md) | blue | far away, almost alone |
| 11 | [*the shore*](works/11-the-shore/README.md) | gold | standing at the edge of the disk |
| 12 | [*the grammar of a disk*](works/12-the-grammar-of-a-disk/README.md) | silver | the disk as geometry: polar graph paper |

what each work set out to see is in [the lab notebook](lab/README.md). the full sizes,
3456 × 2234 and 7680 × 4320, are in the release.

## at full resolution

every work has a detail: a window of 1200 × 800 from its 7680 × 4320 render, at 100%. the window
is where the image holds the most detail, found by [`examples/gallery.rs`](examples/gallery.rs).
four of them are here; the other eight are in their folders. in *the shore*, the thin line at the
bottom is the photon ring: light that went around the hole before reaching the camera.

| | |
|:---:|:---:|
| <a href="works/01-a-door-that-opens-one-way/detail.png"><img src="works/01-a-door-that-opens-one-way/detail.png" alt="a door that opens one way, detail at 100% of a 7680 × 4320 render"></a><br><sub><i>a door that opens one way</i>, detail</sub> | <a href="works/03-the-horizon-sideways/detail.png"><img src="works/03-the-horizon-sideways/detail.png" alt="the horizon, sideways, detail at 100% of a 7680 × 4320 render"></a><br><sub><i>the horizon, sideways</i>, detail</sub> |
| <a href="works/04-light-from-the-sky/detail.png"><img src="works/04-light-from-the-sky/detail.png" alt="light from the sky, detail at 100% of a 7680 × 4320 render"></a><br><sub><i>light from the sky</i>, detail</sub> | <a href="works/11-the-shore/detail.png"><img src="works/11-the-shore/detail.png" alt="the shore, detail at 100% of a 7680 × 4320 render"></a><br><sub><i>the shore</i>, detail</sub> |

## in motion

the rays are followed once. then each frame only moves the gas, at the real orbital speed of each
radius, and the last frame leads back into the first.

<img src=".github/readme/loops/a-door-that-opens-one-way.png" width="32%" alt="a door that opens one way, in motion"> <img src=".github/readme/loops/light-from-the-sky.png" width="32%" alt="light from the sky, in motion"> <img src=".github/readme/loops/every-circle-comes-back.png" width="32%" alt="every circle comes back, in motion">

the films, 30 seconds at 3456 × 2234, are in the folder of each work that moves, and in the release. three do not move. [`examples/seam.rs`](examples/seam.rs)
checks that each one loops without a cut.

## the physics

- **light.** each ray follows a null geodesic of the Kerr metric, integrated in Mino time, where
  the equations become smooth polynomials with no special cases.
- **the disk.** it starts at the innermost stable circular orbit. its brightness at each radius is
  the Page-Thorne (1974) formula.
- **motion and gravity.** one number, $g$, holds the Doppler shift and the gravitational redshift.
  brightness changes as $g^4$, so the side that comes towards the camera is brighter.
- **the sky.** the 117,955 stars of the Hipparcos catalogue, at their real positions, each moved
  and brightened by the lens.

<img src="docs/figures/rays.svg" width="49%" alt="light rays around a black hole that does not spin"> <img src="docs/figures/shadows.svg" width="49%" alt="the shadow seen from the equator, for four spins">

| part | physical | how |
|---|---|---|
| light paths, shadow, photon rings | yes | exact Kerr geodesics, in Mino time |
| where the disk starts, how bright each radius is | yes | the innermost stable orbit and Page-Thorne (1974) |
| the bright side | yes | Doppler beaming and gravity, as $g^4$ |
| the stars | yes | 117,955 stars of the Hipparcos catalogue, lensed as points |
| colour in `natural` | yes | a blackbody, seen through $g$ |
| filaments, thickness and transparency of the gas | no | a texture, moved at the real orbital speed |
| blue, gold and silver | no | the brightness is physical, the hue is not |

18 tests check the physics. most compare it with published results: the size of the shadow, the
bending of light far away, the exact edge of a spinning shadow, photon rings that shrink by
$e^{-\pi}$. the rest check the integrator against itself. 3 more check the palettes and the gas
texture. every equation, test and tolerance is in [`docs/physics.md`](docs/physics.md); a plain
version is in [`docs/explaining.md`](docs/explaining.md).

## performance

measured on an Apple M5 Pro laptop (18 CPU cores, 24 GB) with `--rays 12`, while other work
shared the machine. the time counts tracing only: the colour is developed from the same rays
afterwards.

**at 7680 × 4320**, one work at a time:

| work | time | rays |
|---|---:|---:|
| *an eclipse of nothing* | 19.8 s | 44.3 M |
| *the sky, folded* | 32.5 s | 40.4 M |
| *the horizon, sideways* | 47.0 s | 82.6 M |
| *a door that opens one way* | 59.2 s | 102.0 M |
| *the last possible speed* | 87.7 s | 164.5 M |
| *light from the sky* | 89.5 s | 197.0 M |
| *against the turning* | 93.6 s | 170.1 M |
| *the first portrait, 1979* | 112.1 s | 221.3 M |
| *the grammar of a disk* | 126.1 s | 242.3 M |
| *every circle comes back* | 155.2 s | 324.8 M |
| *the shore* | 164.5 s | 323.0 M |
| *too close to forget* | 190.2 s | 283.8 M |

the twelve add up to 19.6 minutes, between 1.2 and 2.2 million rays per second. all twelve were
traced again for the details, on 10 of the 18 cores, in 11.0 minutes, and each gave exactly
the same number of rays.

the twelve images in `works/`, at 1728 × 1117, take 70.7 s and 139 M rays together, on 10 cores.

rays go where the detail is. a pixel of empty sky keeps its single grid ray, a pixel of gas takes
`--rays`, and a pixel next to the edge of the shadow takes six times more, because the photon
rings there are thinner than a pixel. still, most rays go to the gas: *every circle comes back* and
*the shore* take the most because their gas fills most of the frame.

everything runs on the CPU in 64-bit floating point, with `std::thread` and no `unsafe` code. the
only dependency writes png files. the compiler says no before the photons do.

## getting started

you need Rust, and `ffmpeg` for films. the toolchain is pinned in `rust-toolchain.toml`.

```sh
cargo build --release --locked
./target/release/horizon list                                  # the twelve works
./target/release/horizon draw 4 out --size mac                 # one work, by its number
./target/release/horizon draw all out --size 8k --rays 12      # all of them, at 7680 × 4320
./target/release/horizon film light out/light.mov --seconds 30
cargo test --release --locked
```

- a work can be named by its number or by the start of its name: `4` and `light` are both
  *light from the sky*.
- sizes: `8k` (7680 × 4320), `mac` (3456 × 2234) and `draft` (1152 × 744). `mac` is the shape of
  the screen it was made on, and the frame of every work. `8k` is wider.
- each work draws in its own colour. `--color blue|gold|silver|natural` picks another.

everything in this readme is made by the examples:

```sh
cargo run --release --example type      # the lettering
cargo run --release --example figures   # the figures in docs/
cargo run --release --example gallery   # the works, their details, the cards and the cover
cargo run --release --example motion    # the loops
```

there is one more command. it is not in the help.

## repository layout

```
src/         the engine: geodesics, disk, sky, colour, renderer, the twelve works, the cli
examples/    everything this page shows, drawn from code
works/       the twelve works: one folder each, with the image, a detail and a label
lab/         the lab notebook: the question behind each work
.github/     the ci, and only for this page: cover, cards, loops and lettering
docs/        the physics, every equation with its test, and a plain explanation
data/        the star catalogue
tests/       checks that every image and link here exists, and that every label tells the truth
```

## license

© 2026 Luciano Soloaga. all rights reserved, with two exceptions for personal, non-commercial use:
keep the works, and build and run the code to study it. see [`LICENSE`](LICENSE). to propose a
change, read [`CONTRIBUTING.md`](CONTRIBUTING.md) first. to cite it, use
[`CITATION.cff`](CITATION.cff).

## credits

star positions, magnitudes and colours: the Hipparcos catalogue (ESA 1997), through VizieR (CDS,
Strasbourg). lettering: Instrument Serif and Host Grotesk, drawn as outlines, under the SIL Open
Font License 1.1 ([`OFL.txt`](.github/readme/type/OFL.txt)).
