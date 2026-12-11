//! Scenes: the grid, the materials and the sources of a 2D electromagnetic simulation.
//!
//! Units are normalised: the speed of light is 1 cell per unit time, one cell is 1 length
//! unit, and one time step is `COURANT` time units. With `COURANT = 0.5` a wave travels
//! 0.5 cell per step in vacuum, and the stability limit of the 2D scheme is 1/sqrt(2).
//!
//! Every material is described by `eps_inv = 1 / relative_permittivity`:
//! 1.0 is vacuum, 0.25 is a dielectric with relative permittivity 4 (refractive index 2),
//! and 0.0 is a perfect electric conductor (PEC), which keeps the field at zero.

use std::f32::consts::PI;

/// Courant number: distance (in cells) a vacuum wave travels per time step.
pub const COURANT: f32 = 0.5;
/// Maximum number of sources active at the same time.
pub const MAX_SOURCES: usize = 8;

const SPONGE_WIDTH: usize = 32;
const SPONGE_MAX: f32 = 0.12;

/// Time dependence of a source.
#[derive(Clone, Copy, Debug)]
pub enum Waveform {
    /// Continuous sine wave with a smooth start. `period` is in time steps.
    Sine { period: f32 },
    /// Ricker wavelet (zero-mean pulse). `delay` is the time of its peak, in steps.
    Ricker { period: f32, delay: f32 },
}

/// A soft point source: its value is added to Ez at one cell on every step.
#[derive(Clone, Copy, Debug)]
pub struct Source {
    pub x: usize,
    pub y: usize,
    pub amplitude: f32,
    pub waveform: Waveform,
    /// First step at which the source is switched on.
    pub start: u64,
}

impl Source {
    /// Value added to Ez at the given global step.
    pub fn value(&self, step: u64) -> f32 {
        if step < self.start {
            return 0.0;
        }
        let n = (step - self.start) as f32;
        match self.waveform {
            Waveform::Sine { period } => {
                let ramp = (n / (2.0 * period)).min(1.0);
                self.amplitude * ramp * (2.0 * PI * n / period).sin()
            }
            Waveform::Ricker { period, delay } => {
                let a = PI * (n - delay) / period;
                self.amplitude * (1.0 - 2.0 * a * a) * (-a * a).exp()
            }
        }
    }

    /// True when the source can no longer contribute (only pulses finish).
    pub fn finished(&self, step: u64) -> bool {
        match self.waveform {
            Waveform::Sine { .. } => false,
            Waveform::Ricker { period, delay } => {
                step > self.start && (step - self.start) as f32 > 2.0 * delay + period
            }
        }
    }
}

/// Everything needed to start a simulation.
#[derive(Clone, Debug)]
pub struct Scene {
    pub name: &'static str,
    pub width: usize,
    pub height: usize,
    /// 1 / relative permittivity per cell (0 = perfect conductor).
    pub eps_inv: Vec<f32>,
    /// Per-step damping per cell: fields are multiplied by `1 - sigma` (absorbing sponge).
    pub sigma: Vec<f32>,
    pub sources: Vec<Source>,
    /// Suggested display gain for the renderer.
    pub gain: f32,
}

/// Graded absorbing layer along all four edges (a simple sponge, not a perfect PML).
fn sponge_sigma(width: usize, height: usize) -> Vec<f32> {
    let mut sigma = vec![0.0; width * height];
    for y in 0..height {
        for x in 0..width {
            let d = x.min(width - 1 - x).min(y).min(height - 1 - y);
            if d < SPONGE_WIDTH {
                let t = (SPONGE_WIDTH - d) as f32 / SPONGE_WIDTH as f32;
                sigma[y * width + x] = SPONGE_MAX * t * t * t;
            }
        }
    }
    sigma
}

impl Scene {
    /// An empty vacuum scene with an absorbing sponge at the edges and no sources.
    pub fn new(name: &'static str, width: usize, height: usize) -> Self {
        assert!(width >= 8 && height >= 8, "grid is too small");
        Scene {
            name,
            width,
            height,
            eps_inv: vec![1.0; width * height],
            sigma: sponge_sigma(width, height),
            sources: Vec::new(),
            gain: 1.0,
        }
    }

