# 2026-11-22: Day 0, project start

## Goal of this session
Pick a hard, open-source research direction that fits my background (ECE + AI/ML) and set
up the repository so the whole journey is recorded.

## What I did
- Considered five directions (differentiable circuit/EM co-simulation, quantum error
  correction decoders, physics-informed Maxwell solvers, low-SNR RF detection, SNN-to-FPGA
  compilers) and chose differentiable analog/RF design.
- Ran a first prior-art search with an AI assistant (see [prior-art.md](../01-overview/prior-art.md)).
- Created this repository structure, license (Apache-2.0), roadmap, and Phase 1 plan.

## What I learned
- The area is **active**. Differentiable circuit simulators (Circulax) and differentiable
  EM solvers (FDTDX) already exist, and many ML analog sizing papers exist.
- The likely open gap is narrower than my first idea: a physics-based, differentiable chain
  from layout through EM/parasitics to circuit performance, with verified gradients.
- "Nobody is working on this" was too strong. A narrower, honest claim is better science.

## Decisions made
- [ADR 0001](../05-decisions/0001-language-layering.md): language layering.
- Ownership rule: all code and text in this repository is written by me. AI assistance is
  used for guidance, review and explanation. Existing projects are references to compare
  against, not sources to copy. Anything adapted from elsewhere must be cited.

## Next steps
- Phase 0: literature review and theory refresh (see roadmap).
- Pick the final project name and replace `analog-grad` everywhere.
