# Documentation index

All project knowledge lives here. Folders are numbered in the order a newcomer should read
them. Every folder has its own short README.

## Start here (new contributors)

1. [getting-started.md](getting-started.md): set up the tools and run the tests (15 minutes)
   Something broke? [troubleshooting.md](troubleshooting.md)
2. [01-overview/vision.md](01-overview/vision.md): the problem, the research bet, the principles
3. [01-overview/architecture.md](01-overview/architecture.md): how the pieces fit together
4. [01-overview/glossary.md](01-overview/glossary.md): every term and abbreviation in one place
5. [03-planning/roadmap.md](03-planning/roadmap.md): what happens in which phase

## Folders

| Folder | What is inside | Read it when |
|---|---|---|
| [01-overview](01-overview) | Vision, architecture, glossary, prior art | You are new, or you need the big picture |
| [02-research](02-research) | Research questions, validation plan, publication plan, open-problems ladder | You want to know what is claimed and how it is proven |
| [03-planning](03-planning) | Roadmap, current phase plan, learning curriculum | You want to know what to do next |
| [04-theory](04-theory) | Mathematics and physics notes with derivations | You want to understand a solver, or add your derivation |
| [05-decisions](05-decisions) | Architecture decision records (ADR) | You ask "why did we choose this?" |
| [06-journal](06-journal) | Dated work log, including failures | You want the history |
| [07-venture](07-venture) | Company path and gates | You think about the product side |

## Conventions

- File names: lowercase, words separated by hyphens (`research-questions.md`).
- Decisions: `NNNN-short-title.md`, never rewritten; a new record supersedes an old one.
- Journal entries: `YYYY-MM-DD-short-title.md`.
- Every claim carries a status: **works** (a test proves it), **in progress**, or **todo**.
- Equations use `$...$` and `$$...$$` (rendered by the website with KaTeX).
