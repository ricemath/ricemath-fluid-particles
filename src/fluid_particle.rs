//! Bubbles and drops beyond the creeping flow of Hadamard and Rybczynski
//! ([`crate::drag_shape`]): dimensionless groups, rise velocities and drag coefficients.
//!
//! Commonly quoted forms; no source text was read (`read: none`, locator `missing`):
//!
//! - H. D. Mendelson, `AIChE` Journal, 1967 (wave analogy).
//! - R. M. Davies and G. I. Taylor, Proceedings of the Royal Society A, 1950 (spherical cap).
//! - A. Tomiyama and others, JSME International Journal B, 1998 (bubble drag).
//! - M. Ishii and N. Zuber, `AIChE` Journal, 1979 (distorted particles).
//! - J. R. Grace, T. Wairegi and T. H. Nguyen, Transactions of the Institution of Chemical
//!   Engineers, 1976 (also in Clift, Grace and Weber, Bubbles, Drops, and Particles, 1978).

use crate::error::{Error, check_non_negative, check_positive, value};
use crate::float::Float;

fn density_difference<T: Float>(rho_particle: T, rho_fluid: T) -> Result<T, Error> {
    check_positive("rho_particle", rho_particle)?;
    check_positive("rho_fluid", rho_fluid)?;
    Ok((rho_particle - rho_fluid).abs())
}

/// The Eötvös (Bond) number `g |rho_particle - rho_fluid| diameter^2 / surface_tension`.
///
/// # Usage
///
/// SI: m, kg/m^3, N/m, m/s^2; no unit. `diameter` is the volume-equivalent diameter.
///
/// # Errors
///
/// [`Error::InvalidInput`] for a non-positive input; [`Error::NoValue`] on overflow.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_particles::fluid_particle::eotvos_number;
/// assert_eq!(eotvos_number(0.5_f64, 1.0, 9.0, 4.0, 2.0), Ok(1.0));
/// ```
///
/// Precision: all arithmetic is in `T`.
///
/// # See also
///
/// - [`morton_number`]
pub fn eotvos_number<T: Float>(
    diameter: T,
    rho_particle: T,
    rho_fluid: T,
    surface_tension: T,
    g: T,
) -> Result<T, Error> {
    check_positive("diameter", diameter)?;
    let drho = density_difference(rho_particle, rho_fluid)?;
    check_positive("surface_tension", surface_tension)?;
    check_positive("g", g)?;
    value(g * drho * diameter * (diameter / surface_tension))
}

/// The Morton number `g mu^4 |rho_particle - rho_fluid| / (rho_fluid^2 surface_tension^3)`.
///
/// # Usage
///
/// SI: kg/m^3, Pa s (continuous phase), N/m, m/s^2; no unit. In `f32` a value below the
/// smallest subnormal number is 0.
///
/// # Errors
///
/// [`Error::InvalidInput`] for a non-positive input; [`Error::NoValue`] on overflow.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_particles::fluid_particle::morton_number;
/// assert_eq!(morton_number(1.0_f64, 3.0, 1.0, 1.0, 9.0), Ok(2.0));
/// ```
///
/// Precision: all arithmetic is in `T`.
///
/// # See also
///
/// - [`eotvos_number`]
pub fn morton_number<T: Float>(
    rho_particle: T,
    rho_fluid: T,
    mu: T,
    surface_tension: T,
    g: T,
) -> Result<T, Error> {
    let drho = density_difference(rho_particle, rho_fluid)?;
    check_positive("mu", mu)?;
    check_positive("surface_tension", surface_tension)?;
    check_positive("g", g)?;
    // Grouped so that no intermediate power leaves the range of f32.
    let a = mu / surface_tension;
    let b = mu / rho_fluid;
    value(g * (drho / surface_tension) * (a * a) * (b * b))
}

/// Terminal rise velocity of a bubble by the wave analogy of Mendelson:
/// `sqrt(2 surface_tension / (rho_fluid diameter) + g diameter / 2)`.
///
/// # Usage
///
/// SI; result m/s. For distorted and cap bubbles in low-viscosity liquids (about
/// `diameter > 1.3 mm` in pure water). The crate does not check that regime.
///
/// # Errors
///
/// [`Error::InvalidInput`] for a non-positive input; [`Error::NoValue`] on overflow.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_particles::fluid_particle::mendelson_bubble_velocity;
/// assert_eq!(mendelson_bubble_velocity(2.0_f64, 1.0, 3.0, 1.0), Ok(2.0));
/// ```
///
/// Precision: all arithmetic is in `T`; the root uses `libm`.
///
/// # See also
///
/// - [`davies_taylor_bubble_velocity`], [`grace_terminal_velocity`].
pub fn mendelson_bubble_velocity<T: Float>(
    diameter: T,
    rho_fluid: T,
    surface_tension: T,
    g: T,
) -> Result<T, Error> {
    check_positive("diameter", diameter)?;
    check_positive("rho_fluid", rho_fluid)?;
    check_positive("surface_tension", surface_tension)?;
    check_positive("g", g)?;
    value((T::TWO * surface_tension / rho_fluid / diameter + g * diameter * T::HALF).sqrt())
}