    /// Remove the absorbing sponge (the edges then reflect, like a closed box).
    pub fn without_sponge(mut self) -> Self {
        self.sigma.fill(0.0);
        self
    }

    /// Set `eps_inv` for every cell whose centre `(x, y)` satisfies `inside`.
    pub fn fill_where(&mut self, eps_inv: f32, inside: impl Fn(f32, f32) -> bool) {
        for y in 0..self.height {
            for x in 0..self.width {
                if inside(x as f32, y as f32) {
                    self.eps_inv[y * self.width + x] = eps_inv;
                }
            }
        }
    }
}

/// Names of the built-in scenes, in the order of [`scene_by_index`].
pub const SCENE_NAMES: [&str; 4] = [
    "Double slit",
    "Dielectric lens",
    "Resonant cavity",
    "Free space",
];

/// Build one of the built-in scenes (index 0 to 3) for a grid of the given size.
///
/// Geometry and wavelength are designed for a 1024-cell grid and scale linearly with the
/// width, so a 512-cell grid gives the same picture at half resolution (wavelength 10
/// cells, still well resolved). Grids narrower than about 400 cells are too coarse.
pub fn scene_by_index(index: usize, width: usize, height: usize) -> Scene {
    let f = width as f32 / 1024.0;
    match index % SCENE_NAMES.len() {
        0 => double_slit(width, height, f),
        1 => lens(width, height, f),
        2 => cavity(width, height, f),
        _ => free_space(width, height, f),
    }
}

fn sine(x: f32, y: f32, period: f32) -> Source {
    Source {
        x: x as usize,
        y: y as usize,
        amplitude: 1.0,
        waveform: Waveform::Sine { period },
        start: 0,
    }
}

fn double_slit(w: usize, h: usize, f: f32) -> Scene {
    let mut s = Scene::new(SCENE_NAMES[0], w, h);
    let (wall_x, thick, slit_w, sep) = (w as f32 * 0.4, 6.0 * f, 14.0 * f, 56.0 * f);
    let cy = h as f32 / 2.0;
    s.fill_where(0.0, |x, y| {
        let in_wall = x >= wall_x && x < wall_x + thick.max(2.0);
        let in_slit = (y - (cy - sep / 2.0)).abs() < slit_w / 2.0
            || (y - (cy + sep / 2.0)).abs() < slit_w / 2.0;
        in_wall && !in_slit
    });
    s.sources.push(sine(w as f32 / 8.0, cy, 40.0 * f));
    s.gain = 2.0;
    s
}

fn lens(w: usize, h: usize, f: f32) -> Scene {
    let mut s = Scene::new(SCENE_NAMES[1], w, h);
    let (cx, cy, r, d) = (w as f32 * 0.58, h as f32 / 2.0, 260.0 * f, 200.0 * f);
    s.fill_where(0.25, |x, y| {
        let a = (x - (cx - d)).powi(2) + (y - cy).powi(2);
        let b = (x - (cx + d)).powi(2) + (y - cy).powi(2);
        a < r * r && b < r * r
    });
    s.sources.push(sine(cx - 300.0 * f, cy, 40.0 * f));
    s.gain = 2.0;
    s
}

fn cavity(w: usize, h: usize, f: f32) -> Scene {
    let mut s = Scene::new(SCENE_NAMES[2], w, h);
    let (x0, x1) = (w as f32 * 0.2, w as f32 * 0.8);
    let (y0, y1) = (h as f32 * 0.25, h as f32 * 0.75);
    let (wall, gap) = ((6.0 * f).max(2.0), 40.0 * f);
    let cy = h as f32 / 2.0;
    s.fill_where(0.0, |x, y| {
        let inside_outer = x >= x0 && x < x1 && y >= y0 && y < y1;
        let inside_inner = x >= x0 + wall && x < x1 - wall && y >= y0 + wall && y < y1 - wall;
        let opening = x >= x1 - wall && (y - cy).abs() < gap / 2.0;
        inside_outer && !inside_inner && !opening
    });
    s.sources.push(sine(w as f32 * 0.35, cy, 48.0 * f));
    s.gain = 1.5;
    s
}

