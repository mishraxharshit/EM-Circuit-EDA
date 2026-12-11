"""Phase 1 specification tests (see docs/03-planning/phase-1-rc-solver.md).

These tests describe the behaviour your own solver must have. They are SKIPPED until you
create `src/python/src/em_circuit_eda/rc.py` (Week 4). Nothing here solves the problem for you;
you derive and implement the math yourself.

Contract for `em_circuit_eda.rc`:

    analytic_step(t, R, C, v_in) -> exact capacitor voltage of an RC low-pass after a
        voltage step (capacitor initially discharged), in volts.
    simulate(R, C, v_in, t_end, n_steps) -> JAX array of n_steps + 1 capacitor voltages at
        times 0, dt, 2*dt, ... with dt = t_end / n_steps, using backward Euler. The first
        value is 0. Must be differentiable with jax.grad with respect to R and C.
"""

import jax
import jax.numpy as jnp
import pytest

jax.config.update("jax_enable_x64", True)

rc = pytest.importorskip("em_circuit_eda.rc", reason="Phase 1, Week 4: implement em_circuit_eda/rc.py")

R, C, V_IN, T_END = 1.0e3, 1.0e-6, 1.0, 5.0e-3  # time constant R*C = 1 ms


def test_analytic_is_63_percent_at_one_time_constant():
    # Independent textbook anchor: 1 - 1/e = 0.6321205588...
    v = rc.analytic_step(R * C, R, C, V_IN)
    assert abs(float(v) - 0.6321205588285577) < 1e-12


def test_analytic_starts_at_zero():
    assert float(rc.analytic_step(0.0, R, C, V_IN)) == 0.0


def test_simulate_length_and_start():
    v = rc.simulate(R, C, V_IN, T_END, 100)
    assert v.shape == (101,)
    assert float(v[0]) == 0.0


def test_backward_euler_is_first_order():
    exact = float(rc.analytic_step(T_END, R, C, V_IN))

    def err(n):
        return abs(float(rc.simulate(R, C, V_IN, T_END, n)[-1]) - exact)

    ratio = err(200) / err(400)
    assert 1.8 < ratio < 2.2, f"halving dt should roughly halve the error, ratio was {ratio}"


@pytest.mark.parametrize("which", ["R", "C"])
def test_autodiff_gradient_matches_finite_difference(which):
    n = 400

    def final_v(r, c):
        return rc.simulate(r, c, V_IN, T_END, n)[-1]

    argnum = 0 if which == "R" else 1
    ad = float(jax.grad(final_v, argnums=argnum)(R, C))

    x0 = R if which == "R" else C
    h = 1e-5 * x0

    def at(x):
        return float(final_v(x, C) if which == "R" else final_v(R, x))

    fd = (at(x0 + h) - at(x0 - h)) / (2 * h)
    assert jnp.isclose(ad, fd, rtol=1e-6), f"autodiff {ad} vs finite difference {fd}"
