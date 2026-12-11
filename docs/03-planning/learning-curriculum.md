# Curriculum: the knowledge the project needs

Each row ties a topic to a place in the project and a **proof of learning**: something you
can write or run that shows you understand it. Do the topics in the order of the project, not
in the order of a textbook.

## Mathematics
| Topic | Used for | Proof of learning |
|---|---|---|
| Linear algebra (matrices, solving systems, eigenvalues) | Nodal analysis, stability | Solve a 3-node circuit by hand, then in code |
| Calculus, vector calculus | Maxwell's equations, sensitivities | Derive the divergence and curl forms used in FDTD |
| Ordinary differential equations | RC, RLC, transient simulation | Phase 1 derivations in `docs/04-theory/` |
| Numerical methods (Euler, stability, convergence order) | Every solver | Error-vs-step-size plot with the right slope |
| Partial differential equations | Wave and diffusion equations | Explain numerical dispersion of the Yee grid |
| Optimisation (gradient descent, Newton, constrained) | Layout optimisation | Optimise a toy function and explain each step |
| Automatic differentiation, adjoint method | The core of the project | Gradient check: AD vs finite differences |
| Probability and statistics | Experiments, noise, Bayesian optimisation | Report mean and spread over many runs |

## Physics
| Topic | Used for | Proof of learning |
|---|---|---|
| Circuit theory (KCL, KVL, impedance) | Circuit engine | Match ngspice on RC, RL, RLC |
| Electromagnetics (Maxwell, waves, boundaries) | EM solver | The FDTD tests: wave speed, energy, absorbing boundary |
| Transmission lines, S-parameters | RF blocks | Compute S11 of a line from simulation |
| Semiconductor devices (diode, MOSFET) | Compact models | Plot an I-V curve from your model against a datasheet or ngspice |
| Noise, thermal physics | Realistic metrics | Derive thermal noise of a resistor and check by simulation |

## Computing and data
| Topic | Used for | Proof of learning |
|---|---|---|
| Rust | Engine and GPU code | Phase 1 `rc.rs` passing |
| GPU programming (compute shaders) | EM solver | Explain every line of `fdtd.wgsl` |
| Python, JAX | Gradients, ML | `rc.py` with `jax.grad` |
| Software engineering (tests, CI, versioning) | Trust | CI green on every commit |
| Data engineering (datasets, experiment tracking) | ML and the paper | One command regenerates a results table |
| Machine learning (surrogate models, neural operators) | Fast EM prediction | A surrogate beaten or matched against the solver on held-out cases |

## Rules
- Write theory notes in `docs/04-theory/` in your own words, with your own derivations.
- No topic counts as learned until its proof exists in the repository.
- One topic at a time. Two weeks per topic is a good pace; slower is fine.
