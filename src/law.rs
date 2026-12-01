//! One drag law type for all drag correlations, with coefficient and settling dispatch.
//!
//! Row: `DRAG-LAW-DISPATCH`. Spec: `spec/law.yaml`. Each operation delegates to the
//! selected correlation or to the terminal-velocity solver without changing its arithmetic.

use crate::{Error, Float, drag_basic, drag_curve, drag_shape, drag_simple};

/// A drag correlation defining `Cd(Re)` and its stated Reynolds-number range.
///
/// Shape laws carry the sphericity, the equal-volume sphere area divided by the particle
/// area. It must be finite, at most 1 and at least the minimum of the chosen correlation.
/// Construction does not validate inputs; [`drag_coefficient`] checks them on evaluation.
///
/// # Example
///
/// ```
/// let law = ricemath_fluid_particles::law::DragLaw::<f64>::Stokes;
/// assert_eq!(law.re_max(), 1.0);
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub enum DragLaw<T> {
    /// Stokes' creeping-flow law.
    Stokes,
    /// Oseen's first correction.
    Oseen,
    /// Schiller-Naumann sphere correlation.
    SchillerNaumann,
    /// Clift-Gauvin sphere correlation.
    CliftGauvin,
    /// Haider-Levenspiel sphere correlation.
    HaiderLevenspiel,
    /// Morrison sphere correlation.
    Morrison,
    /// Cheng sphere correlation.
    Cheng,
    /// Khan-Richardson sphere correlation.
    KhanRichardson,
    /// Swamee-Ojha sphere correlation.
    SwameeOjha,
    /// Rouse sphere correlation.
    Rouse,
    /// Haider-Levenspiel non-spherical correlation.
    HaiderLevenspielShape {
        /// Surface-area ratio of the equal-volume sphere to the particle.
        sphericity: T,
    },
    /// Ganser isometric-particle correlation.
    Ganser {
        /// Surface-area ratio of the equal-volume sphere to the particle.
        sphericity: T,
    },
}

impl<T: Float> DragLaw<T> {
    /// The inclusive upper Reynolds-number limit, converted from the law's constant.
    ///
    /// This limit does not depend on sphericity; shape inputs are checked on evaluation.
    ///
    /// # Example
    ///
    /// ```
    /// assert_eq!(ricemath_fluid_particles::law::DragLaw::<f32>::Oseen.re_max(), 5.0);
    /// ```
    #[must_use]
    pub fn re_max(self) -> T {
        T::from_f64(match self {
            Self::Stokes => drag_basic::STOKES_RE_MAX,
            Self::Oseen => drag_basic::OSEEN_RE_MAX,
            Self::SchillerNaumann => drag_basic::SCHILLER_NAUMANN_RE_MAX,
            Self::CliftGauvin => drag_curve::CLIFT_GAUVIN_RE_MAX,
            Self::HaiderLevenspiel => drag_curve::HAIDER_LEVENSPIEL_RE_MAX,
            Self::Morrison => drag_curve::MORRISON_RE_MAX,
            Self::Cheng => drag_simple::CHENG_RE_MAX,
            Self::KhanRichardson => drag_simple::KHAN_RICHARDSON_RE_MAX,
            Self::SwameeOjha => drag_simple::SWAMEE_OJHA_RE_MAX,
            Self::Rouse => drag_simple::ROUSE_RE_MAX,
            Self::HaiderLevenspielShape { .. } => drag_shape::HAIDER_LEVENSPIEL_SHAPE_RE_MAX,
            Self::Ganser { .. } => drag_shape::GANSER_RE_MAX,
        })
    }
}

