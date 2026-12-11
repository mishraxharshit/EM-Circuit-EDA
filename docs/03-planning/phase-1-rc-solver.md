# Phase 1 plan: differentiable transient solver

Goal: write your own small solver, so you understand every line. Use existing projects
(Circulax, ngspice) only as **references to compare against**, never as code to copy.

## Week 3: Math before code

Derive on paper (and write the derivation in `docs/04-theory/`):

1. RC circuit with a voltage step: `C dv/dt = (Vin - v)/R`. Analytic solution.
2. Series RLC: second-order ODE, three damping regimes.
3. Backward Euler discretization and why it is stable for stiff circuits.
4. What "gradient of the output with respect to R" means (sensitivity), and two ways to
   get it: forward/reverse automatic differentiation and the adjoint method.

Deliverable: a theory note with your own derivations.

## Week 4: Minimal solver

- Implement the RC step response numerically (backward Euler, fixed step).
- Test against the analytic solution. Measure the error as the step shrinks.
- Specification tests already exist: create `src/python/src/em_circuit_eda/rc.py` with
  `analytic_step` and `simulate` (contract in `src/python/tests/test_phase1_spec.py`) and make
  them pass.
- Then implement the same two functions again in Rust (`src/rust/crates/engine/src/rc.rs`), separately, and
  remove the `#[ignore]` attributes one by one. Compare the numbers from both languages.
- Deliverable: both layers passing their tests, plus a journal entry.

## Week 5: Gradients

- Make the solver differentiable with JAX.
- Verify gradients against central finite differences, and against the analytic gradient
  of the RC solution.
- Extend to RLC.
- Deliverable: gradient tests passing, with tolerances justified in the journal.

## Week 6: Optimization and reference check

- Optimize R and C to match a target step response with gradient descent.
- Install ngspice, run the same circuits, compare waveforms.
- Deliverable: a notebook or script, plus a journal entry: what worked, what broke, what
  you learned.

## Exit criteria

- [ ] Convergence-order test for the solver
- [ ] Gradient test versus finite differences and analytic solution
- [ ] ngspice comparison within a documented tolerance
- [ ] CI is green
- [ ] Journal entries for every week
