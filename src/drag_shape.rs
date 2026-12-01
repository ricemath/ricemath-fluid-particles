//! The drag coefficient of a non-spherical particle from its sphericity: the correlations of
//! Haider and Levenspiel and of Ganser (isometric particles).
//!
//! Status: planned. Row `DRAG-NON-SPHERICAL` writes this module and its test file
//! `tests/drag_shape.rs`, and sets `status: implemented` in `spec/drag_shape.yaml`. Nothing
//! else is in this file yet.
//!
//! Items to write (keep each signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub const HAIDER_LEVENSPIEL_SHAPE_RE_MAX: f64 = 2.6e5;
//! pub const HAIDER_LEVENSPIEL_SHAPE_SPHERICITY_MIN: f64 = 0.026;
//! pub const GANSER_RE_MAX: f64 = 1e5;
//! pub const GANSER_SPHERICITY_MIN: f64 = 0.1;
//! pub fn haider_levenspiel_shape_drag_coefficient<T: Float>(re: T, sphericity: T) -> Result<T, Error>
//! pub fn ganser_drag_coefficient<T: Float>(re: T, sphericity: T) -> Result<T, Error>
//! ```
//!
//! `re` is the Reynolds number with the diameter of the sphere of the same volume;
//! `sphericity` is the surface of that sphere over the surface of the particle.
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`, the functions of the same
//! names.
//!
//! Inputs, in this order: `crate::error::check_reynolds(re, <NAME>_RE_MAX)`; then
//! `sphericity`: not finite, at most 0 or above 1 is `Error::InvalidInput { name:
//! "sphericity", .. }`; below the `<NAME>_SPHERICITY_MIN` constant (converted with
//! `T::from_f64`) is `Error::OutOfRange { name: "sphericity", .. }`. Each result goes through
//! `crate::error::value`. Every coefficient is `T::from_f64(<decimal>)`.
//!
//! Method (design point C7 of `PLAN.md`), `p` is the sphericity, `^` is `Float::powf`, each
//! polynomial in Horner form exactly as written:
//!
//! ```text
//! Haider-Levenspiel: A = exp(2.3288 + p * (-6.4581 + p * 2.4486))
//!                    B = 0.0964 + 0.5565 * p
//!                    C = exp(4.905 + p * (-13.8944 + p * (18.4222 + p * -10.2599)))
//!                    D = exp(1.4681 + p * (12.2584 + p * (-20.7322 + p * 15.8855)))
//!                    Cd = (24 / re) * (1 + A * re^B) + C * re / (re + D)
//! Ganser:            w = sqrt(p);  k1 = 3 * w / (w + 2)
//!                    k2 = 10^(1.8148 * (-log10(p))^0.5743)      (k2 = 1 at p = 1)
//!                    r = re * k1 * k2
//!                    Cd = k2 * ((24 / r) * (1 + 0.1118 * r^0.6567) + 0.4305 * r / (r + 3305))
//! ```
//!
//! The Ganser factors are the isometric forms without a wall: `k1 = (1/3 + 2/3 p^-1/2)^-1`
//! (the Stokes shape factor) and `k2` (the Newton shape factor). At `p = 1` the term
//! `-log10(1)` is `-0.0` and `powf(-0.0, 0.5743)` is `0`, so `k2 = 1`.
