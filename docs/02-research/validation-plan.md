# Validation plan

> Written by the assistant as a starting point. Numbers marked **proposed** are not
> measured yet; the owner confirms or changes them *before* running the experiments, so
> tolerances are never tuned to fit results.

Rule of the project: a claim is **works** only when a test in this repository proves it.
This page says what kind of test proves what.

## Verification ladder

Each solver climbs the ladder in order. A level is not skipped.

| Level | Check | Applies to | Pass criterion (proposed) |
|---|---|---|---|
| L0 | Unit test of a small function | SI parser, helpers | exact |
| L1 | Analytic solution | RC, RLC step response; plane wave speed | relative error below 1e-3 at a stated step |
| L2 | Convergence order | Every time-stepping method | measured slope within 0.1 of the theoretical order |
| L3 | Conservation or invariant | FDTD energy, charge | drift below a stated bound over a stated number of steps |
| L4 | Cross-implementation parity | Python vs Rust; CPU vs GPU | relative difference below 1e-5 (f32 GPU) or 1e-10 (f64) |
| L5 | Reference simulator | Engine vs ngspice | waveform error below a documented tolerance |
| L6 | Gradient check | Every differentiable link | see below |
| L7 | End-to-end check | Whole chain on a benchmark block | gradient of the metric versus finite differences of the chain |

## Gradient check protocol

1. Choose parameters $\theta$ at **at least 20 random points** inside the valid range (fixed seeds).
2. Compute the exact gradient $g_{AD}$ (automatic differentiation or adjoint).
3. Compute central differences $g_{FD}$ for several step sizes $h$; pick the $h$ in the
   plateau where truncation and round-off errors balance. Report the plot.
4. Report the **relative error** $\lVert g_{AD}-g_{FD}\rVert / \lVert g_{FD}\rVert$ for each point,
   in a table, plus the maximum.
5. Pass if the maximum relative error is below the threshold stated **before** the run
   (proposed: 1e-4 in float64, 1e-2 in float32).
6. Where an analytic gradient exists (RC), compare against it too.

## Reference simulator protocol (ngspice)

- Same netlist, same time points (or interpolate onto the same grid), same initial conditions.
- Report maximum absolute and relative error, and the ngspice version and options.
- Document the tolerance and the reason for it (integration method differences are expected).
- ngspice is a **reference to compare against**; its code is never copied.

## Reproducibility checklist

- [ ] One command in a clean checkout regenerates every table and figure.
- [ ] Random seeds fixed and printed.
- [ ] Dependency versions locked (`src/python/uv.lock`, `src/rust/Cargo.lock`).
- [ ] Hardware logged: CPU, GPU name and driver, operating system.
- [ ] Software versions logged: Rust, Python, JAX, ngspice.
- [ ] The commit hash is stored next to every result.
- [ ] Failed runs and negative results are kept in the [journal](../06-journal/README.md).

## Reporting results

A result table always states: what was compared, with what, at which tolerance, the
measured error, the date, the commit, and the hardware. A claim in the README status table
links to the test that proves it.
