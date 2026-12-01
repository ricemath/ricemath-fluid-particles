//! One drag law type for all the drag correlations of the crate, the drag coefficient by law,
//! and the terminal velocity by law.
//!
//! Status: planned. Row `DRAG-LAW-DISPATCH` writes this module and its test file
//! `tests/law.rs`, and sets `status: implemented` in `spec/law.yaml`. Nothing else is in this
//! file yet. That row needs the rows of `drag_curve`, `drag_simple`, `drag_shape` and
//! `terminal`.
//!
//! Items to write (keep each signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! #[derive(Clone, Copy, Debug, PartialEq)]
//! #[non_exhaustive]
//! pub enum DragLaw<T> {
//!     Stokes, Oseen, SchillerNaumann,                       // crate::drag_basic
//!     CliftGauvin, HaiderLevenspiel, Morrison,              // crate::drag_curve
//!     Cheng, KhanRichardson, SwameeOjha, Rouse,             // crate::drag_simple
//!     HaiderLevenspielShape { sphericity: T },              // crate::drag_shape
//!     Ganser { sphericity: T },                             // crate::drag_shape
//! }
//! impl<T: Float> DragLaw<T> { pub fn re_max(self) -> T }    // the <NAME>_RE_MAX constant
//! pub fn drag_coefficient<T: Float>(law: DragLaw<T>, re: T) -> Result<T, Error>
//! pub fn settling_velocity<T: Float>(law: DragLaw<T>, diameter: T, rho_particle: T, rho_fluid: T, mu: T, g: T) -> Result<T, Error>
//! ```
//!
//! Every variant and field has a doc comment. `drag_coefficient` calls the function of the
//! law. `settling_velocity` is `crate::terminal::terminal_velocity(diameter, rho_particle,
//! rho_fluid, mu, g, law.re_max(), |re| drag_coefficient(law, re))`.
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`, the functions of the same
//! names. The column `variant` names the law: `stokes`, `oseen`, `schiller_naumann`,
//! `clift_gauvin`, `haider_levenspiel`, `morrison`, `cheng`, `khan_richardson`,
//! `swamee_ojha`, `rouse`, `haider_levenspiel_shape/<sphericity>`, `ganser/<sphericity>`
//! (for example `ganser/0.7`). The test file has the function that turns a variant into a
//! `DragLaw` (the text after `/` is the sphericity, parsed as `f64` and converted with
//! `T::from_f64`).
