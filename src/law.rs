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
/// Ceylan is excluded: its minimum Re is 0.1, while the settling solver bracket
/// evaluates drag below that limit.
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
    /// Engelund-Hansen sphere correlation.
    EngelundHansen,
    /// Graf sphere correlation.
    Graf,
    /// Mikhailov-Freire sphere correlation.
    MikhailovFreire,
    /// Almedeij sphere correlation.
    Almedeij,
    /// Holzer-Sommerfeld non-spherical correlation.
    HolzerSommerfeld {
        /// Equal-volume sphere surface over particle surface, in `(0, 1]`.
        sphericity: T,
        /// Equal-volume sphere cross section over projected area, in `(0, 1]`.
        crosswise_sphericity: T,
    },
    /// Tran-Cong non-spherical correlation.
    TranCong {
        /// Area diameter over equal-volume diameter, finite and positive.
        diameter_ratio: T,
        /// Circularity, finite and in `(0, 1]`.
        circularity: T,
    },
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
    /// # Usage
    ///
    /// Use to set the dimensionless upper bound for [`crate::terminal_reynolds_number`]
    /// or to check a law's range before calling [`drag_coefficient`].
    /// The selected law supplies the inclusive bound in the chosen `f32` or `f64` type.
    /// There are no numeric arguments. This limit does not depend on sphericity;
    /// constructing a shape law or querying its limit does not validate that sphericity.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_fluid_particles::DragLaw;
    /// assert_eq!(DragLaw::<f32>::Oseen.re_max(), 5.0);
    /// ```
    ///
    /// # See also
    ///
    /// [`drag_coefficient`] evaluates the law; [`settling_velocity`] uses this bound automatically;
    /// [`crate::terminal_reynolds_number`] accepts it for a custom solve.
    /// # Precision
    /// Converts the selected dimensionless `f64` bound to `T`; no formula is evaluated.
    ///
    /// # References
    ///
    /// Method: `docs/methods/law.md`, section `draglawre_max`.
    #[must_use]
    pub fn re_max(self) -> T {
        T::from_f64(match self {
            Self::EngelundHansen => drag_simple::ENGELUND_HANSEN_RE_MAX,
            Self::Graf => drag_simple::GRAF_RE_MAX,
            Self::MikhailovFreire => drag_simple::MIKHAILOV_FREIRE_RE_MAX,
            Self::Almedeij => drag_curve::ALMEDEIJ_RE_MAX,
            Self::HolzerSommerfeld { .. } => drag_shape::HOLZER_SOMMERFELD_RE_MAX,
            Self::TranCong { .. } => drag_shape::TRAN_CONG_RE_MAX,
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

/// Gives the drag coefficient with the law that you choose. Use it when the law is a setting of your program.
///
/// The selected law's drag coefficient `Cd(Re)`, with identical arithmetic and errors.
///
/// # Usage
///
/// Use to evaluate a selected [`DragLaw`]; use [`settling_velocity`] to solve for speed.
/// `re` is dimensionless, finite, > 0 and <= [`DragLaw::re_max`]. Shape-law sphericity
/// is dimensionless and finite in `[0.026, 1]` (Haider-Levenspiel) or `[0.1, 1]` (Ganser).
/// Use particle Reynolds number, not packed-bed Reynolds number; zero Re is invalid.
/// Prefer `f64` for tiny Re: at `1e-38`, Stokes' coefficient overflows in `f32`.
///
/// # Errors
///
/// [`Error::InvalidInput`] for nonfinite or nonpositive `re`, nonfinite sphericity,
/// or sphericity outside `(0, 1]`;
/// [`Error::OutOfRange`] for `re` above the law's limit or sphericity below its minimum;
/// [`Error::NoValue`] if the coefficient is not finite in the chosen type.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_particles::drag_coefficient;
/// use ricemath_fluid_particles::DragLaw;
/// assert_eq!(drag_coefficient(DragLaw::Stokes, 0.5_f64), Ok(48.0));
/// ```
///
/// # How it fits
///
/// Each law is one of the functions in the sections [Drag of a sphere](#drag-of-a-sphere) and [Drag of a non-spherical particle](#drag-of-a-non-spherical-particle). To get a speed, use [`crate::settling_velocity`].
/// The method is described in the article [Drag coefficient](https://en.wikipedia.org/wiki/Drag_coefficient).
///
/// # See also
///
/// [`settling_velocity`] solves the force balance; [`DragLaw::re_max`] gives the range;
/// [`crate::stokes_drag_coefficient`] evaluates one law directly.
/// Precision: arithmetic and converted coefficients/bounds use `T`; transcendentals use matching `libm`, without final-only f32 rounding.
/// Delegated laws or caller closures retain their own precision policy.
///
/// # References
///
/// Method: `docs/methods/law.md`, section `drag_coefficient`.
pub fn drag_coefficient<T: Float>(law: DragLaw<T>, re: T) -> Result<T, Error> {
    match law {
        DragLaw::EngelundHansen => drag_simple::engelund_hansen_drag_coefficient(re),
        DragLaw::Graf => drag_simple::graf_drag_coefficient(re),
        DragLaw::MikhailovFreire => drag_simple::mikhailov_freire_drag_coefficient(re),
        DragLaw::Almedeij => drag_curve::almedeij_drag_coefficient(re),
        DragLaw::HolzerSommerfeld {
            sphericity,
            crosswise_sphericity,
        } => drag_shape::holzer_sommerfeld_drag_coefficient(re, sphericity, crosswise_sphericity),
        DragLaw::TranCong {
            diameter_ratio,
            circularity,
        } => drag_shape::tran_cong_drag_coefficient(re, diameter_ratio, circularity),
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

/// Tells you how fast a particle falls at a steady speed, with the drag law that you choose.
///
/// The terminal speed for the chosen law: `v = Re mu / (rho_fluid diameter)`.
///
/// # Usage
///
/// Use to obtain terminal speed with a selected [`DragLaw`]; use
/// [`crate::terminal_velocity`] for a custom drag closure.
/// All numeric inputs are finite and > 0: `diameter` (m), `rho_particle` and `rho_fluid`
/// (kg/m^3), dynamic viscosity `mu` (Pa s), and acceleration `g` (m/s^2), or consistent units.
/// Shape-law sphericity is dimensionless in `[0.026, 1]` (Haider-Levenspiel) or `[0.1, 1]`
/// (Ganser). The root must be <= [`DragLaw::re_max`]. Speed is a magnitude (SI: m/s).
/// Equal densities give zero without evaluating the law; do not infer direction from speed.
///
/// # Errors
///
/// [`Error::InvalidInput`] for nonfinite or nonpositive physical inputs;
/// [`Error::OutOfRange`] on `"ar"` when terminal Re exceeds the law's limit;
/// [`Error::NoValue`] for nonfinite Ar, force-balance target or speed, or an
/// unrepresentable lower bracket or one not found within 2200 halvings.
/// Shape laws also return [`Error::InvalidInput`] for nonfinite sphericity or values
/// outside `(0, 1]`, and [`Error::OutOfRange`] below the chosen law's minimum;
/// drag-law evaluation errors propagate unchanged.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_particles::settling_velocity;
/// use ricemath_fluid_particles::DragLaw;
/// // SI units: a particle in a viscous liquid; the resulting Re is 0.25.
/// let speed = settling_velocity(DragLaw::Stokes, 1.0_f64 / 2048.0, 2048.0, 1024.0, 1.0 / 64.0, 9.0).unwrap();
/// assert_eq!(speed, 1.0 / 128.0);
/// ```
///
/// # How it fits
///
/// It is [`crate::terminal_velocity`] with the drag law as a setting. For slow flow, [`crate::stokes_terminal_velocity`] is a closed formula. [`crate::drag_coefficient`] uses the same `DragLaw` values.
/// The method is described in the article [Terminal velocity](https://en.wikipedia.org/wiki/Terminal_velocity).
///
/// # See also
///
/// [`drag_coefficient`] evaluates Cd; [`crate::terminal_velocity`] accepts a custom closure;
/// [`crate::stokes_terminal_velocity`] uses a closed form with a Reynolds limit of 1.
/// Precision: arithmetic and converted coefficients/bounds use `T`; transcendentals use matching `libm`, without final-only f32 rounding.
/// Delegated laws or caller closures retain their own precision policy.
///
/// # References
///
/// Method: `docs/methods/law.md`, section `settling_velocity`.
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

use crate::uncertain::{Measured, Uncertain, UncertainError};

/// Drag coefficient with independent measured Reynolds number and shape fields.
///
/// # Usage
/// Put each measurable shape field in `DragLaw<Measured<T>>`; the variant is exact.
/// Units and limits are those of [`drag_coefficient`].
///
/// # Errors
/// Returns the selected analytic uncertainty form's errors, including nominal errors.
///
/// # Examples
/// ```
/// use ricemath_fluid_particles::{law::{DragLaw, drag_coefficient_u}, uncertain::Measured};
/// let cd = drag_coefficient_u(DragLaw::Stokes, Measured::new(0.5_f64, 0.01)?)?;
/// assert_eq!(cd.value, 48.0);
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
/// Precision: nominal arithmetic is in `T`; analytic derivatives use f64.
///
/// # See also
/// [`settling_velocity_u`] propagates physical and shape measurements.
///
/// # References
///
/// Same method as `drag_coefficient`; its sources are listed there.
pub fn drag_coefficient_u<T: Float>(
    law: DragLaw<Measured<T>>,
    re: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    match law {
        DragLaw::Stokes => drag_basic::stokes_drag_coefficient_u(re),
        DragLaw::Oseen => drag_basic::oseen_drag_coefficient_u(re),
        DragLaw::SchillerNaumann => drag_basic::schiller_naumann_drag_coefficient_u(re),
        DragLaw::CliftGauvin => drag_curve::clift_gauvin_drag_coefficient_u(re),
        DragLaw::HaiderLevenspiel => drag_curve::haider_levenspiel_drag_coefficient_u(re),
        DragLaw::Morrison => drag_curve::morrison_drag_coefficient_u(re),
        DragLaw::Cheng => drag_simple::cheng_drag_coefficient_u(re),
        DragLaw::KhanRichardson => drag_simple::khan_richardson_drag_coefficient_u(re),
        DragLaw::SwameeOjha => drag_simple::swamee_ojha_drag_coefficient_u(re),
        DragLaw::Rouse => drag_simple::rouse_drag_coefficient_u(re),
        DragLaw::EngelundHansen => drag_simple::engelund_hansen_drag_coefficient_u(re),
        DragLaw::Graf => drag_simple::graf_drag_coefficient_u(re),
        DragLaw::MikhailovFreire => drag_simple::mikhailov_freire_drag_coefficient_u(re),
        DragLaw::Almedeij => drag_curve::almedeij_drag_coefficient_u(re),
        DragLaw::HolzerSommerfeld {
            sphericity,
            crosswise_sphericity,
        } => drag_shape::holzer_sommerfeld_drag_coefficient_u(re, sphericity, crosswise_sphericity),
        DragLaw::TranCong {
            diameter_ratio,
            circularity,
        } => drag_shape::tran_cong_drag_coefficient_u(re, diameter_ratio, circularity),
        DragLaw::HaiderLevenspielShape { sphericity } => {
            drag_shape::haider_levenspiel_shape_drag_coefficient_u(re, sphericity)
        }
        DragLaw::Ganser { sphericity } => drag_shape::ganser_drag_coefficient_u(re, sphericity),
    }
}

fn map_law<T, U>(law: DragLaw<T>, mut f: impl FnMut(T) -> U) -> DragLaw<U> {
    match law {
        DragLaw::Stokes => DragLaw::Stokes,
        DragLaw::Oseen => DragLaw::Oseen,
        DragLaw::SchillerNaumann => DragLaw::SchillerNaumann,
        DragLaw::CliftGauvin => DragLaw::CliftGauvin,
        DragLaw::HaiderLevenspiel => DragLaw::HaiderLevenspiel,
        DragLaw::Morrison => DragLaw::Morrison,
        DragLaw::Cheng => DragLaw::Cheng,
        DragLaw::KhanRichardson => DragLaw::KhanRichardson,
        DragLaw::SwameeOjha => DragLaw::SwameeOjha,
        DragLaw::Rouse => DragLaw::Rouse,
        DragLaw::EngelundHansen => DragLaw::EngelundHansen,
        DragLaw::Graf => DragLaw::Graf,
        DragLaw::MikhailovFreire => DragLaw::MikhailovFreire,
        DragLaw::Almedeij => DragLaw::Almedeij,
        DragLaw::HolzerSommerfeld {
            sphericity,
            crosswise_sphericity,
        } => DragLaw::HolzerSommerfeld {
            sphericity: f(sphericity),
            crosswise_sphericity: f(crosswise_sphericity),
        },
        DragLaw::TranCong {
            diameter_ratio,
            circularity,
        } => DragLaw::TranCong {
            diameter_ratio: f(diameter_ratio),
            circularity: f(circularity),
        },
        DragLaw::HaiderLevenspielShape { sphericity } => DragLaw::HaiderLevenspielShape {
            sphericity: f(sphericity),
        },
        DragLaw::Ganser { sphericity } => DragLaw::Ganser {
            sphericity: f(sphericity),
        },
    }
}

/// Settling velocity with independent physical measurements and measured shape fields.
///
/// # Usage
/// Units and limits match [`settling_velocity`]. The law variant is an exact setting.
/// Standard deviations are combined by the first-order independent-input rule.
///
/// # Errors
/// Nominal errors are preserved. A nonfinite or inconsistent slope returns
/// `UncertainError::Unavailable`; a two-standard-deviation domain crossing warns.
///
/// # Examples
/// ```
/// use ricemath_fluid_particles::{law::{DragLaw, settling_velocity_u}, uncertain::Measured};
/// let e = Measured::<f64>::exact;
/// let v = settling_velocity_u(DragLaw::Stokes, Measured::new(0.001, 1e-5)?, e(1100.0), e(1000.0), e(1.0), e(9.81))?;
/// assert!(v.std_dev > 0.0);
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
/// Precision: the nominal value is the plain `T` result bit for bit. Slopes use
/// f64 central differences with left/right and step-width agreement checks.
///
/// # See also
/// [`drag_coefficient_u`] uses analytic propagation for the selected law.
///
/// # References
///
/// Same method as `settling_velocity`; its sources are listed there.
pub fn settling_velocity_u<T: Float>(
    law: DragLaw<Measured<T>>,
    diameter: Measured<T>,
    rho_particle: Measured<T>,
    rho_fluid: Measured<T>,
    mu: Measured<T>,
    g: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let nominal_law = map_law(law, |m| m.value());
    let value = settling_velocity(
        nominal_law,
        diameter.value(),
        rho_particle.value(),
        rho_fluid.value(),
        mu.value(),
        g.value(),
    )?;
    let mut shape = [Measured::exact(T::ZERO); 2];
    let mut slots = shape.iter_mut();
    map_law(law, |m| {
        if let Some(slot) = slots.next() {
            *slot = m;
        }
    });
    let [a, b] = shape;
    let inputs = [diameter, rho_particle, rho_fluid, mu, g, a, b];
    let x = inputs.map(|m| m.value().to_f64());
    let u = inputs.map(|m| m.std_dev().to_f64());
    let f = |x: &[f64; 7]| {
        let [d, rp, rf, mu, g, a, b] = *x;
        let mut shape = [a, b].into_iter();
        let law = map_law(law, |_| shape.next().unwrap_or(0.0));
        settling_velocity(law, d, rp, rf, mu, g).ok().map(|v| [v])
    };
    let shape_names = match law {
        DragLaw::TranCong { .. } => ["diameter_ratio", "circularity"],
        _ => ["sphericity", "crosswise_sphericity"],
    };
    let [a, b] = shape_names;
    let ([sd], warning) = crate::numeric_slope::std_devs(
        f,
        &["diameter", "rho_particle", "rho_fluid", "mu", "g", a, b],
        &x,
        &u,
    )?;
    let std_dev = T::from_f64(sd);
    if !std_dev.is_finite() {
        return Err(crate::uncertain::unavailable(
            "propagated std_dev overflows",
        ));
    }
    Ok(Uncertain {
        value,
        std_dev,
        warning,
    })
}

#[rustfmt::skip]
#[path = "generated/law.rs"]
mod forms;
pub use forms::*;
