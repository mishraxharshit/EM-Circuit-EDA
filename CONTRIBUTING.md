# Contributing

Thanks for your interest. This is a research project in its early phase. New here? Start
with [docs/getting-started.md](docs/getting-started.md).

## Ground rules

- Open an issue before large changes (use the *Research task* template).
- Every change that affects numerical results needs a test: analytic, finite-difference, or
  reference-simulator comparison. See the [validation plan](docs/02-research/validation-plan.md).
- Cite sources for any idea, equation or code you adapt. Do not paste code you do not have
  the license to use.
- Decisions that change the architecture are recorded in `docs/05-decisions/`.
- Sessions of work are recorded in `docs/06-journal/`.
- Unverified things are labelled unverified.
- Found a security problem? Do not open a public issue; follow [SECURITY.md](SECURITY.md).

## Naming conventions

| Thing | Convention | Example |
|---|---|---|
| Folders and documents | lowercase, words joined by hyphens | `research-questions.md` |
| Numbered doc folders | `NN-name`, in reading order | `04-theory/` |
| Decision records | `NNNN-short-title.md` | `0006-repository-layout.md` |
| Journal entries | `YYYY-MM-DD-short-title.md` | `2026-12-10-repository-restructure.md` |
| Rust crates and files | `snake_case` files, short crate names | `crates/fdtd/src/gpu.rs` |
| Python modules | `snake_case` | `em_circuit_eda/rc.py` |
| Branches | `type/short-description` | `feat/rc-solver`, `docs/glossary` |
| Commits | imperative, one idea each | `Add RC analytic step response` |

## Definition of done

A change is done when:

- [ ] Tests are written and pass locally (`make test`).
- [ ] Lint and format are clean (`make lint`).
- [ ] Any new claim has a status (**works**, **in progress**, **todo**) and links to its test.
- [ ] Documentation is updated, including the README status table if status changed.
- [ ] A journal entry exists for the session; a decision record exists if the architecture changed.
- [ ] CI is green.

## Code style

- Python: `ruff` for lint and format, `pytest` for tests.
- Rust: `cargo fmt` and `cargo clippy --workspace --all-targets -- -D warnings`.
- Documents: plain words, short sentences, equations with `$...$`.

## Authorship and tools

The owner derives and implements the research core. Assistant-written scaffolding is
labelled in the journal and in the code.