/// Rise velocity of a spherical-cap bubble (Davies and Taylor): `(2/3) sqrt(g R)`.
///
/// # Usage
///
/// `curvature_radius` R is the radius of curvature of the cap (m), not the equivalent
/// diameter; `g` in m/s^2; result m/s.
///
/// # Errors
///
/// [`Error::InvalidInput`] for a non-positive input; [`Error::NoValue`] on overflow.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_particles::fluid_particle::davies_taylor_bubble_velocity;
/// assert_eq!(davies_taylor_bubble_velocity(1.0_f64, 9.0), Ok(2.0));
/// ```
///
/// Precision: all arithmetic is in `T`; the root uses `libm`.
///
/// # See also
///
/// - [`mendelson_bubble_velocity`]
pub fn davies_taylor_bubble_velocity<T: Float>(curvature_radius: T, g: T) -> Result<T, Error> {
    check_positive("curvature_radius", curvature_radius)?;
    check_positive("g", g)?;
    value(T::TWO * (g * curvature_radius).sqrt() / T::from_f64(3.0))
}

fn tomiyama<T: Float>(re: T, eotvos: T, lead: f64, cap: Option<f64>) -> Result<T, Error> {
    check_positive("re", re)?;
    check_non_negative("eotvos", eotvos)?;
    let c = T::from_f64;
    let mut viscous = c(lead) / re * (T::ONE + c(0.15) * re.powf(c(0.687)));
    if let Some(cap) = cap {
        viscous = viscous.min(c(cap) / re);
    }
    value(viscous.max(c(8.0) / c(3.0) * (eotvos / (eotvos + c(4.0)))))
}

/// Bubble drag coefficient of Tomiyama and others, pure system:
/// `max(min(16/Re (1 + 0.15 Re^0.687), 48/Re), 8/3 Eo/(Eo + 4))`.
///
/// # Usage
///
/// `re > 0` and `eotvos >= 0`, both without unit.
///
/// # Errors
///
/// [`Error::InvalidInput`] for `re` or `eotvos`; [`Error::NoValue`] on overflow.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_particles::fluid_particle::bubble_drag_coefficient_tomiyama_clean;
/// assert_eq!(bubble_drag_coefficient_tomiyama_clean(1e4_f64, 4.0), Ok(8.0 / 3.0 * 0.5));
/// ```
///
/// Precision: all arithmetic is in `T`; powers use `libm`.
///
/// # See also
///
/// - [`bubble_drag_coefficient_tomiyama_contaminated`]
pub fn bubble_drag_coefficient_tomiyama_clean<T: Float>(re: T, eotvos: T) -> Result<T, Error> {
    tomiyama(re, eotvos, 16.0, Some(48.0))
}

/// Bubble drag coefficient of Tomiyama and others, contaminated system:
/// `max(24/Re (1 + 0.15 Re^0.687), 8/3 Eo/(Eo + 4))`.
///
/// # Usage
///
/// `re > 0` and `eotvos >= 0`, both without unit.
///
/// # Errors
///
/// [`Error::InvalidInput`] for `re` or `eotvos`; [`Error::NoValue`] on overflow.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_particles::fluid_particle::bubble_drag_coefficient_tomiyama_contaminated;
/// let cd = bubble_drag_coefficient_tomiyama_contaminated(1.0_f64, 0.0).unwrap();
/// assert!((cd - 27.6).abs() < 1e-12);
/// ```
///
/// Precision: all arithmetic is in `T`; powers use `libm`.
///
/// # See also
///
/// - [`bubble_drag_coefficient_tomiyama_clean`]
pub fn bubble_drag_coefficient_tomiyama_contaminated<T: Float>(
    re: T,
    eotvos: T,
) -> Result<T, Error> {
    tomiyama(re, eotvos, 24.0, None)
}

