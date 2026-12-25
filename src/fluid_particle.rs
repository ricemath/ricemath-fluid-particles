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
///
/// # References
///
/// Method: `docs/methods/fluid_particle.md`, section `eotvos_number`.
///
/// The definition is written out in the method section.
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
///
/// # References
///
/// Method: `docs/methods/fluid_particle.md`, section `morton_number`.
///
/// The definition is written out in the method section.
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
///
/// # References
///
/// Method: `docs/methods/fluid_particle.md`, section `mendelson_bubble_velocity`.
///
/// Gap: source not yet in the register; no source text was read.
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
///
/// # References
///
/// Method: `docs/methods/fluid_particle.md`, section `davies_taylor_bubble_velocity`.
///
/// Gap: source not yet in the register; no source text was read.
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
///
/// # References
///
/// Method: `docs/methods/fluid_particle.md`, section `bubble_drag_coefficient_tomiyama_clean`.
///
/// Gap: source not yet in the register; no source text was read.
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
///
/// # References
///
/// Method: `docs/methods/fluid_particle.md`, section `bubble_drag_coefficient_tomiyama_contaminated`.
///
/// Gap: source not yet in the register; no source text was read.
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
///
/// # References
///
/// Method: `docs/methods/fluid_particle.md`, section `distorted_drag_coefficient_ishii_zuber`.
///
/// Gap: source not yet in the register; no source text was read.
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
///
/// # References
///
/// Method: `docs/methods/fluid_particle.md`, section `grace_terminal_velocity`.
///
/// Gap: source not yet in the register; no source text was read.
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
///
/// # References
///
/// Same method as `eotvos_number`; its sources are listed there.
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
///
/// # References
///
/// Same method as `eotvos_number`; its sources are listed there.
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

use crate::uncertain::{Dual, Warning, WarningKind};

type Core<const N: usize> = Result<Pair<N>, UncertainError>;
type Pair<const N: usize> = (Dual<N>, Option<Warning>);

fn morton_dual(x: [f64; 5], sd: [f64; 5], lower: [[f64; 5]; 5], full: bool) -> Core<5> {
    let names = ["rho_particle", "rho_fluid", "mu", "surface_tension", "g"];
    uncertain::guard_difference(x, sd, lower, names, (0, 1), full)?;
    let [rp, rf, mu, s, g] = Dual::vars(x);
    let (a, b) = (mu / s, mu / rf);
    Ok((g * ((rp - rf).abs() / s) * (a * a) * (b * b), None))
}

fn mendelson_dual(x: [f64; 4]) -> Pair<4> {
    let [d, rf, s, g] = Dual::vars(x);
    ((s.k(2.0) / rf / d + (g * d).k(0.5)).sqrt(), None)
}

fn davies_taylor_dual(x: [f64; 2]) -> Pair<2> {
    let [r, g] = Dual::vars(x);
    ((g * r).sqrt().k(2.0 / 3.0), None)
}

fn ishii_zuber_dual(x: [f64; 1]) -> Pair<1> {
    let [eo] = Dual::vars(x);
    (eo.sqrt().k(2.0 / 3.0), None)
}

// The result is the largest standard deviation of every branch (side of a max or min
// seam) that lies within two standard deviations of the nominal point. The seams are
// continuous kinks, so the step is 0 and the result is a corner with a warning.
fn tomiyama_core(
    x: [f64; 2],
    sd: [f64; 2],
    lower: [[f64; 2]; 2],
    lead: f64,
    cap: Option<f64>,
) -> Core<2> {
    let names = ["re", "eotvos"];
    let [re, eo] = Dual::vars(x);
    let a = (re.powf(0.687).k(0.15).plus(1.0)).k(lead) / re;
    let c = (eo / eo.plus(4.0)).k(8.0 / 3.0);
    let near_pair = |p: Dual<2>, q: Dual<2>| -> Result<bool, UncertainError> {
        let d = p - q;
        let s = uncertain::std_of(sd, d.d, lower, names)?;
        Ok(s > 0.0 && d.v.abs() <= 2.0 * s)
    };
    let mut set = [a; 3];
    let mut n = 1;
    let mut inner = a;
    if let Some(cap) = cap {
        let b = Dual::cst(cap) / re;
        inner = if b.v < a.v { b } else { a };
        if near_pair(a, b)? {
            set = [a, b, a];
            n = 2;
        } else {
            set = [inner; 3];
        }
    }
    if near_pair(inner, c)? {
        if let Some(slot) = set.get_mut(n) {
            *slot = c;
        }
        n += 1;
    } else if c.v > inner.v {
        set = [c; 3];
        n = 1;
    }
    let mut best = (f64::NEG_INFINITY, c);
    for cand in set.iter().take(n) {
        let s = uncertain::std_of(sd, cand.d, lower, names)?;
        if s > best.0 {
            best = (s, *cand);
        }
    }
    let warning = (n > 1).then_some(Warning {
        kind: WarningKind::NearLimit,
        input: "re",
    });
    Ok((best.1, warning))
}
fn tomiyama_clean_dual(x: [f64; 2], sd: [f64; 2], l: [[f64; 2]; 2], _f: bool) -> Core<2> {
    tomiyama_core(x, sd, l, 16.0, Some(48.0))
}
fn tomiyama_contaminated_dual(x: [f64; 2], sd: [f64; 2], l: [[f64; 2]; 2], _f: bool) -> Core<2> {
    tomiyama_core(x, sd, l, 24.0, None)
}

