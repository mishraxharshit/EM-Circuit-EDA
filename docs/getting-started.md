# Getting started

A 15-minute path for someone who has just joined. You need a terminal; the GPU app also
needs a graphics card.

## 1. Understand the goal (5 minutes)

Read, in this order:

1. [README](../README.md): the idea and the status table.
2. [Vision](01-overview/vision.md): the problem, the bet, the principles.
3. [Architecture](01-overview/architecture.md): the pipeline and the folder map.

Unknown word? See the [glossary](01-overview/glossary.md).

## 2. Install the tools

| Tool | Needed for | Install |
|---|---|---|
| Git | everything | <https://git-scm.com> |
| Rust (stable) | `src/rust/` | <https://rustup.rs> |
| uv | `src/python/` | <https://docs.astral.sh/uv/> |
| ngspice | reference tool | `sudo apt install -y ngspice` (Linux/WSL) |
| Node.js 22 | website only | <https://nodejs.org> |

## 3. Run the checks

```bash
git clone <repository-url> && cd em-circuit-eda

make test-rust        # same as: cd src/rust && cargo test --workspace
make test-python      # same as: cd src/python && uv sync && uv run pytest
```

Expected today: tests pass; the RC tests are **ignored or skipped on purpose** until the
Phase 1 solver is written. That is the work in progress, not a failure.

Before every push, run all CI checks at once: `powershell -ExecutionPolicy Bypass -File tools\check-all.ps1`
(Windows) or `bash tools/check-all.sh` (Linux, macOS, WSL). Problems:
[troubleshooting](troubleshooting.md).

## 4. See something run

```bash
make wavesim          # live GPU wave simulation (cd src/rust && cargo run -p wavesim --release)
make netlist-lab      # SPICE reference, http://localhost:8000
```

## 5. Pick up work

1. Read the current phase: [Phase 1, the RC solver](03-planning/phase-1-rc-solver.md).
2. Check [how results are verified](02-research/validation-plan.md).
3. Open an issue with the *Research task* template before large changes.
4. Write a journal entry in [06-journal](06-journal/README.md) after each session.

## Where things are

| I want to... | Go to |
|---|---|
| Change a solver | `src/rust/crates/` or `src/python/src/em_circuit_eda/` |
| Add a test | `src/python/tests/` or next to the Rust code |
| Add a derivation | `docs/04-theory/` |
| Record a decision | `docs/05-decisions/` (copy the last ADR) |
| Edit the website text | `docs/` (the site is generated from it) |
