//! em-circuit-eda-fdtd: 2D electromagnetic FDTD with a CPU reference and a GPU solver.
//!
//! - [`scene`]: grid, materials (dielectric, conductor), sources and built-in scenes.
//! - [`cpu`]: the reference solver; slow but simple, and the thing the physics tests check.
//! - [`gpu`]: the same scheme as wgpu compute shaders, checked against the CPU solver.
//! - [`render`]: draws the field directly from GPU memory, to a window or an image.

pub mod cpu;
pub mod gpu;
pub mod render;
pub mod scene;
