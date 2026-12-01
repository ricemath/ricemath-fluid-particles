//! Hindered settling of a suspension and the expansion of a fluidized bed: the exponents of
//! Richardson and Zaki, of Garside and Al-Dibouni and of Rowe, and the velocity and the
//! voidage relations.
//!
//! Status: planned. Row `HINDERED-SETTLING` writes this module and its test file
//! `tests/hindered.rs`, and sets `status: implemented` in `spec/hindered.yaml`. Nothing else
//! is in this file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub fn richardson_zaki_exponent<T: Float>(re: T, wall_ratio: T) -> Result<T, Error>
//! pub fn garside_al_dibouni_exponent<T: Float>(re: T) -> Result<T, Error>
//! pub fn rowe_exponent<T: Float>(re: T) -> Result<T, Error>
//! pub fn hindered_settling_velocity<T: Float>(v_terminal: T, voidage: T, n: T) -> Result<T, Error>
//! pub fn expanded_bed_voidage<T: Float>(velocity: T, v_terminal: T, n: T) -> Result<T, Error>
//! ```
//!
//! `re` is the Reynolds number of one particle at its terminal velocity, `wall_ratio` the
//! particle diameter over the vessel diameter. The relation is `velocity = v_terminal *
//! voidage^n`.
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`, the functions of the same
//! names.
//!
//! Inputs, in the order of the arguments (each an `Error::InvalidInput` with the argument
//! name): `re` finite and at least 0; `wall_ratio` finite, at least 0 and less than 1;
//! `v_terminal` finite (hindered velocity; the sign is kept) or finite and greater than 0
//! (voidage); `voidage` finite, greater than 0 and at most 1; `n` finite and at least 0
//! (velocity) or greater than 0 (voidage); `velocity` finite and at least 0. In
//! `expanded_bed_voidage`, a `velocity` above `v_terminal` is `Error::NoValue` (the particles
//! are carried out). Each result goes through `crate::error::value`.
//!
//! Method (design point C7 of `PLAN.md`), `w` is `wall_ratio`, `^` is `Float::powf`. Compare
//! `re` with each boundary converted by `T::from_f64` (the fixtures do the same):
//!
//! ```text
//! Richardson-Zaki:    re < 0.2:   4.65 + 19.5 * w
//!                     re < 1:     (4.35 + 17.5 * w) * re^-0.03
//!                     re < 200:   (4.45 + 18 * w) * re^-0.1
//!                     re < 500:   4.45 * re^-0.1
//!                     else:       2.39
//! Garside-Al-Dibouni: a = 0.1 * re^0.9;   n = (5.1 + 2.7 * a) / (1 + a)
//!                     (from (5.1 - n) / (n - 2.7) = 0.1 re^0.9)
//! Rowe:               b = re^0.75;        n = (4.7 + 0.41 * b) / (1 + 0.175 * b)
//! hindered velocity:  v_terminal * voidage^n
//! bed voidage:        (velocity / v_terminal)^(1 / n)
//! ```
