# ADR 0005: Project name EM-Circuit-EDA

Status: accepted, 2026-12-09. Supersedes the working title "analog-grad".

## Context
The working title `analog-grad` did not say what the project is. The owner wants a name
that is clear to a stranger and also works as a research title for search and citation.

## Decision
- Name: **EM-Circuit-EDA**.
- Full title: *EM-Circuit-EDA: Differentiable Electromagnetic-Circuit Co-Simulation for
  Analog and RF Design*.
- Repository: `em-circuit-eda`. Python distribution `em-circuit-eda`, import name
  `em_circuit_eda`. Rust crates `em-circuit-eda-engine` and `em-circuit-eda-fdtd`. The
  command-line simulator is `ecsim` (was `agsim`); the GPU app stays `wavesim`.

## What changed
Source, tests, docs, CI, website and citation metadata use the new names. Lockfiles were
regenerated. **Older journal entries are history and keep the old names**: `analog-grad` =
`em-circuit-eda`, `analoggrad` = `em_circuit_eda`, `agsim` = `ecsim`.

## Before publishing
Check that the name is free on GitHub, PyPI and crates.io. "EDA" also means exploratory data
analysis in statistics, so always show the full title next to the short name.
