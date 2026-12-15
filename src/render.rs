//! From a scene to the light of every pixel.

use crate::color::Blackbody;
use crate::disk::Flux;
use crate::gas::Gas;
use crate::kerr;
use crate::noise::smoothstep;
use crate::ray::{self, End, MAX_HITS, Observer, Trace};
use crate::sky::{self, Sky, V3};
use std::f64::consts::PI;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::sync::{Mutex, mpsc};

/// A scene. Angles in degrees, distances in units of M.
#[derive(Clone, Copy, Debug)]
pub struct Scene {
    pub spin: f64,
    pub distance: f64,
    /// Inclination: 0 looks down the axis, 90 along the disk plane.
    pub inclination: f64,
    pub roll: f64,
    /// Where the centre lands, as a fraction of width and height.
    pub center: (f64, f64),
    /// Radius of the non-spinning shadow, as a fraction of the shorter side.
    pub size: f64,
    pub inner: f64,
    pub outer: f64,
    /// Opacity of the disk seen face on.
    pub depth: f64,
    pub gas: Gas,
    /// Peak temperature of the gas, in kelvin, for the natural colour.
    pub kelvin: f64,
    pub exposure: f64,
    pub gamma: f64,
    pub stars: f64,
    pub milky: f64,
    /// Where the camera points: right ascension, declination and roll.
    pub target: (f64, f64, f64),
    pub disk: bool,
    /// Draws the coordinate grid of the disk instead of gas.
    pub mesh: bool,
    pub accent: f64,
}

/// The light that reaches each pixel, before development.
pub struct Light {
    pub width: usize,
    pub height: usize,
    /// Total brightness.
    pub level: Vec<f32>,
    /// Light that went around the hole at least once more.
    pub loops: Vec<f32>,
    /// Natural colour, in linear sRGB.
    pub natural: Vec<[f32; 3]>,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Stats {
    pub rays: u64,
    pub seconds: f64,
}

/// What a new frame needs without following the rays again.
#[derive(Clone, Copy)]
struct Touch {
    r: f32,
    phi: f32,
    delay: f32,
    g: f32,
    mu: f32,
    foot: (f32, f32),
    order: u8,
}

pub struct Camera {
    pub obs: Observer,
    center: (f64, f64),
    /// Tangent per pixel.
    scale: f64,
    roll: (f64, f64),
    basis: [V3; 3],
    world: [V3; 3],
}

impl Camera {
    pub fn new(s: &Scene, w: usize, h: usize) -> Self {
        let sine = 27f64.sqrt() * (1.0 - 2.0 / s.distance).sqrt() / s.distance;
        let tangent = sine / (1.0 - sine * sine).sqrt();
        let theta = s.inclination.to_radians();
        let (st, ct) = theta.sin_cos();
        let forward = [-st, 0.0, -ct];
        let up = [-ct, 0.0, st];
        let f = sky::from_degrees(s.target.0, s.target.1);
        let east = sky::unit(sky::cross([0.0, 0.0, 1.0], f));
        let north = sky::cross(f, east);
        let (a, b) = s.target.2.to_radians().sin_cos();
        let u: V3 = std::array::from_fn(|k| north[k] * b + east[k] * a);
        Camera {
            obs: Observer { a: s.spin, r: s.distance, theta },
            center: (s.center.0 * w as f64, s.center.1 * h as f64),
            scale: tangent / (s.size * w.min(h) as f64),
            roll: s.roll.to_radians().sin_cos(),
            basis: [forward, up, sky::cross(forward, up)],
            world: [f, u, sky::cross(f, u)],
        }
    }

    fn look(&self, x: f64, y: f64) -> (f64, f64, f64) {
        let (dx, dy) = ((x - self.center.0) * self.scale, (self.center.1 - y) * self.scale);
        let (s, c) = self.roll;
        let (right, up) = (dx * c + dy * s, dy * c - dx * s);
        let k = 1.0 / (1.0 + right * right + up * up).sqrt();
        (k, right * k, up * k)
    }

