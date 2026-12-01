//! The pressure gradient of a fluid through a packed bed of particles (Ergun, KTA,
//! Kozeny-Carman), and the superficial velocity from the gradient (Ergun).
//!
//! Status: planned. Row `PACKED-BED-PRESSURE-DROP` writes this module and its test file
//! `tests/packed_bed.rs`, and sets `status: implemented` in `spec/packed_bed.yaml`. Nothing
//! else is in this file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub fn ergun_pressure_gradient<T: Float>(diameter: T, voidage: T, velocity: T, rho_fluid: T, mu: T) -> Result<T, Error>
//! pub fn kta_pressure_gradient<T: Float>(diameter: T, voidage: T, velocity: T, rho_fluid: T, mu: T) -> Result<T, Error>
//! pub fn kozeny_carman_pressure_gradient<T: Float>(diameter: T, voidage: T, velocity: T, rho_fluid: T, mu: T) -> Result<T, Error>
//! pub fn ergun_superficial_velocity<T: Float>(diameter: T, voidage: T, gradient: T, rho_fluid: T, mu: T) -> Result<T, Error>
//! ```
//!
//! `diameter` is the particle diameter (for a non-spherical particle the caller gives the
//! sphericity times the diameter of the sphere of the same volume), `voidage` the void
//! fraction, `velocity` the superficial velocity, `gradient` the pressure drop per length of
//! bed (`dP / L`, the result of the first three functions). Units: any consistent set.
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`, the functions of the same
//! names.
//!
//! Inputs, in the order of the arguments (`Error::InvalidInput` with the name): `diameter`,
//! `rho_fluid`, `mu` finite and greater than 0; `voidage` finite, greater than 0 and less
//! than 1 (`crate::error::check_open_unit`); `velocity` and `gradient` finite and at least 0.
//! Then the ranges (`Error::OutOfRange`): KTA: `voidage` in `[0.36, 0.42]` (name
//! `"voidage"`), then `Re' = crate::numbers::packed_bed_reynolds_number(velocity, diameter,
//! rho_fluid, mu, voidage)` in `[1, 1e5]` (name `"velocity"`); Kozeny-Carman: `Re' <= 10`
//! (name `"velocity"`). Ergun has no range. Each result goes through `crate::error::value`.
//!
//! Method (design point C7 of `PLAN.md`), `m = 1 - voidage`, `e3 = voidage * voidage *
//! voidage`, `v = velocity`, `d = diameter`, `rho = rho_fluid`:
//!
//! ```text
//! Ergun:         (m / e3) * (v / d) * (150 * mu * m / d + 1.75 * rho * v)
//! KTA:           psi = 160 / Re' + 3 * Re'^-0.1;   psi * (m / e3) * (rho * v) * (v / d)
//! Kozeny-Carman: (m / e3) * (v / d) * (180 * mu * m / d)
//! Ergun inverse: G = gradient;  b = 150 * mu * m * m / (e3 * d * d);
//!                q = (7 * rho * d / (150 * mu * m)) * (G / b);
//!                v = 2 * (G / b) / (1 + sqrt(1 + q))
//! ```
//!
//! The inverse is the root of `a v^2 + b v = G` (`a = 1.75 rho m / (e3 d)`) in the form
//! `2 G / (b + sqrt(b^2 + 4 a G))` with `b` taken out: no cancellation at a small `G` (the
//! textbook `(-b + sqrt(b^2 + 4 a G)) / (2 a)` cancels; the fixture rows at a small gradient
//! reject it) and no square of `b`.