// Grace correlation: (velocity, Eo, Mo, H, Re) as derivative pairs. `H` switches the fit of
// `J` at 59.3; the output is continuous to about 1e-3 there, so the step `s` is computed
// and compared with 0.01 u at run time.
fn grace_branch(x: &[Dual<6>; 6], high: bool) -> [Dual<6>; 5] {
    let [d, rp, rf, mu, s, g] = *x;
    let delta = (rp - rf).abs();
    let eo = g * delta * d * (d / s);
    let (a, b) = (mu / s, mu / rf);
    let mo = g * (delta / s) * (a * a) * (b * b);
    let group = mo.powf(-0.149);
    let h = eo.k(4.0 / 3.0) * group * mu.k(1.0 / 0.0009).powf(-0.14);
    let j = if high {
        h.powf(0.441).k(3.42)
    } else {
        h.powf(0.757).k(0.94)
    };
    let re = group * j.plus(-0.857);
    [mu / rf / d * re, eo, mo, h, re]
}
fn grace_dual(x: [f64; 6], sd: [f64; 6], lower: &[[f64; 6]; 6], full: bool) -> Core<6> {
    let lower = *lower;
    let names = [
        "diameter",
        "rho_particle",
        "rho_fluid",
        "mu",
        "surface_tension",
        "g",
    ];
    uncertain::guard_difference(x, sd, lower, names, (1, 2), full)?;
    let vars = Dual::vars(x);
    let high = grace_branch(&vars, false)[3].v > 59.3;
    let [out, eo, mo, h, re] = grace_branch(&vars, high);
    let [other, ..] = grace_branch(&vars, !high);
    let sdh = uncertain::std_of(sd, h.d, lower, names)?;
    if sdh > 0.0 && (h.v - 59.3).abs() <= 2.0 * sdh {
        let su = uncertain::std_of(sd, out.d, lower, names)?;
        let so = uncertain::std_of(sd, other.d, lower, names)?;
        let (u, side) = if so > su { (so, other) } else { (su, out) };
        let [_, _, rf, mu, ..] = vars;
        let step = (0.94 * libm::pow(59.3, 0.757) - 3.42 * libm::pow(59.3, 0.441)).abs()
            * libm::pow(mo.v, -0.149)
            * mu.v
            / rf.v
            / x.first().copied().unwrap_or(1.0);
        if step > 0.01 * u {
            return Err(uncertain::unavailable(
                "terminal velocity jumps between the two fits of J at H = 59.3 (input diameter)",
            ));
        }
        let scale = if u > 0.0 { (u + step) / u } else { 1.0 };
        let result = Dual {
            v: side.v,
            d: side.d.map(|g| g * scale),
        };
        let warning = Some(Warning {
            kind: WarningKind::NearLimit,
            input: "diameter",
        });
        return Ok((result, warning));
    }
    let checks = [
        (eo, f64::NEG_INFINITY, 40.0, "diameter"),
        (mo, f64::NEG_INFINITY, 1e-3, "mu"),
        (h, 2.0, f64::INFINITY, "diameter"),
        (re, 0.1, f64::INFINITY, "diameter"),
    ];
    let mut warning = None;
    for (q, lo, hi, name) in checks {
        let s = uncertain::std_of(sd, q.d, lower, names)?;
        warning = warning.or_else(|| uncertain::near(q.v, s, lo, hi, name));
    }
    Ok((out, warning))
}

