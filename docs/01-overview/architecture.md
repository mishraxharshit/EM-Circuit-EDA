# Architecture

> Written by the assistant as a map for newcomers. Check it against the code; if they
> disagree, the code is right and this page needs a fix.

## 1. The chain

The project is one pipeline. Each stage has a job, a folder, and a way to be verified.

```
layout geometry ─▶ EM / parasitics ─▶ circuit model ─▶ circuit simulation ─▶ performance metric
```

| Stage | Job | Where it lives | Verified against | Status |
|---|---|---|---|---|
| 1. Layout geometry | Describe wires, spirals and pads with a few parameters | not started | n/a | todo |
| 2. EM / parasitics | Solve the fields, extract R, L, C of the layout | `src/rust/crates/fdtd` (2D solver exists) | analytic cases, CPU/GPU parity | in progress |
| 3. Circuit model and simulation | Build equations from a netlist, simulate in time and frequency | `src/rust/crates/engine`, `src/python/src/em_circuit_eda` | analytic RC/RLC, ngspice | in progress |
| 4. Performance metric | Gain, bandwidth, Q factor, from the waveform or spectrum | not started | hand calculation, ngspice | todo |
| Gradient layer | Derivative of the metric with respect to the layout parameters | `src/python/` (JAX), later `src/rust/` (adjoint) | finite differences, analytic gradient | todo |

## 2. Two languages, one contract

| Layer | Language | Why | Rule |
|---|---|---|---|
| Research layer | Python + JAX | Automatic differentiation, fast experiments, plotting | Owns the gradient oracle and the specification tests |
| Production engine | Rust | Speed, safety, GPU access through `wgpu` | Must reproduce the numbers of the research layer |
| Reference | ngspice (external) | Trusted, widely used circuit simulator | Never copied, only compared against |

The same function (for example the RC step response) is written **twice, independently**,
once per language. If both agree and both match the analytic answer, the chance of a shared
mistake is small. Reasons: [ADR 0001](../05-decisions/0001-language-layering.md),
[ADR 0002](../05-decisions/0002-rust-now-c-cpp-later.md),
[ADR 0003](../05-decisions/0003-own-simulator.md).

## 3. Folder map

| Path | Role | Depends on |
|---|---|---|
| `src/rust/crates/engine` | Circuit engine library: SPICE-unit parser, RC solver | nothing |
| `src/rust/crates/cli` | `ecsim` command-line app | `engine` |
| `src/rust/crates/fdtd` | 2D FDTD: CPU reference, GPU solver, scenes, renderer | `wgpu` |
| `src/rust/crates/wavesim` | Native window app for the GPU solver | `fdtd` |
| `src/python/` | Differentiable layer, ML, specification tests | JAX, NumPy |
| `tools/netlist-lab` | Reference tool: run netlists in ngspice, plot results | ngspice |
| `docs/` | Single source of truth for documentation | none |
| `site/` | Website generated from `docs/` | Node.js |

Planned, **not yet created** (see [roadmap](../03-planning/roadmap.md)): `paper/` (LaTeX and
figure scripts), `benchmarks/` (circuits and layouts with reference results), `experiments/`
(scripted runs that regenerate every table), PyO3 bindings, a dashboard, a database.

## 4. How gradients are meant to flow

1. **Circuit part (Phase 1 to 2):** automatic differentiation (JAX) through the time-stepping
   solver gives $\partial y / \partial R$, $\partial y / \partial C$. Checked against central
   finite differences and, for RC, the analytic derivative.
2. **Sensitivity in Rust (Phase 4):** forward or adjoint sensitivities inside the engine,
   cross-checked against JAX.
3. **EM part (Phase 5):** adjoint method through the FDTD solver gives the derivative of a
   field quantity with respect to the geometry.
4. **Chain rule:** the EM gradient and the circuit gradient are composed, so one backward
   pass yields the derivative of the performance metric with respect to the layout.

## 5. Design rules

- **Reference first.** No solver is trusted before it matches an analytic case or a reference.
- **Tests before code** where possible: `src/python/tests/test_phase1_spec.py` exists before `rc.py`.
- **One direction of dependency:** documentation does not depend on code; apps depend on
  libraries; libraries do not depend on apps.
- **Small, replaceable parts:** the CPU solver is the oracle for the GPU solver; ngspice is
  the oracle for the engine.
- **Everything reproducible** from one command in a clean checkout (see the
  [validation plan](../02-research/validation-plan.md)).
