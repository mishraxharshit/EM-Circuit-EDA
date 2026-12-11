# ADR 0006: Repository layout and naming conventions

Status: accepted, 2026-12-10. Refines [ADR 0005](0005-project-name.md).

## Context
The repository had grown by feature. Documentation names such as `strategy/`, `phase1-plan.md`
and `open-problems.md` did not tell a newcomer what to read first, and `core/` did not say
which language it held. People who join later need to understand the goal quickly.

## Decision
1. All source code lives in `src/`, in one subfolder per language: `src/rust/` and `src/python/`. The top level then shows only `docs/`, `src/`, `tools/` and `site/`. Helper programs stay in `tools/`.
2. `docs/` has numbered folders in reading order: `01-overview`, `02-research`,
   `03-planning`, `04-theory`, `05-decisions`, `06-journal`, `07-venture`.
3. File names are lowercase words joined by hyphens and say what the file is for.
4. Each folder has a `README.md` that works as its index.
5. New onboarding pages: `getting-started`, `architecture`, `glossary`.
6. New research pages: `research-questions` and `validation-plan`, so claims and the way
   they are proven are written down before experiments.
7. Conventions are written in [CONTRIBUTING.md](../../CONTRIBUTING.md).

## Consequences
- Links and CI paths changed once; the website sidebar follows the new folders.
- Older journal entries still mention old paths such as `core/`. They are history and were
  not rewritten, except for link targets so that links still work.
- Cargo package names (`em-circuit-eda-engine`, `ecsim`, `wavesim`) are unchanged, so
  `Cargo.lock` stays valid.
