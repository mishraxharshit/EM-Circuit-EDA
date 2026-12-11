//! CPU reference solver for 2D TMz electromagnetics (fields Ez, Hx, Hy) on a Yee grid.
//!
//! In normalised units (c = 1, cell = 1) one leapfrog step is
//!
//! ```text
//! Hx[x,y] -= S * (Ez[x,y+1] - Ez[x,y])
//! Hy[x,y] += S * (Ez[x+1,y] - Ez[x,y])
//! Ez[x,y] += S * eps_inv[x,y] * ((Hy[x,y] - Hy[x-1,y]) - (Hx[x,y] - Hx[x,y-1]))
//! ```
//!
//! followed by the damping factor `1 - sigma` and the soft sources. `S` is the Courant
//! number. This is the textbook Yee scheme; the GPU solver in `gpu.rs` performs exactly the
//! same arithmetic in the same order, so the two can be compared number by number.
//!
//! Cells on the outer ring are never updated, so they act as a perfect conductor.

use crate::scene::{self, Scene, Source, COURANT};

/// Plain CPU implementation, used to test the physics and to check the GPU solver.
pub struct CpuSim {
    pub width: usize,
    pub height: usize,
    pub courant: f32,
    pub ez: Vec<f32>,
    pub hx: Vec<f32>,
    pub hy: Vec<f32>,
    eps_inv: Vec<f32>,
    sigma: Vec<f32>,
    pub sources: Vec<Source>,
    /// Number of steps taken so far.
    pub step: u64,
}

impl CpuSim {
    pub fn new(scene: &Scene) -> Self {
        let n = scene.width * scene.height;
        CpuSim {
            width: scene.width,
            height: scene.height,
            courant: COURANT,
            ez: vec![0.0; n],
            hx: vec![0.0; n],
            hy: vec![0.0; n],
            eps_inv: scene.eps_inv.clone(),
            sigma: scene.sigma.clone(),
            sources: scene.sources.clone(),
            step: 0,
        }
    }

    /// Advance the simulation by one time step.
    pub fn step_once(&mut self) {
        let (w, h, s) = (self.width, self.height, self.courant);

        // Magnetic field from the curl of E.
        for y in 0..h - 1 {
            for x in 0..w - 1 {
                let i = y * w + x;
                let damp = 1.0 - self.sigma[i];
                self.hx[i] = (self.hx[i] - s * (self.ez[i + w] - self.ez[i])) * damp;
                self.hy[i] = (self.hy[i] + s * (self.ez[i + 1] - self.ez[i])) * damp;
            }
        }

        // Electric field from the curl of H.
        for y in 1..h {
            for x in 1..w {
                let i = y * w + x;
                let curl = (self.hy[i] - self.hy[i - 1]) - (self.hx[i] - self.hx[i - w]);
                self.ez[i] = (self.ez[i] + s * self.eps_inv[i] * curl) * (1.0 - self.sigma[i]);
            }
        }

        // Soft sources.
        for src in &self.sources {
            self.ez[src.y * w + src.x] += src.value(self.step);
        }
        self.step += 1;
        let now = self.step;
        self.sources.retain(|s| !s.finished(now));
    }

    /// Start a Ricker pulse at a cell, now.
    pub fn add_pulse(&mut self, x: usize, y: usize, period: f32) {
        scene::add_pulse(&mut self.sources, x, y, period, self.step);
    }

    /// Advance by `n` steps.
    pub fn run(&mut self, n: usize) {
        for _ in 0..n {
            self.step_once();
        }
    }

    /// Electromagnetic energy, `0.5 * sum(eps * Ez^2 + Hx^2 + Hy^2)`, in normalised units.
    /// Perfect-conductor cells (`eps_inv == 0`) hold no field and are skipped.
    pub fn energy(&self) -> f64 {
        let mut total = 0.0_f64;
        for i in 0..self.ez.len() {
            let e = self.ez[i] as f64;
            let eps = if self.eps_inv[i] > 0.0 {
                1.0 / self.eps_inv[i] as f64
            } else {
                0.0
            };
            total += eps * e * e + (self.hx[i] as f64).powi(2) + (self.hy[i] as f64).powi(2);
        }
        0.5 * total
    }