/// Drag coefficient of a distorted bubble or drop (Ishii and Zuber): `(2/3) sqrt(Eo)`.
///
/// # Usage
///
/// `eotvos > 0`, without unit. Only for the distorted regime, which the crate does not check.
///
/// # Errors
///
/// [`Error::InvalidInput`] for `eotvos`.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_particles::fluid_particle::distorted_drag_coefficient_ishii_zuber;
/// assert_eq!(distorted_drag_coefficient_ishii_zuber(9.0_f64), Ok(2.0));
/// ```
///
/// Precision: all arithmetic is in `T`; the root uses `libm`.
///
/// # See also
///
/// - [`bubble_drag_coefficient_tomiyama_clean`]
pub fn distorted_drag_coefficient_ishii_zuber<T: Float>(eotvos: T) -> Result<T, Error> {
    check_positive("eotvos", eotvos)?;
    value(T::TWO * eotvos.sqrt() / T::from_f64(3.0))
}

/// Terminal velocity (magnitude) of a bubble or drop by the correlation of Grace and others,
/// for a contaminated system.
///
/// With `H = 4/3 Eo Mo^-0.149 (mu / 0.0009)^-0.14`, `J = 0.94 H^0.757` for `H <= 59.3`
/// (else `3.42 H^0.441`) and `Re = Mo^-0.149 (J - 0.857)`.
///
/// # Usage
///
/// SI only (the reference viscosity of water is 0.0009 Pa s): m, kg/m^3, Pa s (continuous
/// phase), N/m, m/s^2; result m/s. Stated range: `Mo < 1e-3`, `Eo < 40`, `Re > 0.1`,
/// and `H > 2`.
///
/// # Errors
///
/// [`Error::InvalidInput`] for an input outside its domain (equal densities included),
/// [`Error::OutOfRange`] `"mu"` for `Mo`, `"diameter"` for `Eo`, `H` or `Re`.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_particles::fluid_particle::grace_terminal_velocity;
/// let v = grace_terminal_velocity(5e-3_f64, 1.2, 998.0, 1e-3, 0.072, 9.81).unwrap();
/// assert!(v > 0.1 && v < 0.4);
/// ```
///
/// Precision: all arithmetic is in `T`; powers use `libm`. In `f32` the Morton number of a
/// low-viscosity liquid is near the small end of the range but stays normal above `1e-37`.
///
/// # See also
///
/// - [`mendelson_bubble_velocity`], [`crate::drag_shape::hadamard_rybczynski_terminal_velocity`].
pub fn grace_terminal_velocity<T: Float>(
    diameter: T,
    rho_particle: T,
    rho_fluid: T,
    mu: T,
    surface_tension: T,
    g: T,
) -> Result<T, Error> {
    let eo = eotvos_number(diameter, rho_particle, rho_fluid, surface_tension, g)?;
    let mo = morton_number(rho_particle, rho_fluid, mu, surface_tension, g)?;
    let c = T::from_f64;
    if mo <= T::ZERO {
        return Err(Error::InvalidInput {
            name: "rho_particle",
            reason: "the Morton number must be greater than 0",
        });
    }
    if mo >= c(1e-3) {
        return Err(Error::OutOfRange {
            name: "mu",
            reason: "the Morton number must be below 1e-3",
        });
    }
    let outside = Error::OutOfRange {
        name: "diameter",
        reason: "needs Eo < 40, H > 2 and Re > 0.1",
    };
    let group = mo.powf(c(-0.149));
    let h = c(4.0) / c(3.0) * eo * group * (mu / c(0.0009)).powf(c(-0.14));
    if eo >= c(40.0) || h <= T::TWO {
        return Err(outside);
    }
    let j = if h <= c(59.3) {
        c(0.94) * h.powf(c(0.757))
    } else {
        c(3.42) * h.powf(c(0.441))
    };
    let re = group * (j - c(0.857));
    if re <= c(0.1) {
        return Err(outside);
    }
    value(mu / rho_fluid / diameter * re)
}

use crate::uncertain::{self, Measured, Propagated, Uncertain, UncertainError};

