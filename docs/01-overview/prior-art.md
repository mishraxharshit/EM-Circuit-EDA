# Prior art survey

Date: 2026-11-22. Method: web search only, **not exhaustive**. Treat every "gap" below as a
hypothesis. A proper literature review (Google Scholar, arXiv, GitHub topic search,
citation chasing) is Phase 0 task P0-1 in [roadmap.md](../03-planning/roadmap.md).

## 1. Differentiable circuit simulation

- **Circulax** (gdsfactory, Apache-2.0): differentiable circuit simulator on JAX, using
  Diffrax and Optimistix. Targets photonic and electronic circuits.
  https://github.com/gdsfactory/circulax
  Re-checked 2026-12-09 from its PyPI page: transient analysis through Diffrax ODE solvers,
  runs on CPU, GPU and TPU, and gradients flow from a loss back to component parameters.
  Its documented components include resistor, capacitor, inductor and voltage source.
  **Not checked yet:** whether it couples to EM solvers or layout. To do: read its code and
  use it as a benchmark for our circuit layer (roadmap Phase 0).
- **bosdi** (gdsfactory): compiles Verilog-A to differentiable JAX.
  https://pypi.org/project/bosdi/
- **SPIPE**: differentiable SPICE-level co-simulation for integrated photonics and
  electronics (TCAD 2025). https://scopex-asu.github.io/files/publications/ONN_TCAD2025_Gu.pdf

Implication: a generic "differentiable SPICE in JAX" is **not novel**. We should learn from
these, benchmark against them, and not rebuild them for its own sake.

## 2. Differentiable EM solvers

- **FDTDX** (JAX, GPU, time-reversibility gradients), JOSS paper.
  https://github.com/ymahlau/fdtdx , https://arxiv.org/abs/2412.12360
- **Jaxwell**: differentiable 3D FDFD solver. https://pypi.org/project/jaxwell
- **j-Wave**: differentiable acoustic wave simulator. https://arxiv.org/abs/2207.01499
- **Witwin Maxwell**: PyTorch differentiable FDFD/FDTD. https://pypi.org/project/witwin-maxwell/

Implication: differentiable EM exists, mostly aimed at nanophotonics, not at RF/analog IC
layout and parasitics.

## 3. ML for analog circuit design

- **AnalogGym** (benchmark suite). https://arxiv.org/abs/2409.08534
- **AICircuit** (dataset and benchmark). https://github.com/AvestimehrResearchGroup/AICircuit
- **LOADBench**, **AMS-SizingBench / AutoSizer**, **PPAAS**: open benchmarks and sizing
  methods on SKY130 / GF180.
- **FALCON**: topology selection plus a learned GNN forward model with a differentiable
  layout cost. https://arxiv.org/abs/2505.21923
- **EM-aware neural inductor modeling** (learned surrogate for Q-factor).
  https://arxiv.org/abs/2602.11461

Implication: the ML-sizing space is crowded. Most gradient-based methods differentiate a
*learned* model, not the *physics*.

## 4. Layout, parasitics and EM co-optimization

Mostly classical or non-differentiable flows, or learned surrogates (see above). Industry
EM/circuit co-simulation exists in commercial tools.

## 5. Surrogates with trustworthy error

Multi-fidelity and uncertainty-aware surrogates exist for analog sizing, and a
physics-informed uncertainty-aware surrogate exists for p-n diodes. Calibrated,
verifiable error bounds for circuit-level surrogates look under-explored.

## Gap hypotheses (to be tested, not assumed)

- **H1 (main):** There is no open-source, *physics-based* (not learned) differentiable chain
  from layout geometry through EM/parasitics to circuit performance for analog/RF blocks,
  with gradients verified against finite differences and ngspice.
- **H2 (module):** Surrogates inside such a chain could carry calibrated, checkable error
  bounds, so an optimizer knows when to fall back to the real solver.

If H1 turns out false, pivot to H2 or to a narrower slice (for example, only inductor/
interconnect parasitics) and record the decision as an ADR.
