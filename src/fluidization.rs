//! The Reynolds number at minimum fluidization: from the Ergun equation with the voidage and
//! the sphericity, and by the fits of Wen and Yu, Chitester and others, and Grace.
//!
//! Status: planned. Row `MINIMUM-FLUIDIZATION` writes this module and its test file
//! `tests/fluidization.rs`, and sets `status: implemented` in `spec/fluidization.yaml`.
//! Nothing else is in this file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub fn ergun_minimum_fluidization_reynolds<T: Float>(ar: T, voidage: T, sphericity: T) -> Result<T, Error>
//! pub fn wen_yu_minimum_fluidization_reynolds<T: Float>(ar: T) -> Result<T, Error>
//! pub fn chitester_minimum_fluidization_reynolds<T: Float>(ar: T) -> Result<T, Error>
//! pub fn grace_minimum_fluidization_reynolds<T: Float>(ar: T) -> Result<T, Error>
//! ```
//!
//! `ar` is the Archimedes number of the particles (`crate::numbers::archimedes_number`),
//! `voidage` the voidage of the bed at minimum fluidization, `sphericity` the sphericity of
//! the particles. The result is `Re_mf = rho_fluid U_mf d / mu`; the velocity is
//! `Re_mf mu / (rho_fluid d)`.
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`, the functions of the same
//! names.
//!
//! Inputs, in the order of the arguments (`Error::InvalidInput` with the name): `ar` finite
//! and at least 0; `voidage` finite, greater than 0 and less than 1
//! (`crate::error::check_open_unit`); `sphericity` finite, greater than 0 and at most 1. Each
//! result goes through `crate::error::value`.
//!
//! Method (design point C7 of `PLAN.md`). The Ergun balance at minimum fluidization is
//! `Ar = 150 (1 - e) / (p^2 e^3) Re + 1.75 / (p e^3) Re^2` (`e` the voidage, `p` the
//! sphericity); each fit is `Re = sqrt(c1^2 + c2 Ar) - c1`:
//!
//! ```text
//! Ergun:     m = 1 - e;  b = 150 * m / (p * p * e * e * e);
//!            q = (7 * p / (150 * m)) * (ar / b);   Re = 2 * (ar / b) / (1 + sqrt(1 + q))
//! fits:      Re = c2 * ar / (sqrt(c1 * c1 + c2 * ar) + c1)
//!            Wen-Yu:    c1 = 33.7, c2 = 0.0408
//!            Chitester: c1 = 28.7, c2 = 0.0494
//!            Grace:     c1 = 27.2, c2 = 0.0408
//! ```
//!
//! Both forms have no cancellation at a small `ar` (the textbook `sqrt(c1^2 + c2 Ar) - c1`
//! cancels: the fixture rows at `ar = 1e-3` reject it).
