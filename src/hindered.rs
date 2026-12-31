//! Hindered settling of a suspension and the expansion of a fluidized bed: the exponents of
//! Richardson and Zaki, of Garside and Al-Dibouni and of Rowe, and the velocity and the
//! voidage relations.
//!
//! Row `HINDERED-SETTLING`; validated by `tests/hindered.rs` and specified in
//! `spec/hindered.yaml`.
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

use crate::error::{Error, check_finite, check_non_negative, check_positive, value};
use crate::float::Float;

/// Gives the exponent that tells how strongly a crowd of particles slows the settling. It also counts the effect of the tube wall.
///
/// Richardson-Zaki exponent with wall ratio `w`: `4.65 + 19.5 w` below Re 0.2,
/// `(4.35 + 17.5 w) Re^-0.03` below 1, `(4.45 + 18 w) Re^-0.1` below 200,
/// `4.45 Re^-0.1` below 500, and 2.39 thereafter.
///
/// # Usage
///
/// Use for a hindered-settling exponent that includes vessel-wall effects; use
/// [`rowe_exponent`] for a smooth fit without a wall ratio.
/// `re` is the dimensionless single-particle terminal Reynolds number, finite and >= 0.
/// `wall_ratio` is particle diameter / vessel diameter, finite in `[0, 1)`.
/// The exponent is dimensionless. Use matching diameter units; zero wall ratio
/// represents negligible confinement.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for an invalid argument, in argument order, or
/// [`Error::NoValue`] if the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_particles::richardson_zaki_exponent;
/// assert_eq!(richardson_zaki_exponent(500.0_f64, 0.0), Ok(2.39));
/// ```
///
/// # How it fits
///
/// Use the result as `n` in [`crate::hindered_settling_velocity`] or [`crate::expanded_bed_voidage`]. [`crate::garside_al_dibouni_exponent`] and [`crate::rowe_exponent`] are other fits, without a wall term.
///
/// # See also
///
/// [`rowe_exponent`] and [`garside_al_dibouni_exponent`] omit the wall ratio;
/// [`hindered_settling_velocity`] applies the exponent to a suspension.
/// Precision: arithmetic and converted coefficients/bounds use `T`; transcendentals use matching `libm`, without final-only f32 rounding.
///
/// # References
///
/// Method: `docs/methods/hindered.md`, section `richardson_zaki_exponent`.
/// - Richardson, J. F.; Zaki, W. N. (1954), The sedimentation of a suspension of uniform spheres under conditions of viscous flow. Chemical Engineering Science 3(2), 65-73. Role: formula. Locator: missing. Read: not read; the text was not  <<cut 10 chars by kit>>
/// - Gap: the cited work was not read (read: none, locator missing).
pub fn richardson_zaki_exponent<T: Float>(re: T, wall_ratio: T) -> Result<T, Error> {
    check_non_negative("re", re)?;
    check_non_negative("wall_ratio", wall_ratio)?;
    if wall_ratio >= T::ONE {
        return Err(Error::InvalidInput {
            name: "wall_ratio",
            reason: "must be less than 1",
        });
    }
    let n = if re < T::from_f64(0.2) {
        T::from_f64(4.65) + T::from_f64(19.5) * wall_ratio
    } else if re < T::from_f64(1.0) {
        (T::from_f64(4.35) + T::from_f64(17.5) * wall_ratio) * re.powf(T::from_f64(-0.03))
    } else if re < T::from_f64(200.0) {
        (T::from_f64(4.45) + T::from_f64(18.0) * wall_ratio) * re.powf(T::from_f64(-0.1))
    } else if re < T::from_f64(500.0) {
        T::from_f64(4.45) * re.powf(T::from_f64(-0.1))
    } else {
        T::from_f64(2.39)
    };
    value(n)
}

/// Gives the exponent for the slowdown of a crowd of particles, with the method of Garside and Al-Dibouni.
///
/// Garside-Al-Dibouni exponent `(5.1 + 2.7 a) / (1 + a)`, where `a = 0.1 Re^0.9`.
///
/// # Usage
///
/// Use for a smooth hindered-settling exponent without a wall correction; use
/// [`richardson_zaki_exponent`] when the vessel diameter matters.
/// `re` is the dimensionless single-particle terminal Reynolds number, finite and >= 0;
/// the returned exponent is dimensionless. Zero gives the low-Re limit.
/// Do not substitute the packed-bed Reynolds number.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] if `re` is invalid, or [`Error::NoValue`] if the
/// result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_particles::garside_al_dibouni_exponent;
/// assert_eq!(garside_al_dibouni_exponent(0.0_f64), Ok(5.1));
/// ```
///
/// # How it fits
///
/// Use the result in [`crate::hindered_settling_velocity`] or [`crate::expanded_bed_voidage`]. Compare with [`crate::richardson_zaki_exponent`] and [`crate::rowe_exponent`].
///
/// # See also
///
/// [`rowe_exponent`] uses another smooth fit; [`richardson_zaki_exponent`] includes walls;
/// [`hindered_settling_velocity`] applies the exponent.
/// Precision: arithmetic and converted coefficients/bounds use `T`; transcendentals use matching `libm`, without final-only f32 rounding.
///
/// # References
///
/// Method: `docs/methods/hindered.md`, section `garside_al_dibouni_exponent`.
/// - Garside, J.; Al-Dibouni, M. R. (1977), Velocity-Voidage Relationships for Fluidization and Sedimentation in Solid-Liquid Systems. Industrial & Engineering Chemistry Process Design and Development 16(2), 206-214. Role: formula. Locator <<cut 54 chars by kit>>
/// - Gap: the cited work was not read (read: none, locator missing).
pub fn garside_al_dibouni_exponent<T: Float>(re: T) -> Result<T, Error> {
    check_non_negative("re", re)?;
    let a = T::from_f64(0.1) * re.powf(T::from_f64(0.9));
    value((T::from_f64(5.1) + T::from_f64(2.7) * a) / (T::ONE + a))
}

