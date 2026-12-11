# 2026-12-08: Repository cleanup

## Why
The repository had grown by feature, and the owner could no longer see how the pieces serve
the goal. A repository should explain itself.

## Removed
- Empty placeholder folders `bindings/`, `hardware/`, `web/`, `data/`. They return when the
  roadmap reaches them.
- `docker/Dockerfile`: never built or tested, and no server exists yet. Docker comes back
  when we need a reproducible environment.
- `scripts/live_rc/`: the RC slider demo, replaced by the netlist lab.
- Generated `analoggrad.egg-info/`.

## Changed
- `scripts/sim_app/` moved to `tools/netlist-lab/` (name says what it is).
- README rewritten: plain-words idea, status table, folder map, three-line quick start.
- Added `docs/README.md` as an index. Old journal entries are history and were not edited,
  except for the one path change noted in the simulator-app entry.

## Lesson
Clean up regularly; delete what is not used, because git history keeps it anyway.
