# Research questions and hypotheses

> Written by the assistant as a proposal for the owner to edit. The hypotheses are **to be
> tested, not assumed**. The prior-art survey that motivates them is
> [not exhaustive](../01-overview/prior-art.md).

## Central question

Can a **physics-based, open, differentiable** chain from layout geometry to circuit
performance be built, with gradients that are **verified** against independent references?

## Sub-questions

| ID | Question | Hypothesis | Evidence that closes it | Gate (ladder rung) |
|---|---|---|---|---|
| RQ1 | Are gradients through a time-stepping circuit solver exact? | AD gradients match finite differences and analytic results within a stated tolerance | Gradient table on random inputs; convergence-order plot | Rung 1 (Phase 1) |
| RQ2 | Does our own engine match the reference simulator? | Waveforms agree with ngspice within a documented tolerance on a benchmark set | Side-by-side overlay and error table | Rung 2 (Phase 2) |
| RQ3 | Can we differentiate through the 2D EM solver? | Adjoint gradients of a field quantity match finite differences on geometry parameters | Gradient table; cost versus finite differences | Rung 4 |
| RQ4 | Can R, L, C be extracted from fields and fed to the circuit? | Extracted values match analytic formulas for simple structures | Parallel plate, straight wire, simple spiral | Rung 5 |
| RQ5 | Does the closed loop give a verified gradient from layout parameter to circuit metric? | End-to-end gradient matches finite differences of the whole chain | One benchmark block, verified gradient | Rung 6 (Claim A) |
| RQ6 | Does gradient-based optimisation beat black-box search for the same compute? | Fewer evaluations to reach a target on an LC tank or matching network | Several runs, honest statistics, named baselines | Rung 10 (Claim C) |
| RQ7 | Can a surrogate carry a calibrated error bound? | Calibrated bounds let the optimiser know when to fall back to the real solver | Coverage test on held-out cases (H2) | Rung 9 |

RQ1 to RQ5 build toward **publication claim A**; RQ6 is **claim C**; RQ7 is the module
hypothesis **H2**. See [publication-plan.md](publication-plan.md).

## What would falsify the main hypothesis (H1)

- An existing open tool already provides the verified layout-to-metric gradient chain
  (then pivot to H2 or a narrower slice, and write an ADR).
- Gradients through the EM solver are too noisy or too costly to be useful at realistic
  size (then report that as a negative result; it is still a result).

## Threats to validity

| Threat | Mitigation |
|---|---|
| Both implementations share one mistake | Two independent implementations plus an external reference (ngspice) |
| 2D physics is too simple for real chips | State the limit openly; 3D is rung 8 |
| Tolerances chosen after seeing results | Fix tolerances in the [validation plan](validation-plan.md) before running |
| Optimiser wins only on a toy problem | Use an open-PDK block and named baselines |
| Hardware-dependent numbers | Log the GPU name, driver and software versions with every result |
