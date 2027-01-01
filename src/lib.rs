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
//! The `_f32` forms take `f32`. The `_ratio` forms take integers and exact ratios ([`ExactNumber`]).
//!
//! The crate is unit-neutral: give the inputs of one call in one consistent set of units
//! (for example SI: m, m/s, kg/m^3, Pa s, m/s^2, s, Pa/m). Reynolds numbers, the Archimedes
//! number, drag coefficients, voidage, sphericity and exponents have no unit.
//!
//! The original 36 numerical functions are re-exported at the crate root. Later
//! functions are available through their public modules: additional sphere and shape
//! drag fits, fluid-sphere drag and speed, wall factors, settling numbers and
//! Ferguson-Church velocity, additional fluidization fits, and bed voidage/pressure/height.
//! For example, use [`numbers::dimensionless_diameter`] or
//! [`fluidization::wen_yu_voidage_inertial`]. Power-law fluids, bubbles and drops, random-bed voidage, the Basset force and
//! trajectories are in [`non_newtonian`], [`fluid_particle`], [`random_bed`] and
//! [`particle_motion`]. The current Rust API has 80 numerical functions.
//!
//! # Precision
//!
//! Most functions calculate in the caller type, converting coefficients and range
//! bounds with `Float::from_f64` before use. Thus `f32` empirical fits round at
//! intermediate operations; they do not evaluate the entire formula in `f64` and
//! round once. The four later settling-number functions in [`numbers`] use scaled
//! `f64` products and roots before conversion, with remaining operations in `T`.
//! Each function documents its actual policy; fixture error bounds are per row,
//! not a promise of correctly rounded results. All transcendental math uses `libm`.
//! Published coefficients have not been checked against source text (spec citations
//! retain `read: none` and `locator: missing`).
//!
//! ```
//! use ricemath_fluid_particles::{
//!     DragLaw, cheng_drag_coefficient, clift_gauvin_drag_coefficient, drag_coefficient,
//!     ergun_minimum_fluidization_reynolds, ergun_pressure_gradient, ergun_superficial_velocity,
//!     expanded_bed_voidage, ganser_drag_coefficient, morrison_drag_coefficient,
//!     richardson_zaki_exponent, settling_velocity, stokes_terminal_velocity,
//!     stokes_transient_distance, swamee_ojha_drag_coefficient, terminal_velocity,
//!     wen_yu_minimum_fluidization_reynolds,
//! };
//! assert_eq!(drag_coefficient(DragLaw::Stokes, 0.5_f64), Ok(48.0));
//! assert!(clift_gauvin_drag_coefficient(1.0_f64).is_ok());
//! assert!(morrison_drag_coefficient(1.0_f64).is_ok());
//! assert!(cheng_drag_coefficient(1.0_f64).is_ok());
//! assert!(swamee_ojha_drag_coefficient(1.0_f64).is_ok());
//! assert!(ganser_drag_coefficient(1.0_f64, 0.7).is_ok());
//! // Ar = 18 gives Re = 1 under Stokes' law.
//! assert_eq!(settling_velocity(DragLaw::Stokes, 0.5_f64, 3.0, 1.0, 0.5, 18.0), Ok(1.0));
//! let law = |re| drag_coefficient(DragLaw::Stokes, re);
//! assert_eq!(terminal_velocity(0.5_f64, 3.0, 1.0, 0.5, 18.0, 1.0, law), Ok(1.0));
//! // The other imports are named only to prove that they exist.
//! let _ = stokes_terminal_velocity::<f64>;
//! let _ = stokes_transient_distance::<f64>;
//! let _ = richardson_zaki_exponent::<f64>;
//! let _ = expanded_bed_voidage::<f64>;
//! let _ = ergun_pressure_gradient::<f64>;
//! let _ = ergun_superficial_velocity::<f64>;
//! let _ = ergun_minimum_fluidization_reynolds::<f64>;
//! let _ = wen_yu_minimum_fluidization_reynolds::<f64>;
//! ```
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
#![cfg_attr(not(feature = "simd"), forbid(unsafe_code))]
#![cfg_attr(feature = "simd", deny(unsafe_code))]

mod error;
mod float;
mod number;

#[cfg(feature = "simd")]
#[cfg_attr(
    any(target_arch = "x86_64", target_arch = "aarch64"),
    expect(
        unsafe_code,
        reason = "SIMD kernels: std::arch intrinsics, scalar kernels are the reference"
    )
)]
mod simd;

pub mod batch;
pub mod drag_basic;
pub mod drag_curve;
pub mod drag_shape;
pub mod drag_simple;
pub mod fluid_particle;
pub mod fluidization;
pub mod hindered;
pub mod law;
pub mod non_newtonian;
pub mod numbers;
mod numeric_slope;
pub mod packed_bed;
pub mod particle_motion;
pub mod random_bed;
pub mod terminal;
pub mod transient;
pub mod uncertain;

