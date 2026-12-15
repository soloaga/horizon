# the physics

how `horizon` turns a spinning black hole into a picture, and how each step is checked. every
equation here is the one in the code, with the file it lives in.

units are geometric: $G = c = M = 1$. lengths are in units of the mass $M$ of the hole, so the
horizon of a hole that does not spin is at $r = 2$. the spin $a$ goes from $-1$ to $1$.

## 1. spacetime

a spinning black hole is described by the Kerr metric. in Boyer-Lindquist coordinates
$(t, r, \theta, \phi)$ it uses two functions:

$$
\Sigma = r^2 + a^2 \cos^2\theta, \qquad \Delta = r^2 - 2r + a^2 .
$$

the horizon is the larger root of $\Delta = 0$: $r_+ = 1 + \sqrt{1 - a^2}$ (`src/kerr.rs`).

## 2. light rays

a ray of light has three conserved quantities besides its energy (Carter 1968). with the energy
set to 1, they are the angular momentum $\ell$ around the axis and the Carter constant $Q$.

the equations of motion separate when time is measured in Mino time $\lambda$, defined by
$d\tau = \Sigma \, d\lambda$ (Mino 2003):

$$
\left(\frac{dr}{d\lambda}\right)^2 = R(r) = \left(r^2 + a^2 - a\ell\right)^2 - \Delta \left[(\ell - a)^2 + Q\right]
$$

$$
\left(\frac{d\theta}{d\lambda}\right)^2 = \Theta(\theta) = Q - \cos^2\theta \left(\frac{\ell^2}{\sin^2\theta} - a^2\right)
$$

$$
\frac{d\phi}{d\lambda} = \frac{\ell}{\sin^2\theta} - a + \frac{a \left(r^2 + a^2 - a\ell\right)}{\Delta}
$$

$$
\frac{dt}{d\lambda} = \frac{\left(r^2 + a^2\right)\left(r^2 + a^2 - a\ell\right)}{\Delta} + a\left(\ell - a \sin^2\theta\right)
$$

### the edge of the shadow

![light rays around a black hole that does not spin](figures/rays.svg)

rays that come closer than a critical distance fall in. the edge of the shadow is made of rays that
end on unstable spherical photon orbits. Bardeen (1973) gives it exactly; `shadow_outline` in
`src/kerr.rs` draws it, and the test `kerr_shadow_matches_bardeen` finds the same edge with rays.

![the shadow seen from the equator, for four spins](figures/shadows.svg)

### variables that behave

two changes of variable make the equations easy to integrate (`src/ray.rs`).

- $w = 1/r$ maps infinity to $w = 0$, so a ray that escapes ends at a finite point.
- $u = \cos\theta$ removes the trigonometry.

then both equations become polynomials:

$$
\left(\frac{dw}{d\lambda}\right)^2 = 1 + p_2 w^2 + p_3 w^3 + p_4 w^4,
\qquad p_2 = a^2 - \ell^2 - Q, \quad p_3 = 2\left[(\ell - a)^2 + Q\right], \quad p_4 = -a^2 Q
$$

$$
\left(\frac{du}{d\lambda}\right)^2 = Q - \left(Q + \ell^2 - a^2\right) u^2 - a^2 u^4
$$

squared first-order equations have a problem: at a turning point the square root changes sign,
and a numerical method has to guess when. differentiating once removes the guess:

$$
\frac{d^2 w}{d\lambda^2} = w \left(p_2 + \tfrac{3}{2} p_3 w + 2 p_4 w^2\right),
\qquad
\frac{d^2 u}{d\lambda^2} = -u \left(Q + \ell^2 - a^2 + 2 a^2 u^2\right)
$$

these are smooth everywhere, including at turning points. the two equations are also independent
of each other, so each one is integrated on its own.

### the axis

the term $\ell / \sin^2\theta$ in $d\phi/d\lambda$ grows without bound when a ray passes close to
the axis. almost all of it is the exact derivative of an angle:

$$
\frac{\ell}{1 - u^2} = \frac{d}{d\lambda} \operatorname{atan2}\!\left(\ell u, \frac{du}{d\lambda}\right) + \frac{\ell \, a^2 u^2}{Q + a^2 u^2} .
$$

the code adds the angle in closed form and integrates only the smooth remainder (`swing` in
`src/ray.rs`). without this, the sky shows a visible seam along the axis.

### integration

- each equation is advanced with a fourth-order Runge-Kutta-Nyström step, made for $y'' = f(y)$.
- the step is constant in Mino time: $h = 0.08 / \sqrt{\ell^2 + |Q| + 9}$. Mino time already slows
  down near the hole, where the path bends most.
- inside each step the path is a quintic Hermite curve, built from value, velocity and acceleration
  at both ends.
- a crossing of the disk plane is a sign change of $u$. its exact point is the root of that curve,
  found with the Illinois method.
- $\phi$ and $t$ are integrated with Simpson's rule on the same curve.

rays are followed backwards, from the camera into the scene. a ray ends in the hole when
$r < r_+$, or in the sky when $w$ reaches 0.

## 3. the camera

the camera is a zero angular momentum observer (ZAMO): it is at rest with respect to the local
rotation of space. a pixel gives a direction in the camera's own frame, and that direction gives
$\ell$, $Q$ and the initial derivatives (`Observer::launch` in `src/ray.rs`). with

$$
A = \left(r^2 + a^2\right)^2 - a^2 \Delta \sin^2\theta, \qquad
\alpha = \sqrt{\frac{\Sigma \Delta}{A}}, \qquad
\omega = \frac{2 a r}{A},
$$

a photon with direction $(n_r, n_\theta, n_\phi)$ in that frame has

$$
p_\phi = \sqrt{\frac{A}{\Sigma}} \sin\theta \, n_\phi, \qquad
E = \alpha + \omega \, p_\phi, \qquad
\ell = \frac{p_\phi}{E}.
$$

## 4. the disk

### where it ends

the gas orbits in the equatorial plane, on circular orbits. inside the innermost stable circular
orbit (ISCO) it falls in and stops shining. Bardeen, Press and Teukolsky (1972) give it in closed
form:

$$
r_\text{isco} = 3 + Z_2 \mp \sqrt{(3 - Z_1)(3 + Z_1 + 2 Z_2)},
$$

$$
Z_1 = 1 + \left(1 - a^2\right)^{1/3}\left[(1 + a)^{1/3} + (1 - a)^{1/3}\right], \qquad
Z_2 = \sqrt{3 a^2 + Z_1^2}.
$$

### how bright each radius is

the flux follows Page and Thorne (1974), equation 15n, with $x = \sqrt{r}$ and $x_0 = \sqrt{r_\text{isco}}$
(`src/disk.rs`):

$$
F(x) \propto \frac{3}{2} \frac{1}{x^4 \left(x^3 - 3x + 2a\right)}
\left[ x - x_0 - \frac{3}{2} a \ln\frac{x}{x_0}
- \sum_{i=1}^{3} \frac{3 \left(x_i - a\right)^2}{x_i \left(x_i - x_j\right)\left(x_i - x_k\right)} \ln\frac{x - x_i}{x_0 - x_i} \right]
$$

here $x_1, x_2, x_3$ are the roots of $x^3 - 3x + 2a = 0$. far from the hole it falls as $r^{-3}$, like
a Newtonian disk.

### Doppler and gravity

the light that leaves the gas and the light that reaches the camera differ in frequency by

$$
g = \frac{\nu_\text{obs}}{\nu_\text{em}} = \frac{1}{u^t \left(1 - \Omega \ell\right)},
\qquad \Omega = \frac{1}{r^{3/2} + a},
$$

