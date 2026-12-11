# wavesim: live GPU wave simulation

A 2D electromagnetic wave (FDTD, TMz) computed on the GPU and drawn in a native window. No
server, no browser. Works on NVIDIA, AMD and Intel GPUs through Vulkan or DirectX 12.

The window app is a demo written as scaffolding; the physics is textbook Yee FDTD. See
[ADR 0004](../../../../docs/05-decisions/0004-gpu-wave-simulation.md).

## Run it on Windows with an NVIDIA GPU (recommended)
1. Install the NVIDIA driver (the normal Game Ready/Studio driver is enough).
2. Install Rust from <https://rustup.rs>. When it asks, install the "Visual Studio C++ Build
   Tools" (MSVC). Restart the terminal afterwards.
3. In PowerShell, in this repository:
   ```
   cd src/rust
   cargo run -p wavesim --release
   ```
   The first build takes a few minutes. Always use `--release`; debug builds are very slow.
4. The window title shows your GPU name, the scene, steps/s and Mcell/s. If the console says
   `WARNING: this adapter is a CPU emulation`, your GPU was not found.

To force a graphics API: `$env:WGPU_BACKEND="dx12"` or `"vulkan"` (PowerShell).

## Controls
| Input | Action |
|---|---|
| Left mouse button | fire a pulse at the cursor |
| Space | pause / resume |
| R | reset the scene |
| 1 2 3 4 | double slit, lens, resonant cavity, free space |
| Up / Down | more / fewer simulation steps per frame |
| [ and ] | dimmer / brighter |
| Esc | quit |

Options: `--scene N`, `--grid N` (128 to 4096; default 1024). Try `--grid 2048` to see the
GPU work harder.

## Screenshot mode (no window)
```
cargo run -p wavesim --release -- --headless --scene 2 --steps 900 --grid 512 --out lens.png
```

## WSL
WSL2 can use the NVIDIA GPU through WSLg and Mesa's Vulkan-on-D3D12 layer, but it often falls
back to a CPU renderer (llvmpipe). Check with `vulkaninfo --summary` and `nvidia-smi`. If the
app warns about a CPU emulation, build natively on Windows instead.

## Reading the picture
Orange is positive Ez, blue is negative. Green tint is dielectric (ε_r = 4), light grey is a
perfect conductor. Brightness is square-root compressed so weak far-field ripples are visible.

## Tests
```
cargo test -p em-circuit-eda-fdtd                  # physics on CPU; GPU = CPU where an adapter exists
REQUIRE_GPU=1 cargo test -p em-circuit-eda-fdtd    # fail instead of skipping when there is no adapter
```