/// The selected law's drag coefficient `Cd(Re)`, with identical arithmetic and errors.
///
/// `re` must be finite, positive and at most [`DragLaw::re_max`]. Shape laws also require
/// finite sphericity at most 1 and at least
/// [`drag_shape::HAIDER_LEVENSPIEL_SHAPE_SPHERICITY_MIN`] or
/// [`drag_shape::GANSER_SPHERICITY_MIN`], respectively. Reynolds number is checked first.
///
/// # Errors
///
/// [`Error::InvalidInput`] for nonfinite or nonpositive `re`, or sphericity outside `(0, 1]`;
/// [`Error::OutOfRange`] for `re` above the law's limit or sphericity below its minimum;
/// [`Error::NoValue`] if the coefficient is not finite in the chosen type.
///
/// # Example
///
/// ```
/// use ricemath_fluid_particles::law::DragLaw;
/// assert_eq!(ricemath_fluid_particles::law::drag_coefficient(DragLaw::Stokes, 0.5_f64), Ok(48.0));
/// ```
pub fn drag_coefficient<T: Float>(law: DragLaw<T>, re: T) -> Result<T, Error> {
    match law {
        DragLaw::Stokes => drag_basic::stokes_drag_coefficient(re),
        DragLaw::Oseen => drag_basic::oseen_drag_coefficient(re),
        DragLaw::SchillerNaumann => drag_basic::schiller_naumann_drag_coefficient(re),
        DragLaw::CliftGauvin => drag_curve::clift_gauvin_drag_coefficient(re),
        DragLaw::HaiderLevenspiel => drag_curve::haider_levenspiel_drag_coefficient(re),
        DragLaw::Morrison => drag_curve::morrison_drag_coefficient(re),
        DragLaw::Cheng => drag_simple::cheng_drag_coefficient(re),
        DragLaw::KhanRichardson => drag_simple::khan_richardson_drag_coefficient(re),
        DragLaw::SwameeOjha => drag_simple::swamee_ojha_drag_coefficient(re),
        DragLaw::Rouse => drag_simple::rouse_drag_coefficient(re),
        DragLaw::HaiderLevenspielShape { sphericity } => {
            drag_shape::haider_levenspiel_shape_drag_coefficient(re, sphericity)
        }
        DragLaw::Ganser { sphericity } => drag_shape::ganser_drag_coefficient(re, sphericity),
    }
}

/// The terminal speed for the chosen law: `v = Re mu / (rho_fluid diameter)`.
///
/// The solver finds `Cd(Re) Re^2 = 4 Ar / 3` up to [`DragLaw::re_max`]. The result is a
/// magnitude, also for a particle lighter than the fluid. `diameter`, `rho_particle`,
/// `rho_fluid`, `mu` and `g` must each be finite and positive, checked in that order.
/// Shape inputs follow [`drag_coefficient`]; they are checked when the solver calls the law.
/// Equal densities give zero speed without evaluating the law.
///
/// # Errors
///
/// Propagates errors from [`crate::numbers::archimedes_number`], the selected drag law and
/// [`crate::terminal::terminal_reynolds_number`]: [`Error::InvalidInput`] for invalid inputs,
/// [`Error::OutOfRange`] for a correlation input or terminal Reynolds number outside its
/// range, and [`Error::NoValue`] for a nonfinite result or an unrepresentable bracket.
///
/// # Example
///
/// ```
/// use ricemath_fluid_particles::law::DragLaw;
/// // Ar = 18, so Stokes' law gives Re = 1 and speed = 1 exactly.
/// let v = ricemath_fluid_particles::law::settling_velocity(
///     DragLaw::Stokes, 0.5_f64, 3.0, 1.0, 0.5, 18.0,
/// ).unwrap();
/// assert_eq!(v, 1.0);
/// ```
pub fn settling_velocity<T: Float>(
    law: DragLaw<T>,
    diameter: T,
    rho_particle: T,
    rho_fluid: T,
    mu: T,
    g: T,
) -> Result<T, Error> {
    crate::terminal::terminal_velocity(
        diameter,
        rho_particle,
        rho_fluid,
        mu,
        g,
        law.re_max(),
        |re| drag_coefficient(law, re),
    )
}
