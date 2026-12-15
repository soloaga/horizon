# the lab

a notebook. it is kept like a real one: a question, a setup, what came out. it is not a real
laboratory. it is one laptop and a lot of curiosity, and it was all done for fun.

## how it started

one day i was thinking about something else entirely, i don't remember what, and out of nowhere i
wanted to know how a black hole actually works. not the drawing. the thing itself: where the light
goes, why one side is brighter, what the ring is.

then the equations. then the numbers to check the equations. then a renderer to check the numbers.
then twelve experiments, to see what the renderer could show. that is what this folder is.

## what is here

```
lab/
└── README.md        this notebook

works/
└── 01-a-door-that-opens-one-way/ … 12-the-grammar-of-a-disk/
                     what each experiment made: the image, a detail and its label
```

the notebook keeps the questions. the works keep the answers: each experiment links to its own.
each one has one colour, the one it was made in. the full sizes, up to 7680 × 4320, and the films
are in the release. to make any of them again:

```sh
cargo run --release --example gallery works
./target/release/horizon draw <number> out --size 8k --rays 12
```

## the apparatus

- one laptop: Apple M5 Pro, 18 CPU cores, 24 GB.
- one program: [`horizon`](../src), Rust, 64-bit floating point, no GPU.
- one sky: the 117,955 stars of the Hipparcos catalogue.
- the method: every ray of light is followed backwards, from the camera to wherever it came from.
  the physics, with every equation and its test, is in [`docs/physics.md`](../docs/physics.md).

unless an experiment says otherwise, the hole does not spin ($a = 0$), the camera is 60 masses
away, 81° from the axis, and the disk reaches out to 25 masses.

## the experiments

### 01 · a door that opens one way

**question.** what does the simplest black hole look like, with nothing changed?

**setup.** the defaults. no spin, camera 81° from the axis. natural colour: a blackbody, seen
through the shift of its light.

**result.** the disk starts at $r = 6$, the innermost stable orbit for a hole that does not spin.
the far side of the disk shows above and below the shadow: its light bends over the hole. one
side is brighter, because its gas moves towards the camera.

[the work, its detail and its label](../works/01-a-door-that-opens-one-way/README.md)

### 02 · too close to forget

**question.** what is left when the frame is mostly hole?

**setup.** the same hole, framed close: size 0.29, camera 82° from the axis, turned 9°. gold.

**result.** the disk fills the frame. below the shadow, the far side of the disk shows a second
time, as a smaller loop: light that went under the hole.

[the work, its detail and its label](../works/02-too-close-to-forget/README.md)

### 03 · the horizon, sideways

**question.** what happens almost level with the disk?

**setup.** camera 88.6° from the axis, turned −6°. silver.

**result.** the disk in front becomes a thin line. the one behind does not: lensing lifts it
into an arch above the shadow and a smaller one below.

[the work, its detail and its label](../works/03-the-horizon-sideways/README.md)

### 04 · light from the sky

**question.** what does it look like from above, at an angle?

**setup.** camera 58° from the axis, turned 16°. gold.

**result.** the disk opens into an ellipse, and the image of its far side shrinks. the shadow
stays round: from far away, a hole that does not spin casts a round shadow from every side.

[the work, its detail and its label](../works/04-light-from-the-sky/README.md)

### 05 · every circle comes back

**question.** what is seen looking almost down the axis?

**setup.** camera 17° from the axis. blue.

**result.** rings inside rings. each one is light that went half a turn more around the hole, and
each is about $e^{\pi} \approx 23$ times thinner than the last. the test `photon_rings_shrink_by_exp_pi`
checks that number.

[the work, its detail and its label](../works/05-every-circle-comes-back/README.md)

### 06 · the last possible speed

**question.** what changes when the hole spins almost as fast as it can?

**setup.** spin $a = 0.998$, camera 80° from the axis, disk out to 22 masses, a 7000 K disk.
natural colour.

**result.** the innermost stable orbit moves in, from $r = 6$ to $r \approx 1.24$. the side of the
disk that comes towards the camera is far brighter. the shadow flattens on the side that turns
with the hole, because light that turns with it can get closer before it is lost.

[the work, its detail and its label](../works/06-the-last-possible-speed/README.md)

### 07 · against the turning

**question.** what if the disk turns the other way?

**setup.** spin $a = -0.95$: the disk orbits against the hole. camera 76° from the axis, disk out
to 28 masses. blue.

**result.** the innermost stable orbit moves out, to $r \approx 8.86$. the gap between the shadow
and the inner edge of the disk is wider than in 01.

[the work, its detail and its label](../works/07-against-the-turning/README.md)

### 08 · the first portrait, 1979

**question.** what did the first computed image of a black hole show?

**setup.** after Luminet (1979): a smooth disk with no filaments, no stars, camera 80° from the
axis, disk out to 32 masses. silver.

**result.** the same shape, with today's rays. Luminet drew it by hand from his calculations.
this one is computed pixel by pixel.

[the work, its detail and its label](../works/08-the-first-portrait-1979/README.md)

### 09 · the sky, folded

**question.** what does a black hole do with no disk at all?

**setup.** no disk. camera 40 masses away, pointed at a field of the Milky Way. natural colour.

**result.** the Milky Way wraps around a dark disc, and a thin ring marks its edge. a star near
the edge shows up more than once: one image on each side of the hole.

[the work, its detail and its label](../works/09-the-sky-folded/README.md)

### 10 · an eclipse of nothing

**question.** how small is it from far away?

**setup.** camera 120 masses away, size 0.034, off centre. blue.

**result.** almost nothing: a small hole and its disk, in a field of real stars.

[the work, its detail and its label](../works/10-an-eclipse-of-nothing/README.md)

### 11 · the shore

**question.** what does it look like from close to the edge of the disk?

**setup.** camera 24 masses away, 84.5° from the axis, disk out to 23 masses. gold.

**result.** the near disk stretches across the frame like a coast. the far side rises behind the
shadow.

[the work, its detail and its label](../works/11-the-shore/README.md)

### 12 · the grammar of a disk

**question.** where does each part of the disk end up in the picture?

**setup.** the disk drawn as polar graph paper instead of gas. camera 78° from the
axis, disk out to 30 masses, no stars. silver.

**result.** every circle is one radius of the disk, seen through the lens: its isoradial. the
straight lines of the grid come back bent, and the far side of every circle passes over the hole.

[the work, its detail and its label](../works/12-the-grammar-of-a-disk/README.md)

## open questions

- what does the hole look like from inside the innermost stable orbit?
- how does the picture change when the disk is thick?
- what does it sound like? (nothing reaches us as sound. space is too empty to carry it.)
