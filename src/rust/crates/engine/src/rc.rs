//! RC low-pass step response: the first problem the engine solves (Phase 1).
//!
//! This is the seed of the simulator engine (docs/05-decisions/0003-own-simulator.md). It is also
//! an *independent* implementation of what the Python layer implements: if two separately
//! written implementations agree, a bug is much less likely to hide.
//!
//! The functions below are deliberately **not implemented**. You write them, after you
//! have derived the math yourself (docs/03-planning/phase-1-rc-solver.md, Week 3). The tests in this file
//! describe the behaviour they must have; they are `#[ignore]`d until you start.
//! Remove the `#[ignore]` attributes as you implement each function.
//! The `ecsim rc` command-line app calls `simulate` and works once you have done so.

/// Exact solution of an RC low-pass driven by a voltage step.
///
/// Circuit: `v_in` -> resistor `r` (ohm) -> node `v` -> capacitor `c` (farad) -> ground.
/// The capacitor starts discharged (`v(0) = 0`) and `v_in` switches on at `t = 0`.
/// Returns the capacitor voltage `v(t)` in volts, for `t >= 0` seconds.
#[allow(unused_variables)]
pub fn analytic_step(t: f64, r: f64, c: f64, v_in: f64) -> f64 {
    todo!("derive the RC step response and implement it")
}

/// Numerical step response with a fixed time step, using backward Euler.
///
/// Same circuit and initial condition as [`analytic_step`]. Returns `n_steps + 1` values
/// of `v`, at times `0, dt, 2*dt, ...` where `dt = t_end / n_steps`. The first value is 0.
#[allow(unused_variables)]
pub fn simulate(r: f64, c: f64, v_in: f64, t_end: f64, n_steps: usize) -> Vec<f64> {
    todo!("discretize with backward Euler and implement")
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Independent anchor: after one time constant (t = R*C) a charging RC node reaches
    /// 63.2 % of the final value. This is a well-known textbook fact, so it guards against
    /// a wrong derivation in `analytic_step`.
    #[test]
    #[ignore = "implement analytic_step first"]
    fn analytic_is_63_percent_at_one_time_constant() {
        let (r, c, v_in) = (1.0e3, 1.0e-6, 1.0);
        let v = analytic_step(r * c, r, c, v_in);
        assert!((v - 0.632_120_558_828_557_7 * v_in).abs() < 1e-12);
    }

    #[test]
    #[ignore = "implement analytic_step first"]
    fn analytic_starts_at_zero() {
        assert_eq!(analytic_step(0.0, 1.0e3, 1.0e-6, 1.0), 0.0);
    }

    #[test]
    #[ignore = "implement simulate first"]
    fn simulate_has_expected_length_and_start() {
        let v = simulate(1.0e3, 1.0e-6, 1.0, 5.0e-3, 100);
        assert_eq!(v.len(), 101);
        assert_eq!(v[0], 0.0);
    }

    /// Backward Euler is first order: halving the step should roughly halve the error.
    #[test]
    #[ignore = "implement analytic_step and simulate first"]
    fn simulate_converges_with_first_order() {
        let (r, c, v_in, t_end) = (1.0e3, 1.0e-6, 1.0, 5.0e-3);
        let err = |n: usize| {
            let v = simulate(r, c, v_in, t_end, n);
            (v[n] - analytic_step(t_end, r, c, v_in)).abs()
        };
        let ratio = err(200) / err(400);
        assert!((1.8..2.2).contains(&ratio), "ratio was {ratio}");
    }
}