/// Eötvös number with measured inputs, in the order of [`eotvos_number`].
///
/// # Usage
/// Uses the plain value with identical bits and first-order uncertainty in the same units.
/// A positive input whose two-standard-deviation interval reaches zero warns about that input.
/// Uncertain densities whose difference can reach zero have no single derivative.
/// Derivatives and covariance use f64; f32 uncertainty is rounded once at the end.
/// # Errors
/// Wraps nominal errors in `Plain`. Returns unavailable for an uncertain density
/// difference near zero, or for a nonfinite uncertainty. Exact density derivatives
/// are not required by this form.
/// Precision: derivative and uncertainty arithmetic use f64, rounded once for f32 results.
/// # Examples
/// ```
/// use ricemath_fluid_particles::{fluid_particle::eotvos_number_u, uncertain::Measured};
/// let x = Measured::exact;
/// let result = eotvos_number_u(Measured::new(0.5_f64, 0.01).unwrap(), x(1.0), x(9.0), x(4.0), x(2.0)).unwrap();
/// assert!(result.std_dev > 0.0);
/// ```
/// # See also
/// [`eotvos_number_propagate`]
pub fn eotvos_number_u<T: Float>(
    diameter: Measured<T>,
    rho_particle: Measured<T>,
    rho_fluid: Measured<T>,
    surface_tension: Measured<T>,
    g: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let inputs = [diameter, rho_particle, rho_fluid, surface_tension, g];
    let values = inputs.map(Measured::value);
    let sd = inputs.map(Measured::std_dev);
    Ok(eotvos_propagation(values, sd, None, false)?.output)
}

/// Eötvös number with the full gradient and optional correlations in plain-input order.
///
/// # Usage
/// `values` and `std_dev` hold diameter, particle density, fluid density, surface tension,
/// and gravity. Correlation defaults to identity and must be symmetric, unit diagonal and
/// positive semidefinite. Density equality is unavailable even when all inputs are exact.
/// # Errors
/// Wraps nominal errors in `Plain`; rejects invalid standard deviations and correlations.
/// A density difference within two standard deviations of zero is unavailable.
/// Nonfinite gradients or uncertainty are unavailable.
/// Precision: derivative and uncertainty arithmetic use f64, rounded once for f32 results.
/// # Examples
/// ```
/// use ricemath_fluid_particles::fluid_particle::eotvos_number_propagate;
/// let p = eotvos_number_propagate([0.5_f64, 1.0, 9.0, 4.0, 2.0], [0.01, 0.0, 0.0, 0.0, 0.0], None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// ```
/// # See also
/// [`eotvos_number_u`]
pub fn eotvos_number_propagate<T: Float>(
    values: [T; 5],
    std_dev: [T; 5],
    correlation: Option<[[T; 5]; 5]>,
) -> Result<Propagated<T, 5>, UncertainError> {
    eotvos_propagation(values, std_dev, correlation, true)
}

fn eotvos_propagation<T: Float>(
    values: [T; 5],
    sd: [T; 5],
    correlation: Option<[[T; 5]; 5]>,
    full: bool,
) -> Result<Propagated<T, 5>, UncertainError> {
    let [diameter, rho_particle, rho_fluid, surface_tension, g] = values;
    let value = eotvos_number(diameter, rho_particle, rho_fluid, surface_tension, g)?;
    let names = [
        "diameter",
        "rho_particle",
        "rho_fluid",
        "surface_tension",
        "g",
    ];
    let lower = uncertain::factor(correlation)?;
    let density_sd = uncertain::finish(
        0.0_f64,
        sd.map(Float::to_f64),
        [0.0, 1.0, -1.0, 0.0, 0.0],
        lower,
        None,
        names,
    )?
    .output
    .std_dev;
    let [d, rp, rf, sigma, gravity] = values.map(Float::to_f64);
    let delta = rp - rf;
    let [_, up, uf, _, _] = sd;
    if (delta == 0.0 && (full || up > T::ZERO || uf > T::ZERO))
        || (density_sd > 0.0 && delta.abs() <= 2.0 * density_sd)
    {
        return Err(uncertain::unavailable(
            "rho_particle - rho_fluid has no single derivative near zero",
        ));
    }
    let sign = if delta > 0.0 {
        1.0
    } else if delta < 0.0 {
        -1.0
    } else {
        0.0
    };
    let coefficient = gravity * d * (d / sigma);
    let nominal = coefficient * delta.abs();
    let mut gradient = [
        2.0 * nominal / d,
        coefficient * sign,
        -coefficient * sign,
        -nominal / sigma,
        nominal / gravity,
    ];
    // `_u` does not promise the derivative of an exact input.
    if !full {
        for (s, derivative) in sd.iter().zip(&mut gradient) {
            if *s == T::ZERO {
                *derivative = 0.0;
            }
        }
    }
    let warning = values.iter().zip(sd).zip(names).find_map(|((v, s), name)| {
        uncertain::near(v.to_f64(), s.to_f64(), 0.0, f64::INFINITY, name)
    });
    uncertain::finish(value, sd, gradient, lower, warning, names)
}
