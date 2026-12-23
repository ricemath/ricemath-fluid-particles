//! First-order uncertainty propagation, with optional input correlations.
//!
//! Nominal values use the plain API. Derivatives and covariance calculations use f64,
//! including for f32 callers; only the returned uncertainty and gradient are rounded.
use core::fmt;
use crate::{Error, Float};

/// An input and its standard deviation, in the same units.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Measured<T> { value: T, std_dev: T }
impl<T: Float> Measured<T> {
    /// Check a standard deviation; the receiving function checks the nominal value.
    /// # Usage
    /// Pass a finite nonnegative standard deviation in the input's units.
    /// # Errors
    /// Returns `BadStdDev` for negative or nonfinite standard deviation.
    /// # Examples
    /// ```
    /// use ricemath_fluid_particles::uncertain::Measured;
    /// assert!(Measured::new(1.0_f64, 0.1).is_ok());
    /// ```
    /// # See also
    /// [`Self::exact`]
    pub fn new(value: T, std_dev: T) -> Result<Self, UncertainError> {
        if !std_dev.is_finite() || std_dev < T::ZERO {
            return Err(UncertainError::BadStdDev { input: "" });
        }
        Ok(Self { value, std_dev })
    }
    /// Construct an exact input.
    /// # Usage
    /// The receiving function still checks the value's range.
    /// # Examples
    /// ```
    /// use ricemath_fluid_particles::uncertain::Measured;
    /// assert_eq!(Measured::exact(2.0_f64).std_dev(), 0.0);
    /// ```
    /// # See also
    /// [`Self::new`]
    pub fn exact(value: T) -> Self { Self { value, std_dev: T::ZERO } }
    /// Read the nominal value.
    /// # Usage
    /// Returns the original input without rounding.
    /// # Examples
    /// ```
    /// use ricemath_fluid_particles::uncertain::Measured;
    /// assert_eq!(Measured::exact(2.0_f64).value(), 2.0);
    /// ```
    /// # See also
    /// [`Self::std_dev`]
    pub fn value(self) -> T { self.value }
    /// Read the standard deviation.
    /// # Usage
    /// Its unit is the input's unit.
    /// # Examples
    /// ```
    /// use ricemath_fluid_particles::uncertain::Measured;
    /// assert_eq!(Measured::exact(2.0_f64).std_dev(), 0.0);
    /// ```
    /// # See also
    /// [`Self::value`]
    pub fn std_dev(self) -> T { self.std_dev }
}
/// A condition that merits attention without making the result unavailable.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum WarningKind { /// The two-standard-deviation interval reaches a limit or corner.
    NearLimit }
/// A warning identifying the affected input.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Warning { /// The warning category.
    pub kind: WarningKind, /// The input name.
    pub input: &'static str }
impl fmt::Display for Warning {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { write!(f, "near_limit: {}", self.input) }
}
/// A value with a first-order standard deviation and an optional warning.
#[derive(Debug, Clone, Copy, PartialEq)]
#[must_use]
pub struct Uncertain<T> { /// The unchanged plain value.
    pub value: T, /// The propagated standard deviation.
    pub std_dev: T, /// A range or corner warning.
    pub warning: Option<Warning> }
impl<T: fmt::Display> fmt::Display for Uncertain<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} +/- {}", self.value, self.std_dev)?;
        if let Some(w) = self.warning { write!(f, " (warning: {w})")?; }
        Ok(())
    }
}
/// An output for which no finite, single-valued linear uncertainty exists.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Unavailable { /// Explanation naming the affected input.
    pub reason: &'static str }
impl fmt::Display for Unavailable {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { write!(f, "unavailable: {}", self.reason) }
}
/// One independently available output of a multi-output calculation.
pub type Field<T> = Result<Uncertain<T>, Unavailable>;
/// Failure of an uncertain call; the plain error type is unchanged.
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub enum UncertainError {
    /// An input standard deviation is negative or nonfinite.
    BadStdDev { /// Name of the input, or empty for a standalone constructor.
        input: &'static str },
    /// A correlation matrix fails validation.
    BadCorrelation { /// Explanation of the invalid matrix.
        reason: &'static str },
    /// There is no finite, single-valued uncertainty.
    Unavailable(Unavailable),
    /// The nominal call failed its existing checks.
    Plain(Error),
}
impl fmt::Display for UncertainError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BadStdDev { input: "" } => f.write_str("std_dev is negative, infinite or NaN"),
            Self::BadStdDev { input } => write!(f, "std_dev of input `{input}` is negative, infinite or NaN"),
            Self::BadCorrelation { reason } => write!(f, "correlation matrix {reason}"),
            Self::Unavailable(u) => u.fmt(f),
            Self::Plain(e) => e.fmt(f),
        }
    }
}
impl core::error::Error for UncertainError {}
impl From<Error> for UncertainError { fn from(e: Error) -> Self { Self::Plain(e) } }
/// A propagated output and the full gradient in plain-input order.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Propagated<T, const N: usize> { /// Value, uncertainty and warning.
    pub output: Uncertain<T>, /// Partial derivatives, including those of exact inputs.
    pub gradient: [T; N] }