/// Gives the exponent for the slowdown of a crowd of particles, with the method of Rowe.
///
/// Rowe exponent `(4.7 + 0.41 b) / (1 + 0.175 b)`, where `b = Re^0.75`.
///
/// # Usage
///
/// Use for Rowe's smooth hindered-settling exponent; use
/// [`richardson_zaki_exponent`] when a wall correction is needed.
/// `re` is the dimensionless single-particle terminal Reynolds number, finite and >= 0;
/// the returned exponent is dimensionless. Zero gives the low-Re limit.
/// Do not substitute the packed-bed Reynolds number.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] if `re` is invalid, or [`Error::NoValue`] if the
/// result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_particles::rowe_exponent;
/// assert_eq!(rowe_exponent(0.0_f64), Ok(4.7));
/// ```
///
/// # How it fits
///
/// Use the result in [`crate::hindered_settling_velocity`] or [`crate::expanded_bed_voidage`]. Compare with [`crate::richardson_zaki_exponent`] and [`crate::garside_al_dibouni_exponent`].
///
/// # See also
///
/// [`garside_al_dibouni_exponent`] uses another smooth fit;
/// [`richardson_zaki_exponent`] includes walls; [`hindered_settling_velocity`] applies the exponent.
/// Precision: arithmetic and converted coefficients/bounds use `T`; transcendentals use matching `libm`, without final-only f32 rounding.
///
/// # References
///
/// Method: `docs/methods/hindered.md`, section `rowe_exponent`.
/// - Rowe, P. N. (1987), A convenient empirical equation for estimation of the Richardson-Zaki exponent. Chemical Engineering Science 42(11), 2795-2796. Role: formula. Locator: missing. Read: not read; the text was not available.
/// - Gap: the cited work was not read (read: none, locator missing).
pub fn rowe_exponent<T: Float>(re: T) -> Result<T, Error> {
    check_non_negative("re", re)?;
    let b = re.powf(T::from_f64(0.75));
    value((T::from_f64(4.7) + T::from_f64(0.41) * b) / (T::ONE + T::from_f64(0.175) * b))
}

/// Tells you how fast a particle settles in a crowd, when you know how fast it settles alone.
///
/// Hindered settling velocity `v_terminal * voidage^n`, retaining the terminal velocity's sign.
///
/// # Usage
///
/// Use to reduce an isolated particle's terminal velocity for a suspension; use
/// [`expanded_bed_voidage`] to solve for voidage instead.
/// `v_terminal` is finite, in velocity units (for example m/s), and retains its sign.
/// `voidage` is a finite fluid volume fraction in `(0, 1]`; `n` is finite and >= 0,
/// both dimensionless. The result has the same units as `v_terminal`.
/// Use fluid fraction, not solids fraction; voidage 1 or exponent 0 gives `v_terminal`.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for an invalid argument, in argument order, or
/// [`Error::NoValue`] if the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_particles::hindered_settling_velocity;
/// assert_eq!(hindered_settling_velocity(-2.0_f64, 0.5, 2.0), Ok(-0.5));
/// ```
///
/// # How it fits
///
/// Find `v_terminal` with [`crate::stokes_terminal_velocity`] or [`crate::terminal_velocity`], and `n` with [`crate::richardson_zaki_exponent`], [`crate::garside_al_dibouni_exponent`] or [`crate::rowe_exponent`]. [`crate::expanded_bed_void <<cut 25 chars by kit>>
/// The method is described in the article [Sedimentation](https://en.wikipedia.org/wiki/Sedimentation).
///
/// # See also
///
/// [`expanded_bed_voidage`] inverts this relation; [`richardson_zaki_exponent`] and
/// [`rowe_exponent`] estimate `n`; [`crate::settling_velocity`] supplies isolated-particle speed.
/// Precision: arithmetic and converted coefficients/bounds use `T`; transcendentals use matching `libm`, without final-only f32 rounding.
///
/// # References
///
/// Method: `docs/methods/hindered.md`, section `hindered_settling_velocity`.
/// - Richardson, J. F.; Zaki, W. N. (1954), The sedimentation of a suspension of uniform spheres under conditions of viscous flow. Chemical Engineering Science 3(2), 65-73. Role: formula. Locator: missing. Read: not read; the text was not  <<cut 10 chars by kit>>
/// - Gap: the cited work was not read (read: none, locator missing).
pub fn hindered_settling_velocity<T: Float>(v_terminal: T, voidage: T, n: T) -> Result<T, Error> {
    check_finite("v_terminal", v_terminal)?;
    check_positive("voidage", voidage)?;
    if voidage > T::ONE {
        return Err(Error::
KIT NOTE, NOT FILE CONTENT: this output was shortened by the kit; the file on disk is whole; show a part with sed -n A,Bp FILE (kit removed 41725 bytes)
