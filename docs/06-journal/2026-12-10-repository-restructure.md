# 2026-12-10: Repository restructure for newcomers

## Goal of this session
Make the repository readable by someone who joins later: clear folder names, clear goal,
and a research-grade structure.

## What I did
- Moved code to `src/rust/` and `src/python/` (was `core/` and `python/`); reorganised `docs/` into numbered folders.
- Renamed documents to descriptive names and fixed every link, CI path and site path.
- Added getting-started, architecture, glossary, research questions, validation plan,
  CHANGELOG, CODE_OF_CONDUCT, Makefile, PR and bug templates, [ADR 0006](../05-decisions/0006-repository-layout.md).

## What worked
- A script rewrote relative links by mapping old paths to new paths.

## What broke or surprised me
- Journal entries mention old paths in their text. I left the history as written.

## Next steps
- Owner reviews the new pages, replaces the placeholder author in `CITATION.cff`, and
  confirms or changes the proposed tolerances in the validation plan.
- Continue Phase 1: derive the RC math, then write `rc.py` and `rc.rs`.
