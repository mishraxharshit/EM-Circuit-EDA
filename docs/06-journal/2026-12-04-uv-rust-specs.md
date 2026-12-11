# 2026-12-04: uv, Rust cross-check, specification tests

## Goal of this session
Move the project to uv, add Rust (and decide honestly about C/C++), and make Phase 1
testable before writing the solver.

## What I did
- Switched the Python layer to uv (`uv sync`, `uv.lock`, dependency groups).
- Added a Rust crate in `core/` with documented stubs and `#[ignore]`d tests.
- Added Python specification tests that skip until `analoggrad/rc.py` exists.
- Wrote [ADR 0002](../05-decisions/0002-rust-now-c-cpp-later.md).
- Checked the specification tests against a throwaway reference solver (kept outside the
  repository): 7 Python and 4 Rust tests pass.

## What broke or surprised me
- The first scaffold had `readme = "../README.md"` in `pyproject.toml`. Setuptools refuses
  paths outside the package folder, so `uv sync` / `pip install -e` failed. It was not
  caught earlier because the first check only used `PYTHONPATH`. Fixed with a package-level
  `python/README.md`. Lesson: test the install path, not only the import path.

## Decisions made
- Rust now as an independent cross-check. C/C++ deferred until a concrete trigger
  (ADR 0002).
- Tests describe behaviour; I write the solver myself.

## Next steps
- Phase 0 reading and theory refresh, then Week 3 derivations (RC and RLC) on paper.
- When ready: remove `#[ignore]` in Rust one test at a time, create `analoggrad/rc.py`,
  and make the Python spec tests pass.