    fn to_sky(&self, theta: f64, phi: f64) -> V3 {
        let ((s, c), (sp, cp)) = (theta.sin_cos(), phi.sin_cos());
        let d = [s * cp, s * sp, c];
        let p = self.basis.map(|b| sky::dot(b, d));
        std::array::from_fn(|k| p[0] * self.world[0][k] + p[1] * self.world[1][k] + p[2] * self.world[2][k])
    }
}

pub struct Renderer<'a> {
    scene: &'a Scene,
    camera: Camera,
    flux: Flux,
    body: Blackbody,
    sky: &'a Sky,
    inner: f64,
    star_size: f64,
    /// Half width of a drawn line, in pixels.
    pen: f64,
}

struct Sample {
    level: f64,
    loops: f64,
    rgb: [f64; 3],
    clear: f64,
}

const TILE: usize = 48;
const MARGIN: usize = 2;

/// A line every `step`, always equally thin on screen. It fades where lines crowd together.
fn line(x: f64, step: f64, width: f64) -> f64 {
    let d = (x / step).round() * step - x;
    // Lines packed closer than a pixel become their average, so thin rings stay whole.
    let mean = (width / step * PI.sqrt()).min(1.0);
    let packed = smoothstep(0.12, 0.45, width / step);
    (-(d / width).powi(2)).exp() * (1.0 - packed) + mean * packed
}

impl<'a> Renderer<'a> {
    pub fn new(scene: &'a Scene, sky: &'a Sky, w: usize, h: usize) -> Self {
        Renderer {
            scene,
            camera: Camera::new(scene, w, h),
            flux: Flux::new(scene.spin),
            body: Blackbody::new(scene.kelvin),
            sky,
            inner: scene.inner.max(kerr::isco(scene.spin)),
            star_size: (0.75 * w.min(h) as f64 / 2234.0).max(0.6),
            pen: (1.1 * w.min(h) as f64 / 2234.0).max(0.7),
        }
    }

    pub fn trace(&self, x: f64, y: f64) -> Trace {
        let (f, r, u) = self.camera.look(x, y);
        let (lo, hi) = if self.scene.disk { (self.inner, self.scene.outer) } else { (1e9, 1e9) };
        ray::trace(&self.camera.obs, &self.camera.obs.launch(f, r, u), lo, hi, 1.0)
    }

    fn touches(&self, t: &Trace, a: &Trace, foot: &[(f64, f64); MAX_HITS], out: &mut Vec<Touch>) -> usize {
        // A sample can miss a crossing that the pixel centre has, so footprints match by order.
        let near = |order: u8| {
            let k = a.hits[..a.n].iter().position(|h| h.order == order);
            let f = k.map_or((0.01, 0.01), |k| foot[k]);
            (f.0 as f32, f.1 as f32)
        };
        for k in 0..t.n {
            let h = t.hits[k];
            let g = kerr::redshift(self.scene.spin, h.r, t.l);
            out.push(Touch {
                r: h.r as f32,
                phi: h.phi as f32,
                delay: (h.delay - self.scene.distance) as f32,
                g: g as f32,
                mu: (g * t.q.max(0.0).sqrt() / h.r) as f32,
                foot: near(h.order),
                order: h.order,
            });
        }
        t.n
    }