where $u^t$ is the time component of the gas velocity (`redshift` in `src/kerr.rs`). one number
holds both effects: the side that comes towards us is brighter and bluer, and everything near the
hole is dimmer and redder.

$I_\nu / \nu^3$ is conserved along a ray, so the total brightness changes as $g^4$. a blackbody
stays a blackbody, with its temperature multiplied by $g$.

the work *the grammar of a disk* draws it as polar graph paper: a spoke every 10° and a circle every
time the radius grows by about 17%. the circles are its
isoradials: each one is a single radius of the disk, seen through the lens (Luminet 1979).

![the grammar of a disk: the disk drawn as polar graph paper](../works/12-the-grammar-of-a-disk/the-grammar-of-a-disk.png)

### light that crosses the disk more than once

a ray can cross the disk plane several times. the first crossing is the direct image. the next
ones are the photon rings: images of the far side of the disk and of its underside, bent all the
way around the hole. each crossing adds its light, front to back, and the gas in front partly
hides what is behind. the edge of the gas looks darker than its face, as in a scattering
atmosphere: $I(\mu) \propto 1 + 2.06\,\mu$ (Chandrasekhar 1960).

## 5. the sky

the stars are the 117,955 stars of the Hipparcos catalogue (ESA 1997), at their real positions and
brightness, with colours from their B-V index (Ballesteros 2012). unless a work says otherwise, the
camera points at Sagittarius A*, the black hole at the centre of our galaxy.

a star is a point. lensing moves it and changes its brightness, but does not stretch it. so each
pixel asks which stars land inside its footprint in the sky, and adds them (`src/sky.rs`, after
James et al. 2015).

## 6. colour

- **natural colour.** a blackbody at temperature $T$ goes through Planck's law, the CIE 1931
  observer (in the fit by Wyman, Sloan and Shirley 2013) and the sRGB matrix (`src/color.rs`).
- **palettes.** blue, gold and silver map the same brightness to a monotone curve between dark and
  light (Fritsch and Carlson 1980). they are an artistic choice: the brightness is physical, the
  hue is not.

## what is physics and what is art

| part | physical | notes |
|---|---|---|
| ray paths, shadow, photon rings | yes | exact Kerr geodesics |
| where the disk starts and how bright each radius is | yes | ISCO and Page-Thorne |
| Doppler beaming and gravitational redshift | yes | $g$ and $g^4$ |
| positions and brightness of the stars | yes | Hipparcos |
| colour in `natural` | yes | blackbody seen through $g$ |
| filaments in the gas | no | a texture stretched by the real orbital speed of each radius |
| thickness and transparency of the gas | no | chosen so the rings stay visible |
| Milky Way | partly | the band is in its real place; its clouds are noise |
| blue, gold and silver palettes | no | artistic |
| glow around bright light and film grain | no | photographic look |

## how it is checked

`cargo test --release` runs these checks against known results. if one fails, the universe is
fine. the code is not.