    /// Put a Gaussian blob of Ez (standard deviation `sigma_cells`) at `(cx, cy)`.
    pub fn add_gaussian_blob(&mut self, cx: usize, cy: usize, sigma_cells: f32) {
        for y in 0..self.height {
            for x in 0..self.width {
                let r2 = (x as f32 - cx as f32).powi(2) + (y as f32 - cy as f32).powi(2);
                self.ez[y * self.width + x] += (-r2 / (2.0 * sigma_cells * sigma_cells)).exp();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Radius (in cells) of the strongest Ez along the +x axis from `(cx, cy)`.
    fn ring_radius(sim: &CpuSim, cx: usize, cy: usize, min_r: usize) -> usize {
        let row = cy * sim.width;
        (cx + min_r..sim.width - 1)
            .max_by(|&a, &b| sim.ez[row + a].partial_cmp(&sim.ez[row + b]).unwrap())
            .unwrap()
            - cx
    }

    fn vacuum_box(n: usize) -> Scene {
        Scene::new("test", n, n).without_sponge()
    }

    /// Speed in cells per step, measured as the growth of the ring radius between two times.
    /// Using a difference cancels the fixed offset caused by the width of the initial blob.
    fn measured_speed(scene: &Scene, steps_each: usize) -> f32 {
        let mut sim = CpuSim::new(scene);
        sim.add_gaussian_blob(150, 150, 4.0);
        sim.run(steps_each);
        let r1 = ring_radius(&sim, 150, 150, 10) as f32;
        sim.run(steps_each);
        let r2 = ring_radius(&sim, 150, 150, 10) as f32;
        (r2 - r1) / steps_each as f32
    }

    #[test]
    fn pulse_travels_at_courant_cells_per_step_in_vacuum() {
        let speed = measured_speed(&vacuum_box(301), 100);
        assert!(
            (speed - COURANT).abs() <= 0.01,
            "speed {speed}, expected {COURANT} +/- 0.01"
        );
    }

    #[test]
    fn pulse_travels_half_as_fast_in_a_medium_with_permittivity_4() {
        let mut scene = vacuum_box(301);
        scene.eps_inv.fill(0.25);
        let speed = measured_speed(&scene, 200);
        let expected = COURANT / 2.0;
        assert!(
            (speed - expected).abs() <= 0.005,
            "speed {speed}, expected {expected} +/- 0.005"
        );
    }

    #[test]
    fn closed_box_conserves_energy() {
        let mut sim = CpuSim::new(&vacuum_box(201));
        sim.add_gaussian_blob(100, 100, 5.0);
        sim.run(100); // let the leapfrog settle into its staggered state
        let e_early = sim.energy();
        sim.run(500); // several reflections off the walls
        let e_late = sim.energy();
        let drift = (e_late - e_early).abs() / e_early;
        assert!(drift < 0.002, "energy drifted by {:.3} %", drift * 100.0);
    }

    #[test]
    fn sponge_absorbs_an_outgoing_pulse() {
        let mut sim = CpuSim::new(&Scene::new("test", 300, 300));
        sim.add_gaussian_blob(150, 150, 5.0);
        sim.run(100);
        let e_before = sim.energy();
        sim.run(700); // the pulse reaches the edge, enters the sponge, and is absorbed
        let remaining = sim.energy() / e_before;
        assert!(
            remaining < 0.005,
            "{:.3} % of the energy is left",
            remaining * 100.0
        );
    }

    #[test]
    fn perfect_conductor_wall_blocks_the_wave() {
        let mut scene = vacuum_box(301);
        scene.fill_where(0.0, |x, _| (200.0..204.0).contains(&x));
        let mut sim = CpuSim::new(&scene);
        sim.add_gaussian_blob(100, 150, 4.0);
        sim.run(400);
        let behind = (0..301)
            .flat_map(|y| (205..301).map(move |x| (x, y)))
            .map(|(x, y)| sim.ez[y * 301 + x].abs())
            .fold(0.0_f32, f32::max);
        let in_front = (0..301)
            .flat_map(|y| (0..200).map(move |x| (x, y)))
            .map(|(x, y)| sim.ez[y * 301 + x].abs())
            .fold(0.0_f32, f32::max);
        assert!(
            in_front > 1e-3,
            "there should be field in front of the wall"
        );
        assert!(behind < 1e-6, "field leaked behind the wall: {behind}");
    }

    #[test]
    fn a_soft_source_makes_a_wave_that_spreads_outward() {
        let mut scene = vacuum_box(201);
        scene.sources.push(Source {
            x: 100,
            y: 100,
            amplitude: 1.0,
            waveform: crate::scene::Waveform::Sine { period: 40.0 },
            start: 0,
        });
        let mut sim = CpuSim::new(&scene);
        sim.run(300);
        assert!(
            sim.ez[100 * 201 + 130].abs() > 1e-3,
            "wave should have reached 30 cells away"
        );
        assert!(sim.energy().is_finite() && sim.energy() > 0.0);
    }
}
