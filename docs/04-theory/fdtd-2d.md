# 2D FDTD (Yee scheme), TMz polarisation

> Written by the assistant as a reading note for the code in `src/rust/crates/fdtd`. It is
> textbook material. Check each line against `cpu.rs`, then re-derive it yourself.

## Equations
In two dimensions with fields $E_z$, $H_x$, $H_y$ (TMz), and normalised units where the
speed of light in vacuum is $c = 1$ cell per unit time, Maxwell's curl equations become

$$
\frac{\partial H_x}{\partial t} = -\frac{\partial E_z}{\partial y}, \qquad
\frac{\partial H_y}{\partial t} = \frac{\partial E_z}{\partial x}, \qquad
\varepsilon_r \frac{\partial E_z}{\partial t} =
\frac{\partial H_y}{\partial x} - \frac{\partial H_x}{\partial y}.
$$

A material with relative permittivity $\varepsilon_r$ slows the wave to $c/\sqrt{\varepsilon_r}$.
The code stores $1/\varepsilon_r$ per cell (`eps_inv`): $1$ for vacuum, $0.25$ for
$\varepsilon_r = 4$, and $0$ for a perfect electric conductor (PEC), where $E_z$ is held at
zero.

## Discretisation (leapfrog on a staggered grid)
With grid index $(i, j)$ and the Courant number $S = c\,\Delta t / \Delta x$:

$$
H_x^{n+1/2}(i,j) = H_x^{n-1/2}(i,j) - S\,\big[E_z^{n}(i,j+1) - E_z^{n}(i,j)\big]
$$

$$
H_y^{n+1/2}(i,j) = H_y^{n-1/2}(i,j) + S\,\big[E_z^{n}(i+1,j) - E_z^{n}(i,j)\big]
$$

$$
E_z^{n+1}(i,j) = E_z^{n}(i,j) + \frac{S}{\varepsilon_r(i,j)}
\Big[\big(H_y(i,j) - H_y(i-1,j)\big) - \big(H_x(i,j) - H_x(i,j-1)\big)\Big]
$$

The code applies the H update first (using the latest $E_z$), then the E update (using the
new $H$). $E$ and $H$ live half a step apart in time, which is what makes the scheme second
order accurate and keeps it from drifting in energy.

## Stability and speed
In 2D the scheme is stable only if $S \le 1/\sqrt{2}$. The project uses $S = 0.5$. A wave in
vacuum then moves $S = 0.5$ cells per step along the grid axes. The test
`pulse_travels_at_courant_cells_per_step_in_vacuum` measures this from a ring radius difference. With
$\varepsilon_r = 4$ the speed halves (test `pulse_travels_half_as_fast_in_a_medium_with_permittivity_4`).

## Absorbing boundary
A "sponge" of 32 cells at the edge multiplies the fields by $1 - \sigma$ each step, with
$\sigma$ rising as a cubic from $0$ to $0.12$. Waves entering it decay instead of reflecting.
It is simple and imperfect; the test `sponge_absorbs_an_outgoing_pulse` requires less than 0.5 % of the energy
to remain.

## Known limits (stated honestly)
- **Numerical dispersion:** short wavelengths travel slightly slower than long ones, and
  the error depends on direction. Use at least about 10 to 20 cells per wavelength.
- **Staircase geometry:** curved boundaries are approximated by square cells.
- **Single precision (f32) fields:** long-run drift has been measured only on the CPU
  closed-box test (0.029 % over 500 steps after settling). It is not yet measured for very long GPU runs.
- **2D only:** real chips are 3D. Rung 8 of the [open problems](../02-research/research-ladder.md).

## Exercises for the owner
1. Derive the central-difference form from the curl equations.
2. Show that $S \le 1/\sqrt{2}$ follows from requiring a bounded solution (von Neumann
   stability analysis).
3. Measure numerical dispersion: send a sine wave at 5, 10 and 20 cells per wavelength and
   plot the measured speed.
4. Why does the closed-box energy drift stay tiny while a naive forward-Euler scheme would
   blow up?
