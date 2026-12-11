# Research paper plan

A paper needs one **claim** that other people can check. Do not try to publish the whole
stack at once. Publish the smallest claim that is true, new and reproducible.

## Candidate claims (smallest first)
| # | Claim | Needs | Risk |
|---|---|---|---|
| A | A verified differentiable chain from a parameterised layout through a 2D/3D EM solve to a circuit metric, with gradients checked against finite differences | EM solver with gradients, circuit solver with gradients, a layout parameterisation, one real benchmark | Medium |
| B | An open, GPU-accelerated EM solver for on-chip structures with exact adjoint gradients | GPU FDTD or FEM in 3D, adjoint method, comparison with a trusted solver | Medium-high |
| C | Gradient-based optimisation of an analog block (for example an LC tank or a matching network) beats a black-box optimiser for the same compute budget | Claim A, a baseline optimiser, several runs, honest statistics | High, most valuable |

Work towards **A first**. B and C build on it.

## Gate: what must exist before writing
1. Phase 1 to 3 of the [roadmap](../03-planning/roadmap.md) are finished, with tests.
2. Gradient checks: relative error against finite differences below a stated threshold, on
   several random inputs, reported in a table.
3. A reference comparison (ngspice for circuits; a trusted EM solver or an analytic case for
   fields). The reference is cited, never copied.
4. A baseline for the optimisation claim (random search, Bayesian optimisation, a
   gradient-free evolutionary method).
5. All numbers regenerate from one command in a clean checkout.

## Structure of the paper
1. Introduction and the gap ([prior art](../01-overview/prior-art.md)).
2. Method: the chain, how gradients flow, the numerical scheme of each link.
3. Verification: analytic cases, finite differences, reference simulator.
4. Experiments: benchmark circuits, baselines, ablations, runtime.
5. Limitations (write these honestly; reviewers find them anyway).
6. Reproducibility: repository tag, commands, hardware.

## Practical path
- First post a preprint on arXiv, then submit to a workshop or conference in the area of
  machine learning for CAD or EDA, then a journal version. Check the current venues and
  deadlines yourself when the time comes; they change every year.
- Find one experienced co-author or advisor (a professor, or an industry engineer) to review
  the claim before submission. A paper written alone is still possible, but review is the
  fastest way to learn what is missing.
- Keep a `paper/` folder in this repository with the LaTeX source and the scripts that
  produce every figure. Tag the commit that matches the submission.

## Authorship and originality
The owner derives and implements the research core. Assistant-written scaffolding is
labelled in the journal and in the code. State in the paper how software tools were used,
following the policy of the venue you submit to.