pub use batch::{
    BatchError, batch_kernel, oseen_drag_coefficient_batch, rouse_drag_coefficient_batch,
    stokes_drag_coefficient_batch,
};
pub use error::Error;
pub use float::Float;
pub use number::{ExactNumber, Fraction};

// Root-level re-exports of the public items of the function modules (design point C5).
pub use drag_basic::{
    OSEEN_RE_MAX, SCHILLER_NAUMANN_RE_MAX, STOKES_RE_MAX, oseen_drag_coefficient,
    oseen_drag_coefficient_ratio, schiller_naumann_drag_coefficient,
    schiller_naumann_drag_coefficient_ratio, stokes_drag_coefficient,
    stokes_drag_coefficient_ratio,
};
pub use drag_curve::{
    CLIFT_GAUVIN_RE_MAX, HAIDER_LEVENSPIEL_RE_MAX, MORRISON_RE_MAX, clift_gauvin_drag_coefficient,
    clift_gauvin_drag_coefficient_ratio, haider_levenspiel_drag_coefficient,
    haider_levenspiel_drag_coefficient_ratio, morrison_drag_coefficient,
    morrison_drag_coefficient_ratio,
};
pub use drag_shape::{
    GANSER_RE_MAX, GANSER_SPHERICITY_MIN, HAIDER_LEVENSPIEL_SHAPE_RE_MAX,
    HAIDER_LEVENSPIEL_SHAPE_SPHERICITY_MIN, ganser_drag_coefficient, ganser_drag_coefficient_ratio,
    haider_levenspiel_shape_drag_coefficient, haider_levenspiel_shape_drag_coefficient_ratio,
};
pub use drag_simple::{
    CHENG_RE_MAX, KHAN_RICHARDSON_RE_MAX, ROUSE_RE_MAX, SWAMEE_OJHA_RE_MAX, cheng_drag_coefficient,
    cheng_drag_coefficient_ratio, khan_richardson_drag_coefficient,
    khan_richardson_drag_coefficient_ratio, rouse_drag_coefficient, rouse_drag_coefficient_ratio,
    swamee_ojha_drag_coefficient, swamee_ojha_drag_coefficient_ratio,
};
pub use fluidization::{
    chitester_minimum_fluidization_reynolds, chitester_minimum_fluidization_reynolds_ratio,
    ergun_minimum_fluidization_reynolds, ergun_minimum_fluidization_reynolds_ratio,
    grace_minimum_fluidization_reynolds, grace_minimum_fluidization_reynolds_ratio,
    wen_yu_minimum_fluidization_reynolds, wen_yu_minimum_fluidization_reynolds_ratio,
};
pub use hindered::{
    expanded_bed_voidage, expanded_bed_voidage_ratio, garside_al_dibouni_exponent,
    garside_al_dibouni_exponent_ratio, hindered_settling_velocity,
    hindered_settling_velocity_ratio, richardson_zaki_exponent, richardson_zaki_exponent_ratio,
    rowe_exponent, rowe_exponent_ratio,
};
pub use law::{
    DragLaw, drag_coefficient, drag_coefficient_ratio, settling_velocity, settling_velocity_ratio,
};
pub use numbers::{
    archimedes_number, archimedes_number_ratio, packed_bed_reynolds_number,
    packed_bed_reynolds_number_ratio, particle_reynolds_number, particle_reynolds_number_ratio,
};
pub use packed_bed::{
    KOZENY_CARMAN_RE_MAX, KTA_RE_MAX, KTA_RE_MIN, KTA_VOIDAGE_MAX, KTA_VOIDAGE_MIN,
    ergun_pressure_gradient, ergun_pressure_gradient_ratio, ergun_superficial_velocity,
    ergun_superficial_velocity_ratio, kozeny_carman_pressure_gradient,
    kozeny_carman_pressure_gradient_ratio, kta_pressure_gradient, kta_pressure_gradient_ratio,
};
pub use terminal::{
    stokes_terminal_velocity, stokes_terminal_velocity_ratio, terminal_reynolds_number,
    terminal_velocity,
};
pub use transient::{
    stokes_relaxation_time, stokes_relaxation_time_ratio, stokes_transient_distance,
    stokes_transient_distance_ratio, stokes_transient_velocity, stokes_transient_velocity_ratio,
};

/// The crate version, from `Cargo.toml`.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(test)]
mod tests {
    #[test]
    fn version_is_set() {
        assert_eq!(super::VERSION.split('.').count(), 3);
    }
}
