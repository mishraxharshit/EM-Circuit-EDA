# ADR 0003: Build our own simulator; ngspice stays as the reference

Status: accepted, 2026-12-04. Partly supersedes [ADR 0002](0002-rust-now-c-cpp-later.md)
(Rust is now the production engine, not only a cross-check) and refines
[ADR 0001](0001-language-layering.md).

## Context
The owner wants a simulator application of their own for electronics research, so that the
project does not depend on third-party simulators for its main results. Existing
simulators (ngspice, Xyce) are written in C/C++, so this is a well-trodden kind of
software. A full general-purpose SPICE replacement is a multi-year effort, so the scope has
to be limited on purpose.

## Decision
1. **The product is a simulator engine written in Rust**, with a command-line app
   (`ecsim`) on top. Python (JAX) remains the research layer: quick prototypes, an
   independent oracle for gradients, ML, and test harnesses. The web/desktop UI comes last.
2. **Scope is deliberately narrow:** linear circuits first (R, L, C, sources), then diodes
   and simple MOSFETs, then geometry-derived parasitics and EM coupling, which is the
   research contribution. Full compatibility with industry device models is a non-goal.
3. **ngspice is the reference, not a run-time dependency.** Every engine feature is
   checked against (a) analytic solutions, (b) finite differences for gradients, and
   (c) ngspice on the same circuit. A simulator no one has compared with anything is not
   trustworthy.
4. **Gradients in the Rust engine** will be built by us (sensitivity / adjoint analysis),
   cross-checked against JAX automatic differentiation in Python. This is harder than using
   JAX alone, and is accepted as part of the learning and research goals.
5. **C and C++ remain deferred, with concrete triggers:** a fast sparse linear solver for
   large circuits (SuiteSparse/KLU is a C library, to be confirmed when needed), the OSDI
   interface for compiled Verilog-A models (to be verified against its specification), or
   running ngspice as a library from tests. Pure Rust is used until a trigger is hit.
6. **Tests describe behaviour; the owner writes the solutions** (unchanged from ADR 0002).

## Consequences
- `src/rust/` is a Cargo workspace: `engine` (library) and `cli` (the `ecsim` binary).
- The live web page can later be pointed at `ecsim` instead of ngspice.
- The roadmap is reorganized around growing the engine (see `docs/03-planning/roadmap.md`).
- Risk: scope creep toward "a full SPICE". Each phase has exit criteria to prevent it.