| test | compared with | tolerance |
|---|---|---|
| `known_orbits` | ISCO, photon orbit and horizon for $a = -1, 0, 0.998, 1$ | $10^{-12}$ to $10^{-4}$ |
| `isco_is_the_energy_minimum` | the ISCO is where the orbital energy has its minimum | $10^{-6}$ |
| `efficiency` | radiative efficiency 5.72% at $a = 0$ and 32.1% at $a = 0.998$ | $10^{-9}$, $10^{-3}$ |
| `slow_spin_shadow_is_round` | the shadow of a slow hole has radius $\sqrt{27}$ | $2 \times 10^{-3}$ |
| `null_condition_holds_at_launch` | every ray leaves the camera at the speed of light | $10^{-12}$ |
| `schwarzschild_shadow` | the shadow size seen from $r$: $\sin\psi = \sqrt{27}\sqrt{1 - 2/r}/r$ (Synge 1966) | $2 \times 10^{-6}$ relative |
| `weak_deflection` | bending angle $4/b + 15\pi/4b^2 + 128/3b^3$ (Keeton and Petters 2005) | $3 \times 10^{-4}$ relative |
| `kerr_shadow_matches_bardeen` | the edge of the shadow at $a = 0.95$, measured with rays, against Bardeen (1973) | $3 \times 10^{-3}$ |
| `step_converges` | 400 rays: a step four times smaller moves the disk crossing less than $10^{-4}$ | $10^{-4}$ |
| `the_axis_leaves_no_seam` | two rays a hair apart, on both sides of the axis, land in the same place | $10^{-5}$ |
| `photon_rings_shrink_by_exp_pi` | each photon ring is $e^{-\pi}$ times thinner than the last | 1% to 3% |
| `closed_form_matches_the_integral` | the Page-Thorne closed form against direct integration of its definition | $2 \times 10^{-3}$ |
| `schwarzschild_peak` | the flux of a hole that does not spin peaks at $r = 9.55$ | 0.02 |
| `far_field_is_newtonian` | the flux falls as $r^{-3}$ far away | $10^{-3}$ |
| `blackbody_chromaticity` | chromaticity of a blackbody at 2856, 6500 and 10000 K | $4 \times 10^{-3}$ in $x$ and $y$ |
| `sun_temperature_from_its_index` | the Sun's B-V of 0.65 gives 5770 K | 60 K |
| `sirius_is_the_brightest` | the brightest star in the catalogue is Sirius, at its position | 0.01° |
| `flux_is_conserved` | the light of Sirius spread over many pixels adds up to its magnitude | 2% |
| `the_ring_closes_and_the_loop_too` | the gas texture joins at $\phi = 2\pi$, and the last frame of a film meets the first | $10^{-9}$, $10^{-3}$ |
| `average_is_close_to_one` | the texture does not change the mean brightness of the disk | 20% |
| `palettes_start_and_end_where_they_should` | the blue palette starts at its dark colour and ends at white | $10^{-3}$ |

## references

- Bardeen, J. M., Press, W. H. and Teukolsky, S. A. (1972). Rotating black holes: locally
  nonrotating frames, energy extraction, and scalar synchrotron radiation. *ApJ* 178, 347.
- Bardeen, J. M. (1973). Timelike and null geodesics in the Kerr metric. In *Black Holes*, Les
  Houches.
- Ballesteros, F. J. (2012). New insights into black bodies. *EPL* 97, 34008.
- Carter, B. (1968). Global structure of the Kerr family of gravitational fields. *Phys. Rev.* 174,
  1559.
- Chandrasekhar, S. (1960). *Radiative Transfer*. Dover.
- ESA (1997). The Hipparcos and Tycho Catalogues. ESA SP-1200.
- Fritsch, F. N. and Carlson, R. E. (1980). Monotone piecewise cubic interpolation. *SIAM J.
  Numer. Anal.* 17, 238.
- James, O., von Tunzelmann, E., Franklin, P. and Thorne, K. S. (2015). Gravitational lensing by
  spinning black holes in astrophysics, and in the movie Interstellar. *Class. Quantum Grav.* 32,
  065001.
- Keeton, C. R. and Petters, A. O. (2005). Formalism for testing theories of gravity using lensing
  by compact objects. *Phys. Rev. D* 72, 104006.
- Luminet, J.-P. (1979). Image of a spherical black hole with thin accretion disk. *A&A* 75, 228.
- Mino, Y. (2003). Perturbative approach to an orbit in Kerr spacetime. *Phys. Rev. D* 67, 084027.
- Page, D. N. and Thorne, K. S. (1974). Disk-accretion onto a black hole. *ApJ* 191, 499.
- Synge, J. L. (1966). The escape of photons from gravitationally intense stars. *MNRAS* 131, 463.
- Wyman, C., Sloan, P.-P. and Shirley, P. (2013). Simple analytic approximations to the CIE XYZ
  color matching functions. *JCGT* 2(2).