    /// Adds what the disk emits at each crossing, front to back.
    fn shade(&self, hits: &[Touch], phase: f64) -> Sample {
        let s = self.scene;
        let mut o = Sample { level: 0.0, loops: 0.0, rgb: [0.0; 3], clear: 1.0 };
        for h in hits {
            let (r, g, mu) = (h.r as f64, h.g as f64, (h.mu as f64).clamp(0.02, 1.0));
            if s.mesh {
                let foot = (h.foot.0 as f64, h.foot.1 as f64);
                let ring = line(r.ln(), 0.16, foot.0 * self.pen);
                let spoke = line(h.phi as f64, PI / 18.0, foot.1 * self.pen);
                let rim = (1.0 - smoothstep(0.9, 1.0, r / s.outer)) * smoothstep(1.0, 1.02, r / self.inner);
                let e = ring.max(spoke) * rim * g.powi(3) * (self.inner / r).powf(0.6) * o.clear;
                o.level += e;
                if h.order >= 2 {
                    o.loops += e;
                }
                let c = self.body.at(s.kelvin * g);
                for (v, c) in o.rgb.iter_mut().zip(c) {
                    *v += c as f64 * ring.max(spoke) * rim * o.clear;
                }
                o.clear *= 1.0 - 0.35 * rim;
                continue;
            }
            let m = s.gas.at(
                r,
                h.phi as f64,
                kerr::omega(s.spin, r),
                -(h.delay as f64),
                (h.foot.0 as f64, h.foot.1 as f64),
                phase,
            );
            let rim = (1.0 - smoothstep(0.55, 1.0, r / s.outer)) * smoothstep(1.0, 1.02, r / self.inner);
            let cover = 1.0 - (-s.depth * rim * (0.25 + 0.75 * m) / mu).exp();
            // Limb darkening of a scattering atmosphere (Chandrasekhar 1960).
            let limb = (1.0 + 2.06 * mu) / 3.06;
            let f = self.flux.at(r) * m;
            let e = f * g.powi(4) * limb * cover * o.clear;
            o.level += e;
            if h.order >= 2 {
                o.loops += e;
            }
            let c = self.body.at(s.kelvin * f.powf(0.25) * g);
            for (v, c) in o.rgb.iter_mut().zip(c) {
                *v += c as f64 * limb * cover * o.clear;
            }
            o.clear *= 1.0 - cover;
            if o.clear < 2e-3 {
                break;
            }
        }
        o
    }

    fn background(&self, a: V3, dx: V3, dy: V3) -> (f64, [f64; 3]) {
        let s = self.scene;
        let (mut l, mut c) = (0.0, [0.0; 3]);
        if s.stars > 0.0 {
            let area = self.camera.scale * self.camera.scale;
            let (f, t) = self.sky.stars(a, dx, dy, area, self.star_size);
            // A star keeps its peak brightness at every image size.
            let k = s.stars * (self.star_size / 0.75).powi(2);
            l += f as f64 * k;
            c = t.map(|v| v as f64 * k);
        }
        if s.milky > 0.0 {
            let m = Sky::milky_way(a).map(|v| v * s.milky);
            l += 0.2126 * m[0] + 0.7152 * m[1] + 0.0722 * m[2];
            c = std::array::from_fn(|k| c[k] + m[k]);
        }
        (l, c)
    }

    /// Draws the image. `spp` is how many rays a detailed pixel takes.
    pub fn draw(&self, w: usize, h: usize, spp: usize, phase: f64) -> (Light, Stats) {
        let start = std::time::Instant::now();
        let rays = AtomicU64::new(0);
        let mut out = Light {
            width: w,
            height: h,
            level: vec![0.0; w * h],
            loops: vec![0.0; w * h],
            natural: vec![[0.0; 3]; w * h],
        };
        let (cols, rows) = (w.div_ceil(TILE), h.div_ceil(TILE));
        let next = AtomicUsize::new(0);
        let (send, take) = mpsc::channel::<(usize, Vec<Sample>)>();
        std::thread::scope(|sc| {
            for _ in 0..threads() {
                let (send, next, rays) = (send.clone(), &next, &rays);
                sc.spawn(move || {
                    loop {
                        let i = next.fetch_add(1, Ordering::Relaxed);
                        if i >= cols * rows {
                            break;
                        }
                        let (x0, y0) = (i % cols * TILE, i / cols * TILE);
                        let (tw, th) = (TILE.min(w - x0), TILE.min(h - y0));
                        let mut n = 0;
                        let v = self.tile(x0, y0, tw, th, spp, phase, &mut n);
                        rays.fetch_add(n, Ordering::Relaxed);
                        let _ = send.send((i, v));
                    }
                });
            }
            drop(send);
            for (i, v) in take {
                let (x0, y0) = (i % cols * TILE, i / cols * TILE);
                let tw = TILE.min(w - x0);
                for (k, s) in v.iter().enumerate() {
                    let j = (y0 + k / tw) * w + x0 + k % tw;
                    out.level[j] = s.level as f32;
                    out.loops[j] = s.loops as f32;
                    out.natural[j] = s.rgb.map(|v| v as f32);
                }
            }
        });
        let s = Stats { rays: rays.into_inner(), seconds: start.elapsed().as_secs_f64() };
        (out, s)
    }

