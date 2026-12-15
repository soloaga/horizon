# explaining horizon

a short guide to talking about this project: one minute, five minutes, and the questions people ask.

## in one minute

> a black hole bends light so much that you cannot draw it with straight lines. so i follow each
> ray of light, one per pixel, backwards from the camera through curved spacetime. where a ray
> crosses the disk of hot gas, i ask how bright that gas is and how much its light was shifted by
> motion and by gravity. where it escapes, i look up which real stars are behind it. it is written
> from scratch in Rust, in 64-bit floating point, and 18 tests check the physics, most of them against published results.

## in five minutes

1. **the problem.** near a black hole, light does not travel in straight lines. a normal renderer
   assumes it does, so it cannot draw one.
2. **the physics.** a spinning black hole is described by the Kerr metric. a ray of light in it has
   conserved quantities, so its path follows from a few equations. i rewrite them with $1/r$ and
   $\cos\theta$, and in Mino time, so they become smooth polynomials with no special cases.
3. **the numerics.** each ray is integrated with a fourth-order Runge-Kutta-Nyström step. between
   steps the path is a quintic curve, so i can find exactly where it crosses the disk.
4. **the disk.** it starts at the innermost stable orbit. its brightness at each radius is the
   Page-Thorne formula. the side coming towards you is brighter and bluer: that is one number,
   $g$, raised to the fourth power.
5. **the sky.** 117,955 real stars from the Hipparcos catalogue, each one moved and brightened by
   the lens.
6. **the proof.** tests compare it with known results: the size of the shadow, the bending of
   light far away, the exact edge of a spinning shadow, and photon rings that shrink by $e^{-\pi}$.

## questions people ask

**is this a simulation?**
the light paths, the shadow, the rings, the brightness of the disk and the stars are physics. the
filaments in the gas and the colour palettes are artistic. [`physics.md`](physics.md) has a table
of which is which.

**why is one side brighter?**
the gas on that side moves towards you at a good fraction of the speed of light. its light is
compressed and beamed forward. gravity dims everything near the hole a little more.

**what is the thin bright ring?**
light that went all the way around the hole before reaching the camera. there are infinitely many
such rings, each about 23 times thinner than the last ($e^{\pi} \approx 23$).

**why does the top of the disk appear above the hole?**
that is the far side of the disk. its light goes over the top of the hole and comes down towards you.
the hole is not hiding it. it shows you both of its faces.

**how do you know it is right?**
18 tests. most compare a number from the renderer with a published result, and fail if they
differ by more than a set tolerance. the rest check the integrator against itself: a smaller step,
a ray on each side of the axis, a closed form against its integral. 3 more check the palettes and
the gas texture, which are not physics.

**why rust?**
speed without a garbage collector, threads without data races, and no `unsafe` code. the only
dependency writes PNG files.

**why not the GPU?**
everything is in 64-bit floating point, which laptop GPUs run slowly or not at all, and the tests
are written against that precision. the CPU version is also simpler to check. a GPU port is possible.

**how long does it take?**
between 20 seconds and about 3 minutes per 8K image on a laptop. the table is in the readme.
