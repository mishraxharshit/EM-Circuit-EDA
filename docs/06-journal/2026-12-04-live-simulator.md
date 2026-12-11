# 2026-12-04: First simulation and a live simulator prototype

## Goal of this session
Run a real simulation, see it, and make it interactive, before writing any solver.

## What I did
- Installed ngspice in WSL, ran the RC step response (`rc.spice`), plotted `rc.txt`.
- Built `scripts/live_rc/`: a local page with R and C sliders that runs ngspice on every
  change and redraws the waveform.

## What worked
- For four very different (R, C) pairs, v(out) at t = R·C was 0.6321 V, and at t = 5·R·C it
  was 0.9933 V. The shape depends only on the product R·C.

## What broke or surprised me
- A label bug showed "2 nF" for 200 nF (the number formatter stripped zeros from whole
  numbers). It was found only by rendering the page and looking at it, not by testing the
  data endpoint. Lesson: check what the user actually sees.

## What I learned
- (Fill in: why is the value at t = R·C always the same, whatever R and C are?)

## Next steps
- Week 3 derivation of the RC equation on paper. Explain the 0.6321 and 0.9933 numbers.