    /// Rays through pixel centres, with a margin to measure changes and find edges.
    fn grid(&self, x0: usize, y0: usize, tw: usize, th: usize) -> Vec<Trace> {
        let gw = tw + 2 * MARGIN;
        (0..gw * (th + 2 * MARGIN))
            .map(|k| {
                let (x, y) = ((x0 + k % gw) as f64, (y0 + k / gw) as f64);
                self.trace(x + 0.5 - MARGIN as f64, y + 0.5 - MARGIN as f64)
            })
            .collect()
    }

    /// The pixel `(i, j)` of a tile: its rays, how many samples it takes and whether it is empty.
    fn pixel(g: &[Trace], gw: usize, i: usize, j: usize, spp: usize) -> ([&Trace; 3], usize) {
        let k = (j + MARGIN) * gw + i + MARGIN;
        let near = [&g[k], &g[k + 1], &g[k + gw]];
        let hole = near[0].end == End::Hole;
        let around = |reach: usize| {
            (0..(2 * reach + 1).pow(2)).map(move |q| {
                let (dx, dy) = (q % (2 * reach + 1), q / (2 * reach + 1));
                &g[k + dx + dy * gw - reach - reach * gw]
            })
        };
        // Next to the edge of the shadow live rings thinner than a pixel.
        if around(MARGIN).any(|t| (t.end == End::Hole) != hole) {
            (near, (6 * spp).max(48))
        } else if around(1).all(|t| t.n == 0) {
            (near, 0)
        } else {
            (near, spp)
        }
    }

    /// How much ln(r) and phi change from one pixel to the next, at each crossing. The gas moves while
    /// light travels, so a change of delay also counts as a change of phi.
    fn footprint(&self, [a, b, c]: [&Trace; 3]) -> [(f64, f64); MAX_HITS] {
        std::array::from_fn(|k| {
            let d = |t: &Trace| {
                if k >= a.n {
                    return (0.0, 0.0);
                }
                let p = a.hits[k];
                match t.hits[..t.n].iter().find(|q| q.order == p.order) {
                    Some(q) => {
                        let turn = kerr::omega(self.scene.spin, p.r) * (p.delay - q.delay);
                        let phi = (p.phi - q.phi + PI).rem_euclid(2.0 * PI) - PI;
                        ((p.r / q.r).ln().abs(), phi.abs() + turn.abs())
                    }
                    None => (0.01, 0.01),
                }
            };
            let (x, y) = (d(b), d(c));
            (x.0.hypot(y.0), x.1.hypot(y.1))
        })
    }

