# 2026-12-07: Simulator app v0

## Goal of this session
I expected "a real simulation app" like LTspice, but I only had an engine and a
command-line tool. Build the app shell now, with ngspice behind it, so the final engine can
be dropped in later.

## What I did
- Built `tools/netlist-lab/` (was `scripts/sim_app/`): netlist editor, Run button, examples, multi-trace plots with
  hover readout, Bode plot (magnitude and phase) for `.ac`, DC sweeps, simulator log.
- Hardened the server: directive and device allowlist, comment and title rewriting, host and
  origin checks, time, memory, CPU and file-size limits.
- 17 unit tests for the validator and parser, plus browser tests in Chrome.

## What worked
- All five examples run. RC at t = R*C reads 0.6321 V, the AC corner reads -2.99 dB at
  158.5 Hz (ideal -3.01 dB at 159.2 Hz), and `.meas` prints the same 0.6321 in the log.
- Attacks were blocked: `.control`/shell, `.include`, `*#` command comments, XSPICE/OSDI
  devices, `file=`, bad Host/Origin, a 1e12-step simulation (stopped at 20 s).

## What broke or surprised me
- ngspice in batch mode ran every analysis twice (once by itself, once from my `run`
  command). Found by reading the log, not by the tests. Fixed.
- ngspice silently ignores a malformed element line (for example `R1 in out`) and simulates
  the rest. The page now shows a warning and opens the log.
- My own tests had bugs twice (a line-index mistake, and `inner_text` returning nothing for
  content inside a closed `<details>`). Lesson: when a test fails, check the test too.

## What I learned
- (Fill in: for the RC Bode plot, why is the slope -20 dB per decade above the corner?)

## Next steps
- Week 3 derivation, then the solver. The "Engine" dropdown has a disabled `agsim` entry
  waiting for Phase 2.
