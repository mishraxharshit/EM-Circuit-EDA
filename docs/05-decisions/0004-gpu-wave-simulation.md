# ADR 0004: A GPU wave simulation as the first desktop application

Status: accepted, 2026-12-07. Refines [ADR 0003](0003-own-simulator.md).

## Context
The owner wants software that runs a simulation on their own GPU in a native window, with no
server. The machine is Windows with an NVIDIA GPU. A small circuit (a handful of nodes) does
not benefit from a GPU: the work is too small and a CPU is faster. A GPU pays off when there
is a large regular grid, many independent runs (parameter sweeps), or machine learning.

## Decision
1. The first GPU application is a **2D electromagnetic wave simulation** (Yee FDTD, TMz
   polarisation) on a grid of up to millions of cells. It is the first step towards the
   EM/parasitics layer of the research stack (roadmap Phase 5), not a side project.
2. **Rust + wgpu** (WGSL compute shaders). wgpu runs on Vulkan, DirectX 12 and Metal, so it
   works on NVIDIA, AMD and Intel without CUDA. Versions are pinned (wgpu 22, winit 0.30)
   because both libraries change their APIs often.
3. **A CPU reference solver lives next to the GPU solver** (`crates/fdtd/src/cpu.rs`). Physics
   tests run on the CPU solver (wave speed, energy conservation, absorbing boundary,
   conductor). The GPU solver is tested for agreement with the CPU solver on every built-in
   scene. The same pattern will be used for every later GPU kernel.
4. The renderer reads the field straight from GPU memory; nothing is copied to the CPU while
   the window is running.
5. The window is a **demo**, written as scaffolding by the assistant from textbook FDTD.
   The owner's own research code (RC solver, then circuit and EM coupling) is written by the
   owner. The journal and docs label this clearly.

## Verification status (honest)
- Verified: CPU physics tests; GPU = CPU agreement (relative difference 0) on a software
  Vulkan device (llvmpipe); headless rendering; the window opens and draws under a virtual
  display.
- **Not verified:** a real NVIDIA GPU, real vsync/frame pacing, and real performance. The
  development sandbox has no GPU. Numbers measured on llvmpipe say nothing about a GPU.

## Consequences
- Unsupported on machines without Vulkan, DirectX 12 or Metal. The app prints the adapter
  name and warns loudly when it is a CPU emulation.
- WSL may expose only a CPU fallback; native Windows is the recommended way to run it.
- Single precision (f32) is used on the GPU. Long runs drift a little more than the f64 CPU
  reference; acceptable for a demo, to be revisited before any research claim depends on it.