    #[allow(clippy::too_many_arguments)]
    fn tile(&self, x0: usize, y0: usize, tw: usize, th: usize, spp: usize, phase: f64, rays: &mut u64) -> Vec<Sample> {
        let g = self.grid(x0, y0, tw, th);
        *rays += g.len() as u64;
        let mut buf = Vec::with_capacity(MAX_HITS);
        let mut v = Vec::with_capacity(tw * th);
        let gw = tw + 2 * MARGIN;
        for j in 0..th {
            for i in 0..tw {
                let (near, spp) = Self::pixel(&g, gw, i, j, spp);
                let mut s = Sample { level: 0.0, loops: 0.0, rgb: [0.0; 3], clear: 0.0 };
                if spp == 0 {
                    s.clear = if near[0].end == End::Hole { 0.0 } else { 1.0 };
                } else {
                    let foot = self.footprint(near);
                    let k = 1.0 / spp as f64;
                    for q in 0..spp {
                        let (dx, dy) = offset(q, spp);
                        let t = self.trace((x0 + i) as f64 + 0.5 + dx, (y0 + j) as f64 + 0.5 + dy);
                        buf.clear();
                        self.touches(&t, near[0], &foot, &mut buf);
                        let e = self.shade(&buf, phase);
                        s.level += e.level * k;
                        s.loops += e.loops * k;
                        for (a, b) in s.rgb.iter_mut().zip(e.rgb) {
                            *a += b * k;
                        }
                        if t.end != End::Hole {
                            s.clear += e.clear * k;
                        }
                    }
                    *rays += spp as u64;
                }
                if s.clear > 0.0
                    && let [
                        End::Sky { theta: t0, phi: p0 },
                        End::Sky { theta: t1, phi: p1 },
                        End::Sky { theta: t2, phi: p2 },
                    ] = [near[0].end, near[1].end, near[2].end]
                {
                    let (a, b, c) =
                        (self.camera.to_sky(t0, p0), self.camera.to_sky(t1, p1), self.camera.to_sky(t2, p2));
                    let d = |q: V3| std::array::from_fn(|k| q[k] - a[k]);
                    let (l, rgb) = self.background(a, d(b), d(c));
                    s.level += l * s.clear;
                    for (o, c) in s.rgb.iter_mut().zip(rgb) {
                        *o += c * s.clear;
                    }
                }
                v.push(s);
            }
        }
        v
    }
}

pub fn threads() -> usize {
    std::env::var("HORIZON_THREADS")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or_else(|| std::thread::available_parallelism().map_or(4, |n| n.get()))
}

/// Spreads the samples of a pixel without clumps, heavier at the centre.
fn offset(q: usize, n: usize) -> (f64, f64) {
    let u = (q as f64 + 0.5) / n as f64;
    let v = (q as f64 * 0.618_033_988_749_895 + 0.31).fract();
    let tent = |t: f64| if t < 0.5 { (2.0 * t).sqrt() - 1.0 } else { 1.0 - (2.0 - 2.0 * t).sqrt() };
    (0.85 * tent(u), 0.85 * tent(v))
}

/// A film: rays are followed once, and each frame only moves the gas.
pub struct Film<'a> {
    pub renderer: &'a Renderer<'a>,
    pub width: usize,
    pub height: usize,
    tiles: Vec<FilmTile>,
}

struct FilmTile {
    still: Vec<([f32; 3], f32)>,
    /// Crossings of every sample; 128 is added when the ray ends in the hole.
    counts: Vec<u8>,
    /// Samples of each pixel.
    samples: Vec<u16>,
    hits: Vec<Touch>,
}

impl<'a> Film<'a> {
    pub fn new(renderer: &'a Renderer<'a>, w: usize, h: usize, spp: usize) -> Self {
        let (cols, rows) = (w.div_ceil(TILE), h.div_ceil(TILE));
        let next = AtomicUsize::new(0);
        let all = Mutex::new(Vec::new());
        std::thread::scope(|sc| {
            for _ in 0..threads() {
                sc.spawn(|| {
                    loop {
                        let i = next.fetch_add(1, Ordering::Relaxed);
                        if i >= cols * rows {
                            break;
                        }
                        let (x0, y0) = (i % cols * TILE, i / cols * TILE);
                        let t = renderer.record(x0, y0, TILE.min(w - x0), TILE.min(h - y0), spp);
                        all.lock().unwrap().push((i, t));
                    }
                });
            }
        });
        let mut v = all.into_inner().unwrap();
        v.sort_by_key(|p| p.0);
        Film { renderer, width: w, height: h, tiles: v.into_iter().map(|p| p.1).collect() }
    }

