//! The drag coefficient of a sphere by three fits of the whole standard drag curve below the
//! drag crisis: Clift and Gauvin, Haider and Levenspiel (sphere form), and Morrison.
//!
//! Status: planned. Row `DRAG-CURVE-FITS` writes this module and its test file
//! `tests/drag_curve.rs`, and sets `status: implemented` in `spec/drag_curve.yaml`. Nothing
//! else is in this file yet.
//!
//! Items to write (keep each signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub const CLIFT_GAUVIN_RE_MAX: f64 = 3e5;
//! pub const HAIDER_LEVENSPIEL_RE_MAX: f64 = 2.6e5;
//! pub const MORRISON_RE_MAX: f64 = 1e6;
//! pub fn clift_gauvin_drag_coefficient<T: Float>(re: T) -> Result<T, Error>
//! pub fn haider_levenspiel_drag_coefficient<T: Float>(re: T) -> Result<T, Error>
//! pub fn morrison_drag_coefficient<T: Float>(re: T) -> Result<T, Error>
//! ```
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`, the functions of the same
//! names.
//!
//! Inputs: `crate::error::check_reynolds(re, <NAME>_RE_MAX)` first (`InvalidInput` `"re"`
//! for a value that is not finite or not greater than 0, `OutOfRange` `"re"` above the
//! constant). Each result goes through `crate::error::value`. Every coefficient is
//! `T::from_f64(<decimal>)`.
//!
//! Method (design point C7 of `PLAN.md`), with `s = 24 / re`:
//!
//! ```text
//! Clift-Gauvin:       Cd = s * (1 + 0.152 * re^0.677) + 0.417 / (1 + 5070 * re^-0.94)
//! Haider-Levenspiel:  Cd = s * (1 + 0.1806 * re^0.6459) + 0.4251 * re / (re + 6880.95)
//! Morrison:           a = re / 5;  x = re / 263000;
//!                     Cd = s + 2.6 * a / (1 + a^1.52) + 0.411 * x^0.06 / (1 + x^8)
//!                            + re^0.8 / 461000
//! ```
//!
//! `^` is `Float::powf`. The Morrison term `0.411 x^-7.94 / (1 + x^-8)` of the published form
//! is written as `0.411 x^0.06 / (1 + x^8)` (the same value): the published form overflows in
//! `f32` for `re` below about 0.01 (`x^-7.94` is above the largest `f32`) and gives NaN; the
//! fixture rows at a small `re` reject it. The Haider-Levenspiel term `0.4251 / (1 + 6880.95
//! / re)` is written as `0.4251 re / (re + 6880.95)` for the same reason.
