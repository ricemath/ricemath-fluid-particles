//! The drag coefficient of a sphere by four explicit fits: Cheng, Khan and Richardson,
//! Swamee and Ojha, and Rouse.
//!
//! Status: planned. Row `DRAG-SIMPLE-FITS` writes this module and its test file
//! `tests/drag_simple.rs`, and sets `status: implemented` in `spec/drag_simple.yaml`.
//! Nothing else is in this file yet.
//!
//! Items to write (keep each signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub const CHENG_RE_MAX: f64 = 2e5;
//! pub const KHAN_RICHARDSON_RE_MAX: f64 = 1e5;
//! pub const SWAMEE_OJHA_RE_MAX: f64 = 1.5e5;
//! pub const ROUSE_RE_MAX: f64 = 2e5;
//! pub fn cheng_drag_coefficient<T: Float>(re: T) -> Result<T, Error>
//! pub fn khan_richardson_drag_coefficient<T: Float>(re: T) -> Result<T, Error>
//! pub fn swamee_ojha_drag_coefficient<T: Float>(re: T) -> Result<T, Error>
//! pub fn rouse_drag_coefficient<T: Float>(re: T) -> Result<T, Error>
//! ```
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`, the functions of the same
//! names.
//!
//! Inputs: `crate::error::check_reynolds(re, <NAME>_RE_MAX)` first. Each result goes through
//! `crate::error::value`. Every coefficient is `T::from_f64(<decimal>)`.
//!
//! Method (design point C7 of `PLAN.md`), `^` is `Float::powf`:
//!
//! ```text
//! Cheng:            Cd = (24 / re) * (1 + 0.27 re)^0.43 - 0.47 * exp_m1(-(0.04 * re^0.38))
//! Khan-Richardson:  Cd = (2.49 * re^-0.328 + 0.34 * re^0.067)^3.18
//! Rouse:            Cd = 24 / re + 3 / sqrt(re) + 0.34
//! Swamee-Ojha:      published: Cd = 0.5 [16 ((24/re)^1.6 + (130/re)^0.72)^2.5
//!                                        + ((40000/re)^2 + 1)^-0.25]^0.25
//!                   method:    u = 24 / re;  r = (130 / re)^0.72 * (re / 24)^1.6;
//!                              b = ((40000 / re)^2 + 1)^-0.25;
//!                              q = b * (re / 24)^4 / (16 * (1 + r)^2.5);
//!                              Cd = u * (1 + r)^0.625 * (1 + q)^0.25
//! ```
//!
//! The Swamee-Ojha method is the published form with the factor `16 u^4 (1 + r)^2.5` taken
//! out of the bracket (the same value): the published form raises `24 / re` to the power 4,
//! which overflows in `f32` for `re` below about `6e-9`, and the fixture rows at a small `re`
//! reject it. Cheng's `1 - exp(-y)` is `-exp_m1(-y)` (no cancellation at a small `re`).
