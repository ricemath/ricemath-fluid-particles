//! Particles in fluids for `f32` and `f64`: drag coefficients, terminal velocity, transient
//! and hindered settling, packed beds and minimum fluidization.
//!
//! The drag coefficient of a sphere by the laws of Stokes and Oseen and by the correlations
//! of Schiller and Naumann, Clift and Gauvin, Haider and Levenspiel, Morrison, Cheng, Khan and
//! Richardson, Swamee and Ojha and Rouse; the drag coefficient of a non-spherical particle
//! from its sphericity (Haider and Levenspiel, Ganser); the terminal velocity with any drag
//! law (an inverse solve) and by Stokes' law; the transient settling under Stokes drag; the
//! hindered settling of a suspension and the expansion of a fluidized bed (Richardson and
//! Zaki, Garside and Al-Dibouni, Rowe); the pressure gradient of a packed bed (Ergun, KTA,
//! Kozeny-Carman) and its inverse; and the Reynolds number at minimum fluidization (Ergun,
//! Wen and Yu, Chitester and others, Grace). Every function returns a value or an
//! [`Error`]; a correlation outside its stated range gives [`Error::OutOfRange`], never an
//! extrapolated value. The functions are generic over the sealed trait [`Float`].
//!
//! The crate is unit-neutral: give the inputs of one call in one consistent set of units
//! (for example SI: m, m/s, kg/m^3, Pa s, m/s^2, s, Pa/m). Reynolds numbers, the Archimedes
//! number, drag coefficients, voidage, sphericity and exponents have no unit.
//!
//! This crate is at its start: `PLAN.md` in the repository lists the rows that build it.
//! Today the modules [`numbers`] and [`drag_basic`] are written. Each other function module
//! holds the description of the functions that a row writes; functions are called by their
//! module path, for example
//! `ricemath_fluid_particles::drag_basic::schiller_naumann_drag_coefficient`.
//!
//! The crate is `no_std` without the default feature `std`. It allocates nothing. All
//! transcendental math goes through `libm`, so results are the same bits on every platform.
//!
//! ```
//! use ricemath_fluid_particles::{archimedes_number, stokes_drag_coefficient};
//! // Stokes' law: Cd = 24 / Re.
//! assert_eq!(stokes_drag_coefficient(0.25_f64), Ok(96.0));
//! // A 0.1 mm sand grain in water.
//! let ar = archimedes_number(1e-4_f64, 2650.0, 1000.0, 1e-3, 9.80665).unwrap();
//! assert!((ar - 16.180_972_5).abs() < 1e-9);
//! ```
#![cfg_attr(not(feature = "std"), no_std)]
#![forbid(unsafe_code)]

mod error;
mod float;

pub mod drag_basic;
pub mod drag_curve;
pub mod drag_shape;
pub mod drag_simple;
pub mod fluidization;
pub mod hindered;
pub mod law;
pub mod numbers;
pub mod packed_bed;
pub mod terminal;
pub mod transient;

pub use error::Error;
pub use float::Float;

// Root-level re-exports of the functions. A function row adds nothing here: the report row of
// release 0.1 adds the re-exports of the items that the other rows wrote.
pub use drag_basic::{
    OSEEN_RE_MAX, SCHILLER_NAUMANN_RE_MAX, STOKES_RE_MAX, oseen_drag_coefficient,
    schiller_naumann_drag_coefficient, stokes_drag_coefficient,
};
pub use numbers::{archimedes_number, packed_bed_reynolds_number, particle_reynolds_number};

/// The crate version, from `Cargo.toml`.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(test)]
mod tests {
    #[test]
    fn version_is_set() {
        assert_eq!(super::VERSION.split('.').count(), 3);
    }
}