    pub fn frame(&self, phase: f64) -> Light {
        let (w, h) = (self.width, self.height);
        let cols = w.div_ceil(TILE);
        let mut out = Light {
            width: w,
            height: h,
            level: vec![0.0; w * h],
            loops: vec![0.0; w * h],
            natural: vec![[0.0; 3]; w * h],
        };
        let next = AtomicUsize::new(0);
        let (send, take) = mpsc::channel();
        std::thread::scope(|sc| {
            for _ in 0..threads() {
                let (send, next) = (send.clone(), &next);
                sc.spawn(move || {
                    loop {
                        let i = next.fetch_add(1, Ordering::Relaxed);
                        let Some(t) = self.tiles.get(i) else { break };
                        let _ = send.send((i, self.play(t, phase)));
                    }
                });
            }
            drop(send);
            for (i, v) in take {
                let (x0, y0) = (i % cols * TILE, i / cols * TILE);
                let tw = TILE.min(w - x0);
                for (k, s) in v.iter().enumerate() {
                    let s: &Sample = s;
                    let j = (y0 + k / tw) * w + x0 + k % tw;
                    out.level[j] = s.level as f32;
                    out.loops[j] = s.loops as f32;
                    out.natural[j] = s.rgb.map(|v| v as f32);
                }
            }
        });
        out
    }

    fn play(&self, t: &FilmTile, phase: f64) -> Vec<Sample> {
        let (mut c, mut a) = (0, 0);
        t.still
            .iter()
            .zip(&t.samples)
            .map(|(&(rgb, level), &spp)| {
                let mut s = Sample { level: 0.0, loops: 0.0, rgb: [0.0; 3], clear: if spp == 0 { 1.0 } else { 0.0 } };
                let k = 1.0 / spp.max(1) as f64;
                for _ in 0..spp {
                    let n = (t.counts[c] & 127) as usize;
                    let hole = t.counts[c] > 127;
                    c += 1;
                    let e = self.renderer.shade(&t.hits[a..a + n], phase);
                    a += n;
                    s.level += e.level * k;
                    s.loops += e.loops * k;
                    if !hole {
                        s.clear += e.clear * k;
                    }
                    for (o, v) in s.rgb.iter_mut().zip(e.rgb) {
                        *o += v * k;
                    }
                }
                s.level += level as f64 * s.clear;
                for (o, v) in s.rgb.iter_mut().zip(rgb) {
                    *o += v as f64 * s.clear;
                }
                s
            })
            .collect()
    }
}

impl Renderer<'_> {
    fn record(&self, x0: usize, y0: usize, tw: usize, th: usize, spp: usize) -> FilmTile {
        let g = self.grid(x0, y0, tw, th);
        let mut f = FilmTile { still: Vec::new(), counts: Vec::new(), samples: Vec::new(), hits: Vec::new() };
        let gw = tw + 2 * MARGIN;
        for j in 0..th {
            for i in 0..tw {
                let (near, spp) = Self::pixel(&g, gw, i, j, spp);
                f.samples.push(spp as u16);
                let foot = self.footprint(near);
                for q in 0..spp {
                    let (dx, dy) = offset(q, spp);
                    let t = self.trace((x0 + i) as f64 + 0.5 + dx, (y0 + j) as f64 + 0.5 + dy);
                    let n = self.touches(&t, near[0], &foot, &mut f.hits) as u8;
                    f.counts.push(if t.end == End::Hole { n | 128 } else { n });
                }
                let mut still = ([0.0; 3], 0.0);
                if let [
                    End::Sky { theta: t0, phi: p0 },
                    End::Sky { theta: t1, phi: p1 },
                    End::Sky { theta: t2, phi: p2 },
                ] = [near[0].end, near[1].end, near[2].end]
                {
                    let (a, b, c) =
                        (self.camera.to_sky(t0, p0), self.camera.to_sky(t1, p1), self.camera.to_sky(t2, p2));
                    let d = |q: V3| std::array::from_fn(|k| q[k] - a[k]);
                    let (l, rgb) = self.background(a, d(b), d(c));
                    still = (rgb.map(|v| v as f32), l as f32);
                }
                f.still.push(still);
            }
        }
        f.hits.shrink_to_fit();
        f
    }
}
