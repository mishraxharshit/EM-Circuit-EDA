# 2026-12-04: Decision to build our own simulator

## Goal of this session
Turn the idea "an app-like simulator in C/C++/Rust that does not depend on others'
tools" into a concrete, honest plan.

## What I did
- Wrote [ADR 0003](../05-decisions/0003-own-simulator.md) and reorganized the
  [roadmap](../03-planning/roadmap.md) around growing our own engine.
- Restructured `core/` into a Cargo workspace: `engine` (library) and `agsim` (CLI).
- Added a SPICE-style number parser (`1k`, `2.2u`, `10meg`) with tests, and the `agsim rc`
  command, which prints CSV.
- Checked the whole pipeline with a throwaway solver kept outside the repository.

## What worked
- CLI parsing, error messages and exit codes behave as intended.
- With a throwaway backward-Euler solver (500 steps), `agsim` differed from the exact
  answer by at most 1.8e-3, and ngspice differed from the exact answer far less. That gap
  is the first-order error of backward Euler. ngspice takes much finer steps.

## What I learned
- (Fill in: why does a smaller time step reduce the error, and by how much per halving?)

## Decisions made
- Own simulator in Rust, narrow scope, ngspice as the reference (ADR 0003).
- C/C++ stay deferred until a concrete trigger (sparse solver, OSDI, ngspice as library).

## Next steps
- Week 3 derivation on paper. Then implement `rc::analytic_step` and `rc::simulate` in
  Python and in Rust, and watch the CLI come alive.