pub(crate) fn unavailable(reason: &'static str) -> UncertainError {
    UncertainError::Unavailable(Unavailable { reason })
}
pub(crate) fn near(value: f64, sd: f64, lower: f64, upper: f64, input: &'static str) -> Option<Warning> {
    if sd > 0.0 && (value - 2.0 * sd <= lower || value + 2.0 * sd > upper) {
        Some(Warning { kind: WarningKind::NearLimit, input })
    } else { None }
}

// Cholesky with semidefinite pivots; small residuals are bounded by rounding error.
// Exact symmetry and unit diagonal are required before factorization.
pub(crate) fn factor<T: Float, const N: usize>(correlation: Option<[[T; N]; N]>) -> Result<[[f64; N]; N], UncertainError> {
    let mut lower = [[0.0; N]; N];
    let Some(matrix) = correlation else {
        for (i, row) in lower.iter_mut().enumerate() {
            if let Some(diag) = row.get_mut(i) { *diag = 1.0; }
        }
        return Ok(lower);
    };
    let bad = || UncertainError::BadCorrelation { reason: "must be finite, symmetric, unit diagonal and positive semidefinite" };
    for (i, row) in matrix.iter().enumerate() {
        for (j, entry) in row.iter().enumerate() {
            let transpose = matrix.get(j).and_then(|r| r.get(i)).copied().ok_or_else(bad)?;
            if !entry.is_finite() || *entry != transpose || (i == j && *entry != T::ONE) { return Err(bad()); }
        }
    }
    for (i, row) in matrix.iter().enumerate() {
        let mut current = [0.0; N];
        for (j, entry) in row.iter().enumerate().take(i + 1) {
            let previous = lower.get(j).ok_or_else(bad)?;
            let sum: f64 = current.iter().zip(previous).take(j).map(|(a,b)| a*b).sum();
            let residual = entry.to_f64() - sum;
            let pivot = previous.get(j).copied().ok_or_else(bad)?;
            let v = if i == j {
                if residual < -64.0 * f64::EPSILON { return Err(bad()); }
                libm::sqrt(residual.max(0.0))
            } else if pivot > 0.0 { residual / pivot } else {
                if residual.abs() > 64.0 * f64::EPSILON { return Err(bad()); }
                0.0
            };
            if let Some(slot) = current.get_mut(j) { *slot = v; }
        }
        if let Some(slot) = lower.get_mut(i) { *slot = current; }
    }
    Ok(lower)
}

pub(crate) fn finish<T: Float, const N: usize>(value: T, sd: [T; N], gradient: [f64; N], lower: [[f64; N]; N], warning: Option<Warning>, names: [&'static str; N]) -> Result<Propagated<T, N>, UncertainError> {
    let mut weights = [0.0; N];
    let mut rounded = [T::ZERO; N];
    for ((((s, g), w), out), name) in sd.iter().zip(gradient).zip(&mut weights).zip(&mut rounded).zip(names) {
        if !s.is_finite() || *s < T::ZERO { return Err(UncertainError::BadStdDev { input: name }); }
        *out = T::from_f64(g);
        if !g.is_finite() || !out.is_finite() { return Err(unavailable(name)); }
        *w = if *s == T::ZERO { 0.0 } else { g * s.to_f64() };
        if !w.is_finite() { return Err(unavailable(name)); }
    }
    let scale = weights.iter().fold(0.0_f64, |a,b| a.max(b.abs()));
    let mut norm = 0.0;
    if scale > 0.0 {
        for j in 0..N {
            let v: f64 = weights.iter().zip(&lower).map(|(w,row)| w / scale * row.get(j).copied().unwrap_or(0.0)).sum();
            norm = libm::hypot(norm, v);
        }
    }
    let std_dev = T::from_f64(scale * norm);
    if !std_dev.is_finite() { return Err(unavailable("propagated std_dev overflows")); }
    Ok(Propagated { output: Uncertain { value, std_dev, warning }, gradient: rounded })
}
