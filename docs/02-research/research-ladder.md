# Open problems ladder

Hard problems the project can grow into, ordered by difficulty. Each has a **gate**: the
earlier rung that must be finished first. Adding a rung to this list costs nothing; starting
it before its gate is how projects stall.

| Rung | Problem | Gate | Fields |
|---|---|---|---|
| 1 | RC and RLC transient solver with exact gradients | none (Phase 1) | circuits, ODEs, AD |
| 2 | Multi-node circuits (modified nodal analysis), linear then nonlinear | rung 1 | linear algebra, Newton |
| 3 | 2D EM solver, CPU and GPU, verified | done | PDEs, GPU |
| 4 | Gradients through the 2D EM solver (adjoint method) | rungs 1, 3 | adjoint, optimisation |
| 5 | Extract capacitance and inductance of a layout from fields | rung 4 | EM, circuits |
| 6 | Close the loop: layout parameter to circuit metric, verified gradients | rungs 2, 5 | all of the above |
| 7 | Device models (diode, MOSFET) and noise | rung 2 | semiconductors |
| 8 | 3D EM for on-chip structures | rung 6 | PDEs, GPU, meshing |
| 9 | Surrogate models and neural operators for fast EM | rung 6 | ML |
| 10 | Optimisation on an open PDK block against baselines | rungs 6, 7 | optimisation, statistics |
| 11 | Uncertainty and process variation | rung 10 | probability |
| 12 | Beyond: thermal coupling, electromigration, mixed-signal | rung 10 | physics |

Pick the lowest unfinished rung. The roadmap phases follow this order.
