# 2026-12-08: Vision, strategy and project website

## What I wanted
Document the whole journey professionally, and keep room for a research paper, learning the
full maths and physics, and maybe a company one day.

## Decision
Ambition is kept, but as **gated tracks**, not as extra code. Adding unrelated complexity now
would delay the first result. The ambition is written down as:
- a vision with four tracks (science, engineering, learning, venture),
- a paper plan with the smallest publishable claim first,
- a curriculum where every topic needs a proof of learning,
- an open-problems ladder of twelve rungs, each with a gate,
- a company path that starts only after the first paper.

## Built
- `docs/vision.md`, `docs/strategy/*`, `docs/theory/` (with the FDTD reading note).
- `site/`: Astro + Starlight website built from `docs/`, with equations (KaTeX), search and
  a landing page showing real GPU output. GitHub Pages workflow added.

## Not verified
The GitHub Pages deployment itself (it runs only on GitHub). Locally the build passes, all
internal links resolve under a sub-path, and equations render.

## Still mine to do
The Phase 1 derivations (RC, RLC, backward Euler, sensitivities). They are listed in
`docs/theory/` as "to write".
