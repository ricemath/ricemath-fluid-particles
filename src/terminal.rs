//! The terminal (settling) velocity of a particle in a fluid: the inverse solve with any drag
//! law, and Stokes' closed form.
//!
//! Status: planned. Row `TERMINAL-VELOCITY` writes this module and its test file
//! `tests/terminal.rs`, and sets `status: implemented` in `spec/terminal.yaml`. Nothing else
//! is in this file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub fn terminal_reynolds_number<T: Float, F: Fn(T) -> Result<T, Error>>(ar: T, re_max: T, drag: F) -> Result<T, Error>
//! pub fn terminal_velocity<T: Float, F: Fn(T) -> Result<T, Error>>(diameter: T, rho_particle: T, rho_fluid: T, mu: T, g: T, re_max: T, drag: F) -> Result<T, Error>
//! pub fn stokes_terminal_velocity<T: Float>(diameter: T, rho_particle: T, rho_fluid: T, mu: T, g: T) -> Result<T, Error>
//! ```
//!
//! `drag` gives the drag coefficient at a Reynolds number (for example
//! `crate::drag_basic::schiller_naumann_drag_coefficient`), `re_max` is the upper end of its
//! range (for example `T::from_f64(crate::drag_basic::SCHILLER_NAUMANN_RE_MAX)`). The force
//! balance of a particle at its terminal velocity is `Cd(Re) Re^2 = 4 Ar / 3`
//! (`crate::numbers::archimedes_number`). The results are magnitudes: the particle moves down
//! when it is heavier than the fluid and up when it is lighter.
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`. The column `variant` names
//! the drag law of the row: `stokes`, `oseen` or `schiller_naumann` (the seed laws of
//! `crate::drag_basic`); `tests/common/mod.rs` has `common::seed_drag::<T>(variant)`, which
//! gives the drag function and `re_max` of the variant. `terminal_reynolds_number` rows have
//! the argument `ar`; `terminal_velocity` and `stokes_terminal_velocity` rows have `diameter`,
//! `rho_particle`, `rho_fluid`, `mu`, `g`.
//!
//! `terminal_reynolds_number`, in this order:
//!
//! 1. `ar`: `crate::error::check_non_negative`; `re_max`: `crate::error::check_positive`.
//!    `ar == 0` gives `Ok(0)`.
//! 2. `t = ar * 4 / 3` (`(ar * T::from_f64(4.0)) / T::from_f64(3.0)`); a `t` that is not
//!    finite is `Error::NoValue`. `h(re) = drag(re)? * re * re`; an error of `drag` passes
//!    through unchanged.
//! 3. `hi = min(t / 24, re_max)` (the Stokes root; every drag law of the crate has
//!    `Cd >= 24 / Re`, so `h(hi) >= t` unless `hi` is `re_max`). If `h(hi) < t`, set
//!    `hi = re_max`; if still `h(hi) < t`, return `Error::OutOfRange { name: "ar", .. }`
//!    (the terminal Reynolds number is above the range of the drag law).
//! 4. `lo = hi / 2`; while `h(lo) >= t`: `hi = lo`, `lo = lo / 2` (at most 2200 times; a `lo`
//!    of 0 is `Error::NoValue`).
//! 5. Bisection, at most 200 steps: `mid = lo + (hi - lo) / 2`; stop when `mid <= lo` or
//!    `mid >= hi`; `h(mid) < t` sets `lo = mid`, else `hi = mid`. The result is the end whose
//!    `|h - t|` is smaller (`hi` on a tie). No allocation, no other crate.
//!
//! `terminal_velocity`: `ar = crate::numbers::archimedes_number(diameter, rho_particle,
//! rho_fluid, mu, g)?` (it checks those inputs in this order), then
//! `re = terminal_reynolds_number(ar, re_max, drag)?`, then
//! `crate::error::value((re / diameter) * (mu / rho_fluid))`.
//!
//! `stokes_terminal_velocity`: the inputs as `archimedes_number` checks them (write the same
//! checks: `crate::error::check_positive` for each, in the order of the arguments); then
//! `v = g * diameter * (diameter / mu) * |rho_particle - rho_fluid| / 18`; the particle
//! Reynolds number `rho_fluid * v * diameter / mu` above `crate::drag_basic::STOKES_RE_MAX`
//! is `Error::OutOfRange { name: "diameter", .. }` (Stokes' law does not hold there). The
//! result goes through `crate::error::value`.
