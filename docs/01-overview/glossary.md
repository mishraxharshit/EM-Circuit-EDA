# Glossary

Plain-language definitions of the terms used in this project. Alphabetical.

| Term | Meaning |
|---|---|
| **ADR** | Architecture Decision Record: a short, dated note that states a decision, the reasons and the cost. See [05-decisions](../05-decisions/README.md). |
| **Adjoint method** | A way to get the derivative of one output with respect to *many* inputs at the cost of roughly one extra simulation. Key for geometry optimisation. |
| **AC analysis** | Circuit simulation in the frequency domain: gain and phase versus frequency. |
| **Analog / RF design** | Design of circuits that handle continuous signals (analog) or radio-frequency signals (RF): amplifiers, filters, oscillators, matching networks. |
| **Automatic differentiation (AD)** | Computing exact derivatives of a program by applying the chain rule to its operations. Not the same as symbolic algebra or finite differences. |
| **Backward Euler** | A time-stepping method that is stable for stiff circuits. First-order accurate. |
| **CFL condition** | The stability limit on the time step of an explicit wave solver such as FDTD. |
| **Convergence order** | How fast the error shrinks when the step shrinks. Backward Euler: error proportional to the step (order 1). |
| **Differentiable** | A simulator is differentiable if we can compute the derivative of its output with respect to its inputs. |
| **EDA** | Electronic Design Automation: software for designing chips and circuit boards. |
| **EM** | Electromagnetic: electric and magnetic fields, governed by Maxwell's equations. |
| **FDTD** | Finite-Difference Time-Domain: a method that steps the electric and magnetic fields through time on a grid. |
| **Finite differences (check)** | Estimating a derivative by $\frac{f(x+h)-f(x-h)}{2h}$. Used as an independent check of exact gradients. |
| **Gradient** | The vector of derivatives of one output with respect to all inputs. It tells which direction improves the output. |
| **JAX** | Python library for array computing with automatic differentiation and GPU support. |
| **Layout** | The physical drawing of a chip: shapes of metal, their positions and sizes. |
| **MNA** | Modified Nodal Analysis: the standard way to turn a netlist into a system of equations. |
| **Netlist** | A text description of a circuit: components and how they connect. |
| **ngspice** | Open-source SPICE circuit simulator. The reference of this project. |
| **Parasitics** | Unwanted resistance, capacitance and inductance that come from the layout itself (wires, spacing), not from the designed components. |
| **PDK** | Process Design Kit: the foundry's rules and device models for one manufacturing process. |
| **Q factor** | Quality factor: how little energy a resonant part (such as an inductor) loses per cycle. Higher is better. |
| **S-parameters** | Numbers that describe how an RF part reflects and transmits waves (S11, S21, ...). |
| **Sensitivity** | How much an output changes when an input changes by a small amount. Same idea as a derivative. |
| **SPICE** | The classic circuit simulator family and its netlist language. |
| **Stiff system** | A system with very fast and very slow parts together; needs a stable (implicit) solver. |
| **Surrogate model** | A fast approximation (often a neural network) of a slow solver. Useful only with a known error bound. |
| **TMz** | The 2D polarisation used by our solver: electric field out of the plane, magnetic field in the plane. |
| **Transient analysis** | Circuit simulation in the time domain: voltages and currents versus time. |
| **uv** | Python package and environment manager used by this project. |
| **wgpu / WGSL** | Rust graphics and compute library, and its shader language. Runs on Vulkan, DirectX 12 and Metal. |
| **Yee grid** | The staggered grid that makes FDTD accurate and stable. See [fdtd-2d.md](../04-theory/fdtd-2d.md). |
