# ADR 0002: Rust now as a cross-check, C/C++ deferred

Status: accepted, 2026-12-04. Refines [ADR 0001](0001-language-layering.md).
Partly superseded by [ADR 0003](0003-own-simulator.md): Rust is now the production engine
(not only a cross-check), and the C/C++ triggers are listed there.

## Context
The owner wants Rust, C and C++ used in the project, in addition to Python. ADR 0001 said
non-Python languages should wait for a measured bottleneck. Following that rule to the
letter would leave the owner's learning goals unserved, but adding three languages with no
purpose would create build and maintenance cost with no scientific benefit.

## Decision
1. **Rust is added now, with a specific job:** an *independent* implementation of each
   Phase 1 solver, written separately from the Python one. Two independent implementations
   that agree make hidden bugs much less likely. It also provides a speed baseline.
   - It is a cross-check, not yet the production core. The production Rust core still waits
     for a measured Python bottleneck (ADR 0001).
   - Rust has no autodiff here, so gradient correctness is checked in Python. Rust is
     checked on forward values. PyO3 bindings (`bindings/`) come later, so Python tests can
     compare against Rust directly.
2. **C and C++ are deferred, with explicit triggers** instead of a date:
   - Phase 2: compact device models written in Verilog-A reach simulators through a
     compiled binary interface (OSDI) that is, to my understanding, defined as a C
     interface. Verify this against its specification before relying on it.
   - Phase 2/3: running ngspice programmatically as a reference through its shared-library
     C API, if command-line runs prove too slow or awkward for automated tests.
   - Any hot kernel where Rust is not suitable for a concrete reason.
   Until a trigger is hit, C/C++ code would be decoration, so none is added.
3. **Tests define the behaviour, the owner writes the solution.** The repository contains
   skipped/ignored specification tests (`src/python/tests/test_phase1_spec.py`,
   `src/rust/crates/engine/src/rc.rs`). They were validated against a throwaway reference solver kept
   outside the repository. The solvers themselves are written by the owner.

## Consequences
- CI runs both a Python job (uv, ruff, pytest) and a Rust job (fmt, clippy, test).
- The owner learns Rust on a problem whose answer is already known (RC circuit), which is
  the cheapest place to make beginner mistakes.
- This ADR must be revisited at the start of Phase 2.
