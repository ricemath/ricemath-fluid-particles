//! The transient settling of a sphere under Stokes drag: the relaxation time, and the
//! velocity and the distance after a time.
//!
//! Status: planned. Row `STOKES-TRANSIENT-SETTLING` writes this module and its test file
//! `tests/transient.rs`, and sets `status: implemented` in `spec/transient.yaml`. Nothing
//! else is in this file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub fn stokes_relaxation_time<T: Float>(diameter: T, rho_particle: T, mu: T) -> Result<T, Error>
//! pub fn stokes_transient_velocity<T: Float>(time: T, tau: T, v0: T, v_terminal: T) -> Result<T, Error>
//! pub fn stokes_transient_distance<T: Float>(time: T, tau: T, v0: T, v_terminal: T) -> Result<T, Error>
//! ```
//!
//! The model: `dv/dt = (v_terminal - v) / tau` with `v(0) = v0`, so
//! `v(t) = v_terminal + (v0 - v_terminal) exp(-t / tau)` and the distance is the integral of
//! `v` from 0 to `t`. It has no added mass and no history (Basset) force: say so in the docs.
//! `tau = rho_particle d^2 / (18 mu)` is the relaxation time of Stokes drag.
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`, the functions of the same
//! names.
//!
//! Inputs, in the order of the arguments: `diameter`, `rho_particle`, `mu`, `tau`: finite and
//! greater than 0 (`crate::error::check_positive`); `time`: finite and at least 0
//! (`check_non_negative`); `v0`, `v_terminal`: finite (`check_finite`). Each result goes
//! through `crate::error::value`.
//!
//! Method (design point C7 of `PLAN.md`), `x = time / tau`, `p = -exp_m1(-x)` (that is
//! `1 - exp(-x)`):
//!
//! ```text
//! relaxation time: rho_particle * diameter * (diameter / mu) / 18
//! velocity:        v0 * exp(-x) + v_terminal * p
//! distance:        x < 0.5:  q = x - p by its series  x^2/2 - x^3/6 + x^4/24 - ...
//!                            (term_2 = x * x / 2, term_k = -term_(k-1) * x / k; add terms
//!                            until |term| <= EPSILON * |sum|, at most 40 terms);
//!                            distance = tau * (v0 * p + v_terminal * q)
//!                  x >= 0.5: distance = tau * v0 * p + v_terminal * (time - tau * p)
//! ```
//!
//! The textbook form `v_terminal (t - tau (1 - exp(-t / tau)))` cancels for `t` small against
//! `tau`: the fixture rows at `x = 1e-6` reject it. The series has only positive and negative
//! terms that fall fast for `x < 0.5`.