/// The Morton number with measured inputs, in the order of [`morton_number`].
///
/// # Usage
/// The value has the bits of the plain result; the standard deviation is first order, in
/// the unit of the result. Warns `near_limit` when an input interval of two standard
/// deviations reaches a limit or a corner.
/// # Errors
/// Wraps nominal errors in `Plain`; a standard deviation that is negative or nonfinite
/// names its input. An output without a single finite derivative is unavailable.
/// Precision: derivatives use f64, rounded once for f32 results.
/// # Examples
/// ```
/// use ricemath_fluid_particles::{fluid_particle::morton_number_u, uncertain::Measured};
/// let m = |v: f64| Measured::new(v, v * 0.01).unwrap();
/// let r = morton_number_u(m(3.0), m(1.0), m(1.0), m(1.0), m(9.0)).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
/// # See also
/// [`morton_number_propagate`]
///
/// # References
///
/// Same method as `morton_number`; its sources are listed there.
pub fn morton_number_u<T: Float>(
    rho_particle: Measured<T>,
    rho_fluid: Measured<T>,
    mu: Measured<T>,
    surface_tension: Measured<T>,
    g: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let inputs = [rho_particle, rho_fluid, mu, surface_tension, g];
    let values = inputs.map(Measured::value);
    let sd = inputs.map(Measured::std_dev);
    Ok(morton_number_propagation(values, sd, None, false)?.output)
}

/// The Morton number with the full gradient and optional correlations in plain-input order.
///
/// # Usage
/// `values` and `std_dev` follow the plain argument order. The correlation matrix defaults
/// to the identity and must be symmetric, with unit diagonal and positive semidefinite.
/// The gradient holds the partial derivative of every input, also of an exact one.
/// # Errors
/// Wraps nominal errors in `Plain`; rejects invalid standard deviations and correlations.
/// Nonfinite gradients or uncertainty are unavailable.
/// Precision: derivatives use f64, rounded once for f32 results.
/// # Examples
/// ```
/// use ricemath_fluid_particles::fluid_particle::morton_number_propagate;
/// let p = morton_number_propagate([3.0, 1.0, 1.0, 1.0, 9.0], [0.03, 0.01, 0.01, 0.01, 0.09], None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// ```
/// # See also
/// [`morton_number_u`]
///
/// # References
///
/// Same method as `morton_number`; its sources are listed there.
pub fn morton_number_propagate<T: Float>(
    values: [T; 5],
    std_dev: [T; 5],
    correlation: Option<[[T; 5]; 5]>,
) -> Result<Propagated<T, 5>, UncertainError> {
    morton_number_propagation(values, std_dev, correlation, true)
}

fn morton_number_propagation<T: Float>(
    values: [T; 5],
    sd: [T; 5],
    correlation: Option<[[T; 5]; 5]>,
    full: bool,
) -> Result<Propagated<T, 5>, UncertainError> {
    let [rho_particle, rho_fluid, mu, surface_tension, g] = values;
    let value = morton_number(rho_particle, rho_fluid, mu, surface_tension, g)?;
    let names = ["rho_particle", "rho_fluid", "mu", "surface_tension", "g"];
    uncertain::check_sd(sd, names)?;
    let lower = uncertain::factor(correlation)?;
    let x = values.map(Float::to_f64);
    let (dual, extra) = morton_dual(x, sd.map(Float::to_f64), lower, full)?;
    uncertain::assemble(
        value,
        sd,
        dual,
        lower,
        extra,
        [
            (0.0, f64::INFINITY),
            (0.0, f64::INFINITY),
            (0.0, f64::INFINITY),
            (0.0, f64::INFINITY),
            (0.0, f64::INFINITY),
        ],
        names,
        full,
        x,
    )
}

/// The Mendelson bubble velocity with measured inputs, in the order of [`mendelson_bubble_velocity`].
///
/// # Usage
/// The value has the bits of the plain result; the standard deviation is first order, in
/// the unit of the result. Warns `near_limit` when an input interval of two standard
/// deviations reaches a limit or a corner.
/// # Errors
/// Wraps nominal errors in `Plain`; a standard deviation that is negative or nonfinite
/// names its input. An output without a single finite derivative is unavailable.
/// Precision: derivatives use f64, rounded once for f32 results.
/// # Examples
/// ```
/// use ricemath_fluid_particles::{fluid_particle::mendelson_bubble_velocity_u, uncertain::Measured};
/// let m = |v: f64| Measured::new(v, v * 0.01).unwrap();
/// let r = mendelson_bubble_velocity_u(m(2.0), m(1.0), m(3.0), m(1.0)).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
/// # See also
/// [`mendelson_bubble_velocity_propagate`]
///
/// # References
///
/// Same method as `mendelson_bubble_velocity`; its sources are listed there.
///
/// Gap: same as `mendelson_bubble_velocity`; source not yet in the register; no source text was read.
pub fn mendelson_bubble_velocity_u<T: Float>(
    diameter: Measured<T>,
    rho_fluid: Measured<T>,
    surface_tension: Measured<T>,
    g: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let inputs = [diameter, rho_fluid, surface_tension, g];
    let values = inputs.map(Measured::value);
    let sd = inputs.map(Measured::std_dev);
    Ok(mendelson_bubble_velocity_propagation(values, sd, None, false)?.output)
}

