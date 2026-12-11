# Roadmap

Each phase ends with something that **runs and is tested**. Do not start the next phase
until the exit criteria of the current one are met. Direction: [ADR 0003](../05-decisions/0003-own-simulator.md)
(our own simulator engine in Rust, ngspice as the reference).

## Phase 0: Foundations and literature (weeks 1-2)

- P0-1: Literature review of the prior art in [prior-art.md](../01-overview/prior-art.md).
- P0-2: Refresh theory: circuit analysis (nodal analysis), ODEs, basic EM.
- P0-3: Environment: uv, Rust toolchain, ngspice, Docker (not needed yet; added when we need a reproducible environment).
- Exit: you can explain what gradient flows where, and what is missing from existing tools.

## Phase 1: RC and RLC, in Python and in Rust (weeks 3-6)

Details: [phase-1-rc-solver.md](phase-1-rc-solver.md).

- Derive the math yourself, then implement the solver twice, independently: Python (JAX)
  and Rust (`src/rust/crates/engine/src/rc.rs`).
- Gradients (JAX autodiff) verified against finite differences and analytic results.
- The `ecsim rc` command-line app produces CSV; compare with ngspice.
- Exit: specification tests pass in both languages, CLI output matches ngspice within a
  documented tolerance, CI is green.

## Phase 2: A general linear circuit engine (weeks 7-14)

- Netlist parser for R, L, C, V and I sources.
- Modified nodal analysis (MNA): build the equations from any netlist.
- Transient and AC analysis. A dense Rust solver is enough at this size.
- Point the live web page at `ecsim` and overlay it with ngspice.
- Exit: a set of benchmark circuits where `ecsim` matches ngspice and analytic results.

## Phase 3: Nonlinear devices (weeks 15-24)

- Newton iteration, diodes, a simple MOSFET model.
- Revisit C/C++ triggers (sparse solver, OSDI), see ADR 0003.
- Exit: nonlinear benchmark circuits match ngspice.

## Phase 4: Sensitivities and parasitics from geometry (weeks 25-36)

- Gradient of circuit metrics with respect to parameters inside the Rust engine (sensitivity
  or adjoint analysis), cross-checked against JAX.
- Differentiable R, L, C from simple layout geometry (wires, spiral inductor).
- Exit: gradient from geometry to circuit metric, verified.

## Phase 5: EM coupling and ML surrogates (weeks 37-52)

Started early: a 2D GPU FDTD solver and viewer exist (`src/rust/crates/fdtd`, `wavesim`; see ADR 0004).

- Differentiable EM solver coupling, surrogates with calibrated error bounds (H2 in
  [prior-art.md](../01-overview/prior-art.md)).

## Phase 6: Interfaces and data (as needed)

- PyO3 bindings so Python can call the engine. TypeScript dashboard on Vercel. Supabase for
  experiment data. Desktop app (for example Tauri) only at the end. Docker throughout.

## Phase 7: Write-up

- Technical report (arXiv), Zenodo DOI, JOSS submission for the software.