fn free_space(w: usize, h: usize, f: f32) -> Scene {
    let mut s = Scene::new(SCENE_NAMES[3], w, h);
    s.sources
        .push(sine(w as f32 / 2.0, h as f32 / 2.0, 40.0 * f));
    s.gain = 2.0;
    s
}

/// Add a Ricker pulse starting at `start`, keeping at most `MAX_SOURCES` sources: when the
/// list is full the oldest pulse is dropped (continuous sources are never dropped).
pub fn add_pulse(sources: &mut Vec<Source>, x: usize, y: usize, period: f32, start: u64) {
    if sources.len() >= MAX_SOURCES {
        if let Some(pos) = sources
            .iter()
            .position(|s| matches!(s.waveform, Waveform::Ricker { .. }))
        {
            sources.remove(pos);
        } else {
            return;
        }
    }
    sources.push(Source {
        x,
        y,
        amplitude: 1.0,
        waveform: Waveform::Ricker {
            period,
            delay: 1.5 * period,
        },
        start,
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sine_source_starts_at_zero_and_ramps_up() {
        let s = sine(5.0, 5.0, 40.0);
        assert_eq!(s.value(0), 0.0);
        let early = (1..20).map(|n| s.value(n).abs()).fold(0.0_f32, f32::max);
        let late = (200..240).map(|n| s.value(n).abs()).fold(0.0_f32, f32::max);
        assert!(
            early < 0.3,
            "ramp should keep the start gentle, got {early}"
        );
        assert!(
            late > 0.99,
            "after the ramp the amplitude should reach 1, got {late}"
        );
    }

    #[test]
    fn ricker_pulse_has_zero_mean_and_peaks_at_its_delay() {
        let s = Source {
            x: 1,
            y: 1,
            amplitude: 1.0,
            waveform: Waveform::Ricker {
                period: 40.0,
                delay: 60.0,
            },
            start: 10,
        };
        let total: f32 = (0..400).map(|n| s.value(n)).sum();
        assert!(total.abs() < 1e-3, "mean should be about zero, got {total}");
        assert!(
            (s.value(70) - 1.0).abs() < 1e-6,
            "peak value is the amplitude"
        );
        assert_eq!(s.value(5), 0.0, "silent before start");
        assert!(s.finished(10 + 2 * 60 + 41) && !s.finished(70));
    }

    #[test]
    fn sponge_is_zero_inside_and_grows_towards_the_edge() {
        let s = Scene::new("t", 200, 200);
        assert_eq!(s.sigma[100 * 200 + 100], 0.0);
        assert!(s.sigma[100 * 200 + 5] > s.sigma[100 * 200 + 20]);
        assert!(s.sigma[100 * 200] <= SPONGE_MAX && s.sigma[100 * 200] > 0.1);
    }

    #[test]
    fn builtin_scenes_work_on_1024_and_512_grids_with_sources_in_vacuum() {
        for n in [1024_usize, 512] {
            for i in 0..SCENE_NAMES.len() {
                let s = scene_by_index(i, n, n);
                assert_eq!(s.eps_inv.len(), n * n);
                assert!(!s.sources.is_empty() && s.sources.len() <= MAX_SOURCES);
                for src in &s.sources {
                    assert!(
                        src.x > SPONGE_WIDTH && src.x < n - SPONGE_WIDTH,
                        "grid {n} scene {i}: source x {}",
                        src.x
                    );
                    assert!(src.y > 0 && src.y < n - 1);
                    assert_eq!(
                        s.eps_inv[src.y * n + src.x],
                        1.0,
                        "grid {n} scene {i}: source must sit in vacuum"
                    );
                }
                assert!(
                    s.eps_inv.iter().any(|&e| e != 1.0) || i == 3,
                    "grid {n} scene {i} should contain a structure"
                );
            }
        }
    }

    #[test]
    fn add_pulse_keeps_the_source_list_bounded() {
        let mut list = vec![sine(10.0, 10.0, 40.0)];
        for k in 0..30 {
            add_pulse(&mut list, 20 + k, 20, 40.0, k as u64);
        }
        assert_eq!(list.len(), MAX_SOURCES);
        assert!(
            matches!(list[0].waveform, Waveform::Sine { .. }),
            "the continuous source must survive"
        );
    }
}