/// The Mendelson bubble velocity with the full gradient and optional correlations in plain-input order.
///
/// # Usage
/// `values` and `std_dev` follow the plain argument order. The correlation matrix defaults
/// to the identity and must be symmetric, with unit diagonal and positive semidefinite.
/// The gradient holds the partial derivative of every input, also of an exact one.
/// # Errors
/// Wraps nominal errors in `Plain`; rejects invalid standard deviations and correlations.
/// Nonfinite gradients or uncertainty are unavailable.
/// Precision: derivatives use f64, rounded once for f32 results.
/// # Examples
/// ```
/// use ricemath_fluid_particles::fluid_particle::mendelson_bubble_velocity_propagate;
/// let p = mendelson_bubble_velocity_propagate([2.0, 1.0, 3.0, 1.0], [0.02, 0.01, 0.03, 0.01], None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// ```
/// # See also
/// [`mendelson_bubble_velocity_u`]
///
/// # References
///
/// Same method as `mendelson_bubble_velocity`; its sources are listed there.
///
/// Gap: same as `mendelson_bubble_velocity`; source not yet in the register; no source text was read.
pub fn mendelson_bubble_velocity_propagate<T: Float>(
    values: [T; 4],
    std_dev: [T; 4],
    correlation: Option<[[T; 4]; 4]>,
) -> Result<Propagated<T, 4>, UncertainError> {
    mendelson_bubble_velocity_propagation(values, std_dev, correlation, true)
}

fn mendelson_bubble_velocity_propagation<T: Float>(
    values: [T; 4],
    sd: [T; 4],
    correlation: Option<[[T; 4]; 4]>,
    full: bool,
) -> Result<Propagated<T, 4>, UncertainError> {
    let [diameter, rho_fluid, surface_tension, g] = values;
    let value = mendelson_bubble_velocity(diameter, rho_fluid, surface_tension, g)?;
    let names = ["diameter", "rho_fluid", "surface_tension", "g"];
    uncertain::check_sd(sd, names)?;
    let lower = uncertain::factor(correlation)?;
    let x = values.map(Float::to_f64);
    let (dual, extra) = mendelson_dual(x);
    uncertain::assemble(
        value,
        sd,
        dual,
        lower,
        extra,
        [
            (0.0, f64::INFINITY),
            (0.0, f64::INFINITY),
            (0.0, f64::INFINITY),
            (0.0, f64::INFINITY),
        ],
        names,
        full,
        x,
    )
}

/// The Davies-Taylor bubble velocity with measured inputs, in the order of [`davies_taylor_bubble_velocity`].
///
/// # Usage
/// The value has the bits of the plain result; the standard deviation is first order, in
/// the unit of the result. Warns `near_limit` when an input interval of two standard
/// deviations reaches a limit or a corner.
/// # Errors
/// Wraps nominal errors in `Plain`; a standard deviation that is negative or nonfinite
/// names its input. An output without a single finite derivative is unavailable.
/// Precision: derivatives use f64, rounded once for f32 results.
/// # Examples
/// ```
/// use ricemath_fluid_particles::{fluid_particle::davies_taylor_bubble_velocity_u, uncertain::Measured};
/// let m = |v: f64| Measured::new(v, v * 0.01).unwrap();
/// let r = davies_taylor_bubble_velocity_u(m(1.0), m(9.0)).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
/// # See also
/// [`davies_taylor_bubble_velocity_propagate`]
///
/// # References
///
/// Same method as `davies_taylor_bubble_velocity`; its sources are listed there.
///
/// Gap: same as `davies_taylor_bubble_velocity`; source not yet in the register; no source text was read.
pub fn davies_taylor_bubble_velocity_u<T: Float>(
    curvature_radius: Measured<T>,
    g: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let inputs = [curvature_radius, g];
    let values = inputs.map(Measured::value);
    let sd = inputs.map(Measured::std_dev);
    Ok(davies_taylor_bubble_velocity_propagation(values, sd, None, false)?.output)
}

