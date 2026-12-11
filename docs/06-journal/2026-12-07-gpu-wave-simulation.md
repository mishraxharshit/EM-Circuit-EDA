# 2026-12-07: GPU wave simulation (first desktop app)

## What I wanted
A simulation that runs on my own GPU, in a window, with no server.

## What was built
- `crates/fdtd`: 2D FDTD on the CPU (reference) and on the GPU (wgpu compute), a renderer,
  and four scenes (double slit, dielectric lens, resonant cavity, free space).
- `crates/wavesim`: the window app plus a `--headless` screenshot mode.
- Written by the assistant as scaffolding from textbook FDTD. I will re-derive the update
  equations myself when the EM layer (roadmap Phase 5) starts.

## What I checked
- CPU physics tests, each tested by deliberately breaking the code (mutation check).
- GPU matches CPU exactly on a software Vulkan device; breaking the shader makes tests fail.
- Screenshots show diffraction fringes behind the slits, bending through the lens, and a cavity
  that leaks through its opening.

## What I have NOT checked
Real NVIDIA GPU, real frame rate. The sandbox has no GPU. First job on my own machine: run it,
note the adapter name and Mcell/s from the title bar, and write the numbers here.

## Lesson
A GPU does not make tiny problems faster. It wins on big grids, many runs, and ML. That is
why the GPU work targets EM first, not a 3-node circuit.
