# Changelog

All notable changes are listed here. Format: [Keep a Changelog](https://keepachangelog.com),
versioning: [Semantic Versioning](https://semver.org). Day-by-day detail is in
[docs/06-journal](docs/06-journal/README.md).

## [Unreleased]

### Changed
- Moved all source code under `src/`: `core/` became `src/rust/` and `python/` became `src/python/`, so the top level shows only `docs/`, `src/`, `tools/`, `site/`.
- Reorganised `docs/` into numbered folders in reading order (`01-overview` to `07-venture`).
- Renamed documents to descriptive names: `phase1-plan.md` to `phase-1-rc-solver.md`,
  `research-paper-plan.md` to `publication-plan.md`, `open-problems.md` to
  `research-ladder.md`, `curriculum.md` to `learning-curriculum.md`.
- Rewrote the README and CONTRIBUTING; updated CI and website paths.

### Added
- `SECURITY.md`: supported versions, private reporting, scope and contributor rules.
- `tools/check-all.ps1` and `tools/check-all.sh`: run all CI checks locally before pushing.
- `docs/troubleshooting.md` (SHA-256 push error, checkout error, workflows not running).
- `.gitattributes` (LF line endings); workflows also run on `master` and CI can be started by hand.
- `docs/getting-started.md`, `01-overview/architecture.md`, `01-overview/glossary.md`.
- `02-research/research-questions.md` and `02-research/validation-plan.md`.
- ADR 0006 (repository layout and naming), `CODE_OF_CONDUCT.md`, pull-request and bug-report
  templates, `Makefile`.

## [0.0.0] - 2026-11-22
- Project start.