/// The Davies-Taylor bubble velocity with the full gradient and optional correlations in plain-input order.
///
/// # Usage
/// `values` and `std_dev` follow the plain argument order. The correlation matrix defaults
/// to the identity and must be symmetric, with unit diagonal and positive semidefinite.
/// The gradient holds the partial derivative of every input, also of an exact one.
/// # Errors
/// Wraps nominal errors in `Plain`; rejects invalid standard deviations and correlations.
/// Nonfinite gradients or uncertainty are unavailable.
/// Precision: derivatives use f64, rounded once for f32 results.
/// # Examples
/// ```
/// use ricemath_fluid_particles::fluid_particle::davies_taylor_bubble_velocity_propagate;
/// let p = davies_taylor_bubble_velocity_propagate([1.0, 9.0], [0.01, 0.09], None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// ```
/// # See also
/// [`davies_taylor_bubble_velocity_u`]
///
/// # References
///
/// Same method as `davies_taylor_bubble_velocity`; its sources are listed there.
///
/// Gap: same as `davies_taylor_bubble_velocity`; source not yet in the register; no source text was read.
pub fn davies_taylor_bubble_velocity_propagate<T: Float>(
    values: [T; 2],
    std_dev: [T; 2],
    correlation: Option<[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError> {
    davies_taylor_bubble_velocity_propagation(values, std_dev, correlation, true)
}

fn davies_taylor_bubble_velocity_propagation<T: Float>(
    values: [T; 2],
    sd: [T; 2],
    correlation: Option<[[T; 2]; 2]>,
    full: bool,
) -> Result<Propagated<T, 2>, UncertainError> {
    let [curvature_radius, g] = values;
    let value = davies_taylor_bubble_velocity(curvature_radius, g)?;
    let names = ["curvature_radius", "g"];
    uncertain::check_sd(sd, names)?;
    let lower = uncertain::factor(correlation)?;
    let x = values.map(Float::to_f64);
    let (dual, extra) = davies_taylor_dual(x);
    uncertain::assemble(
        value,
        sd,
        dual,
        lower,
        extra,
        [(0.0, f64::INFINITY), (0.0, f64::INFINITY)],
        names,
        full,
        x,
    )
}

/// The clean-system Tomiyama bubble drag coefficient with measured inputs, in the order of [`bubble_drag_coefficient_tomiyama_clean`].
///
/// # Usage
/// The value has the bits of the plain result; the standard deviation is first order, in
/// the unit of the result. Warns `near_limit` when an input interval of two standard
/// deviations reaches a limit or a corner.
/// # Errors
/// Wraps nominal errors in `Plain`; a standard deviation that is negative or nonfinite
/// names its input. An output without a single finite derivative is unavailable.
/// Precision: derivatives use f64, rounded once for f32 results.
/// # Examples
/// ```
/// use ricemath_fluid_particles::{fluid_particle::bubble_drag_coefficient_tomiyama_clean_u, uncertain::Measured};
/// let m = |v: f64| Measured::new(v, v * 0.01).unwrap();
/// let r = bubble_drag_coefficient_tomiyama_clean_u(m(10000.0), m(4.0)).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
/// # See also
/// [`bubble_drag_coefficient_tomiyama_clean_propagate`]
///
/// # References
///
/// Same method as `bubble_drag_coefficient_tomiyama_clean`; its sources are listed there.
///
/// Gap: same as `bubble_drag_coefficient_tomiyama_clean`; source not yet in the register; no source text was read.
pub fn bubble_drag_coefficient_tomiyama_clean_u<T: Float>(
    re: Measured<T>,
    eotvos: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let inputs = [re, eotvos];
    let values = inputs.map(Measured::value);
    let sd = inputs.map(Measured::std_dev);
    Ok(bubble_drag_coefficient_tomiyama_clean_propagation(values, sd, None, false)?.output)
}

/// The clean-system Tomiyama bubble drag coefficient with the full gradient and optional correlations in plain-input order.
///
/// # Usage
/// `values` and `std_dev` follow the plain argument order. The correlation matrix defaults
/// to the identity and must be symmetric, with unit diagonal and positive semidefinite.
/// The gradient holds the partial derivative of every input, also of an exact one.
/// # Errors
/// Wraps nominal errors in `Plain`; rejects invalid standard deviations and correlations.
/// Nonfinite gradients or uncertainty are unavailable.
/// Precision: derivatives use f64, rounded once for f32 results.
/// # Examples
/// ```
/// use ricemath_fluid_particles::fluid_particle::bubble_drag_coefficient_tomiyama_clean_propagate;
/// let p = bubble_drag_coefficient_tomiyama_clean_propagate([10000.0, 4.0], [100.0, 0.04], None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// ```
/// # See also
/// [`bubble_drag_coefficient_tomiyama_clean_u`]
///
/// # References
///
/// Same method as `bubble_drag_coefficient_tomiyama_clean`; its sources are listed there.
///
/// Gap: same as `bubble_drag_coefficient_tomiyama_clean`; source not yet in the register; no source text was read.
pub fn bubble_drag_coefficient_tomiyama_clean_propagate<T: Float>(
    values: [T; 2],
    std_dev: [T; 2],
    correlation: Option<[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError> {
    bubble_drag_coefficient_tomiyama_clean_propagation(values, std_dev, correlation, true)
}

fn bubble_drag_coefficient_tomiyama_clean_propagation<T: Float>(
    values: [T; 2],
    sd: [T; 2],
    correlation: Option<[[T; 2]; 2]>,
    full: bool,
) -> Result<Propagated<T, 2>, UncertainError> {
    let [re, eotvos] = values;
    let value = bubble_drag_coefficient_tomiyama_clean(re, eotvos)?;
    let names = ["re", "eotvos"];
    uncertain::check_sd(sd, names)?;
    let lower = uncertain::factor(correlation)?;
    let x = values.map(Float::to_f64);
    let (dual, extra) = tomiyama_clean_dual(x, sd.map(Float::to_f64), lower, full)?;
    uncertain::assemble(
        value,
        sd,
        dual,
        lower,
        extra,
        [(0.0, f64::INFINITY), (0.0, f64::INFINITY)],
        names,
        full,
        x,
    )
}

/// The contaminated-system Tomiyama bubble drag coefficient with measured inputs, in the order of [`bubble_drag_coefficient_tomiyama_contaminated`].
///
/// # Usage
/// The value has the bits of the plain result; the standard deviation is first order, in
/// the unit of the result. Warns `near_limit` when an input interval of two standard
/// deviations reaches a limit or a corner.
/// # Errors
/// Wraps nominal errors in `Plain`; a standard deviation that is negative or nonfinite
/// names its input. An output without a single finite derivative is unavailable.
/// Precision: derivatives use f64, rounded once for f32 results.
/// # Examples
/// ```
/// use ricemath_fluid_particles::{fluid_particle::bubble_drag_coefficient_tomiyama_contaminated_u, uncertain::Measured};
/// let m = |v: f64| Measured::new(v, v * 0.01).unwrap();
/// let r = bubble_drag_coefficient_tomiyama_contaminated_u(m(1.0), m(1.0)).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
/// # See also
/// [`bubble_drag_coefficient_tomiyama_contaminated_propagate`]
///
/// # References
///
/// Same method as `bubble_drag_coefficient_tomiyama_contaminated`; its sources are listed there.
///
/// Gap: same as `bubble_drag_coefficient_tomiyama_contaminated`; source not yet in the register; no source text was read.
pub fn bubble_drag_coefficient_tomiyama_contaminated_u<T: Float>(
    re: Measured<T>,
    eotvos: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let inputs = [re, eotvos];
    let values = inputs.map(Measured::value);
    let sd = inputs.map(Measured::std_dev);
    Ok(bubble_drag_coefficient_tomiyama_contaminated_propagation(values, sd, None, false)?.output)
}

/// The contaminated-system Tomiyama bubble drag coefficient with the full gradient and optional correlations in plain-input order.
///
/// # Usage
/// `values` and `std_dev` follow the plain argument order. The correlation matrix defaults
/// to the identity and must be symmetric, with unit diagonal and positive semidefinite.
/// The gradient holds the partial derivative of every input, also of an exact one.
/// # Errors
/// Wraps nominal errors in `Plain`; rejects invalid standard deviations and correlations.
/// Nonfinite gradients or uncertainty are unavailable.
/// Precision: derivatives use f64, rounded once for f32 results.
/// # Examples
/// ```
/// use ricemath_fluid_particles::fluid_particle::bubble_drag_coefficient_tomiyama_contaminated_propagate;
/// let p = bubble_drag_coefficient_tomiyama_contaminated_propagate([1.0, 1.0], [0.01, 0.01], None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// ```
/// # See also
/// [`bubble_drag_coefficient_tomiyama_contaminated_u`]
///
/// # References
///
/// Same method as `bubble_drag_coefficient_tomiyama_contaminated`; its sources are listed there.
///
/// Gap: same as `bubble_drag_coefficient_tomiyama_contaminated`; source not yet in the register; no source text was read.
pub fn bubble_drag_coefficient_tomiyama_contaminated_propagate<T: Float>(
    values: [T; 2],
    std_dev: [T; 2],
    correlation: Option<[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError> {
    bubble_drag_coefficient_tomiyama_contaminated_propagation(values, std_dev, correlation, true)
}

fn bubble_drag_coefficient_tomiyama_contaminated_propagation<T: Float>(
    values: [T; 2],
    sd: [T; 2],
    correlation: Option<[[T; 2]; 2]>,
    full: bool,
) -> Result<Propagated<T, 2>, UncertainError> {
    let [re, eotvos] = values;
    let value = bubble_drag_coefficient_tomiyama_contaminated(re, eotvos)?;
    let names = ["re", "eotvos"];
    uncertain::check_sd(sd, names)?;
    let lower = uncertain::factor(correlation)?;
    let x = values.map(Float::to_f64);
    let (dual, extra) = tomiyama_contaminated_dual(x, sd.map(Float::to_f64), lower, full)?;
    uncertain::assemble(
        value,
        sd,
        dual,
        lower,
        extra,
        [(0.0, f64::INFINITY), (0.0, f64::INFINITY)],
        names,
        full,
        x,
    )
}

/// The Ishii-Zuber distorted drag coefficient with measured inputs, in the order of [`distorted_drag_coefficient_ishii_zuber`].
///
/// # Usage
/// The value has the bits of the plain result; the standard deviation is first order, in
/// the unit of the result. Warns `near_limit` when an input interval of two standard
/// deviations reaches a limit or a corner.
/// # Errors
/// Wraps nominal errors in `Plain`; a standard deviation that is negative or nonfinite
/// names its input. An output without a single finite derivative is unavailable.
/// Precision: derivatives use f64, rounded once for f32 results.
/// # Examples
/// ```
/// use ricemath_fluid_particles::{fluid_particle::distorted_drag_coefficient_ishii_zuber_u, uncertain::Measured};
/// let m = |v: f64| Measured::new(v, v * 0.01).unwrap();
/// let r = distorted_drag_coefficient_ishii_zuber_u(m(9.0)).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
/// # See also
/// [`distorted_drag_coefficient_ishii_zuber_propagate`]
///
/// # References
///
/// Same method as `distorted_drag_coefficient_ishii_zuber`; its sources are listed there.
///
/// Gap: same as `distorted_drag_coefficient_ishii_zuber`; source not yet in the register; no source text was read.
pub fn distorted_drag_coefficient_ishii_zuber_u<T: Float>(
    eotvos: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let inputs = [eotvos];
    let values = inputs.map(Measured::value);
    let sd = inputs.map(Measured::std_dev);
    Ok(distorted_drag_coefficient_ishii_zuber_propagation(values, sd, None, false)?.output)
}

/// The Ishii-Zuber distorted drag coefficient with the full gradient and optional correlations in plain-input order.
///
/// # Usage
/// `values` and `std_dev` follow the plain argument order. The correlation matrix defaults
/// to the identity and must be symmetric, with unit diagonal and positive semidefinite.
/// The gradient holds the partial derivative of every input, also of an exact one.
/// # Errors
/// Wraps nominal errors in `Plain`; rejects invalid standard deviations and correlations.
/// Nonfinite gradients or uncertainty are unavailable.
/// Precision: derivatives use f64, rounded once for f32 results.
/// # Examples
/// ```
/// use ricemath_fluid_particles::fluid_particle::distorted_drag_coefficient_ishii_zuber_propagate;
/// let p = distorted_drag_coefficient_ishii_zuber_propagate([9.0], [0.09], None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// ```
/// # See also
/// [`distorted_drag_coefficient_ishii_zuber_u`]
///
/// # References
///
/// Same method as `distorted_drag_coefficient_ishii_zuber`; its sources are listed there.
///
/// Gap: same as `distorted_drag_coefficient_ishii_zuber`; source not yet in the register; no source text was read.
pub fn distorted_drag_coefficient_ishii_zuber_propagate<T: Float>(
    values: [T; 1],
    std_dev: [T; 1],
    correlation: Option<[[T; 1]; 1]>,
) -> Result<Propagated<T, 1>, UncertainError> {
    distorted_drag_coefficient_ishii_zuber_propagation(values, std_dev, correlation, true)
}

fn distorted_drag_coefficient_ishii_zuber_propagation<T: Float>(
    values: [T; 1],
    sd: [T; 1],
    correlation: Option<[[T; 1]; 1]>,
    full: bool,
) -> Result<Propagated<T, 1>, UncertainError> {
    let [eotvos] = values;
    let value = distorted_drag_coefficient_ishii_zuber(eotvos)?;
    let names = ["eotvos"];
    uncertain::check_sd(sd, names)?;
    let lower = uncertain::factor(correlation)?;
    let x = values.map(Float::to_f64);
    let (dual, extra) = ishii_zuber_dual(x);
    uncertain::assemble(
        value,
        sd,
        dual,
        lower,
        extra,
        [(0.0, f64::INFINITY)],
        names,
        full,
        x,
    )
}

/// The Grace terminal velocity with measured inputs, in the order of [`grace_terminal_velocity`].
///
/// # Usage
/// The value has the bits of the plain result; the standard deviation is first order, in
/// the unit of the result. Warns `near_limit` when an input interval of two standard
/// deviations reaches a limit or a corner.
/// # Errors
/// Wraps nominal errors in `Plain`; a standard deviation that is negative or nonfinite
/// names its input. An output without a single finite derivative is unavailable.
/// Precision: derivatives use f64, rounded once for f32 results.
/// # Examples
/// ```
/// use ricemath_fluid_particles::{fluid_particle::grace_terminal_velocity_u, uncertain::Measured};
/// let m = |v: f64| Measured::new(v, v * 0.01).unwrap();
/// let r = grace_terminal_velocity_u(m(0.005), m(1.2), m(998.0), m(0.001), m(0.072), m(9.81)).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
/// # See also
/// [`grace_terminal_velocity_propagate`]
///
/// # References
///
/// Same method as `grace_terminal_velocity`; its sources are listed there.
///
/// Gap: same as `grace_terminal_velocity`; source not yet in the register; no source text was read.
pub fn grace_terminal_velocity_u<T: Float>(
    diameter: Measured<T>,
    rho_particle: Measured<T>,
    rho_fluid: Measured<T>,
    mu: Measured<T>,
    surface_tension: Measured<T>,
    g: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let inputs = [diameter, rho_particle, rho_fluid, mu, surface_tension, g];
    let values = inputs.map(Measured::value);
    let sd = inputs.map(Measured::std_dev);
    Ok(grace_terminal_velocity_propagation(values, sd, None, false)?.output)
}

/// The Grace terminal velocity with the full gradient and optional correlations in plain-input order.
///
/// # Usage
/// `values` and `std_dev` follow the plain argument order. The correlation matrix defaults
/// to the identity and must be symmetric, with unit diagonal and positive semidefinite.
/// The gradient holds the partial derivative of every input, also of an exact one.
/// # Errors
/// Wraps nominal errors in `Plain`; rejects invalid standard deviations and correlations.
/// Nonfinite gradients or uncertainty are unavailable.
/// Precision: derivatives use f64, rounded once for f32 results.
/// # Examples
/// ```
/// use ricemath_fluid_particles::fluid_particle::grace_terminal_velocity_propagate;
/// let p = grace_terminal_velocity_propagate([0.005, 1.2, 998.0, 0.001, 0.072, 9.81], [5e-05, 0.012, 9.98, 1e-05, 0.0007199999999999999, 0.0981], None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// ```
/// # See also
/// [`grace_terminal_velocity_u`]
///
/// # References
///
/// Same method as `grace_terminal_velocity`; its sources are listed there.
///
/// Gap: same as `grace_terminal_velocity`; source not yet in the register; no source text was read.
pub fn grace_terminal_velocity_propagate<T: Float>(
    values: [T; 6],
    std_dev: [T; 6],
    correlation: Option<[[T; 6]; 6]>,
) -> Result<Propagated<T, 6>, UncertainError> {
    grace_terminal_velocity_propagation(values, std_dev, correlation, true)
}

fn grace_terminal_velocity_propagation<T: Float>(
    values: [T; 6],
    sd: [T; 6],
    correlation: Option<[[T; 6]; 6]>,
    full: bool,
) -> Result<Propagated<T, 6>, UncertainError> {
    let [diameter, rho_particle, rho_fluid, mu, surface_tension, g] = values;
    let value = grace_terminal_velocity(diameter, rho_particle, rho_fluid, mu, surface_tension, g)?;
    let names = [
        "diameter",
        "rho_particle",
        "rho_fluid",
        "mu",
        "surface_tension",
        "g",
    ];
    uncertain::check_sd(sd, names)?;
    let lower = uncertain::factor(correlation)?;
    let x = values.map(Float::to_f64);
    let (dual, extra) = grace_dual(x, sd.map(Float::to_f64), &lower, full)?;
    uncertain::assemble(
        value,
        sd,
        dual,
        lower,
        extra,
        [
            (0.0, f64::INFINITY),
            (0.0, f64::INFINITY),
            (0.0, f64::INFINITY),
            (0.0, f64::INFINITY),
            (0.0, f64::INFINITY),
            (0.0, f64::INFINITY),
        ],
        names,
        full,
        x,
    )
}
