# ADR 0001: Language layering

Status: accepted, 2026-11-22. Refined by [ADR 0002](0002-rust-now-c-cpp-later.md).

## Context
The project spans physics solvers, ML, performance-critical kernels, hardware models and
a web dashboard. Using many languages from day one would slow learning and make bugs hard
to locate.

## Decision
1. **Python + JAX first.** Automatic differentiation, fast prototyping, and the ecosystem
   of existing differentiable simulators we compare against.
2. **Rust core later**, only for a bottleneck that has been *measured* with a profiler.
   Bound to Python via PyO3.
3. **TypeScript** for the web dashboard, after there are results worth showing.
4. **Verilog-A / Verilog** only when device models or FPGA experiments are needed.
5. Docker for reproducibility from Phase 1. Supabase and Vercel are added when there is
   data and a UI that need them.

## Consequences
- Early phases need Python only.
- Every new language must be justified by a measurement or a missing capability, and
  recorded as a new ADR.
