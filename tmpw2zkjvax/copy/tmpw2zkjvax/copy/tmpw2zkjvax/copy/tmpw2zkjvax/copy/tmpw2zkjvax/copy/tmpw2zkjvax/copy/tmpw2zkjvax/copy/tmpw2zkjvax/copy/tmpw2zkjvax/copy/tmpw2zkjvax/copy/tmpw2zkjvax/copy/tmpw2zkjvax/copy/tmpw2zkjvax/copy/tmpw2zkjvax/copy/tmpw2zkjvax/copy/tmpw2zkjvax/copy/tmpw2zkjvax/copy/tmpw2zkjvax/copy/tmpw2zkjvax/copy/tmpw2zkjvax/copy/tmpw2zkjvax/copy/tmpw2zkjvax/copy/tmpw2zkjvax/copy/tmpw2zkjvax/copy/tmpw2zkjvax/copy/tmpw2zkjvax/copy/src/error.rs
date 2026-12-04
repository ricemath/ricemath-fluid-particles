//! The error type of every function, and the shared input and result checks.
//!
//! Design point C3 (`PLAN.md`). The checks are crate-internal. A function checks its inputs
//! first, in the order of its arguments, and computes nothing before they pass. The first
//! input that fails is the name in the error.

use core::fmt;

use crate::float::Float;

/// Why a function gave no value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    /// An input is not valid: NaN, infinite, or outside its physical domain (for example a
    /// negative diameter, a voidage of 1, or a Reynolds number of 0).
    InvalidInput {
        /// The name of the argument, as in the signature (`"re"`, `"diameter"`, ...).
        name: &'static str,
        /// What is wrong.
        reason: &'static str,
    },
    /// The input is valid, but it is outside the stated range of the correlation (design
    /// point C4 of `PLAN.md`): the crate gives no extrapolated value.
    OutOfRange {
        /// The name of the argument that is outside the range.
        name: &'static str,
        /// The range that the correlation states.
        reason: &'static str,
    },
    /// The inputs are valid, but the quantity has no finite value there (for example a
    /// result above the largest value of the type, or a fluid velocity above the terminal
    /// velocity in a bed-expansion relation).
    NoValue {
        /// Why.
        reason: &'static str,
    },
    /// The solver of an inverse function did not meet its stop rule within its step limit.
    NoConvergence {
        /// Which iteration.
        reason: &'static str,
    },
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidInput { name, reason } => write!(f, "invalid input {name}: {reason}"),
            Self::OutOfRange { name, reason } => write!(f, "out of range {name}: {reason}"),
            Self::NoValue { reason } => write!(f, "no value: {reason}"),
            Self::NoConvergence { reason } => write!(f, "no convergence: {reason}"),
        }
    }
}

impl core::error::Error for Error {}

/// Checks that `v` is finite (name `name`, reason "must be finite").
pub(crate) fn check_finite<T: Float>(name: &'static str, v: T) -> Result<(), Error> {
    if v.is_finite() {
        Ok(())
    } else {
        Err(Error::InvalidInput {
            name,
            reason: "must be finite",
        })
    }
}

/// Checks that `v` is finite and at least 0.
pub(crate) fn check_non_negative<T: Float>(name: &'static str, v: T) -> Result<(), Error> {
    check_finite(name, v)?;
    if v >= T::ZERO {
        Ok(())
    } else {
        Err(Error::InvalidInput {
            name,
            reason: "must be at least 0",
        })
    }
}

/// Checks that `v` is finite and greater than 0.
pub(crate) fn check_positive<T: Float>(name: &'static str, v: T) -> Result<(), Error> {
    check_non_negative(name, v)?;
    if v > T::ZERO {
        Ok(())
    } else {
        Err(Error::InvalidInput {
            name,
            reason: "must be greater than 0",
        })
    }
}

/// Checks that `v` is finite, greater than 0 and less than 1 (a voidage).
pub(crate) fn check_open_unit<T: Float>(name: &'static str, v: T) -> Result<(), Error> {
    check_positive(name, v)?;
    if v < T::ONE {
        Ok(())
    } else {
        Err(Error::InvalidInput {
            name,
            reason: "must be less than 1",
        })
    }
}

/// Checks the Reynolds number `re` of a drag correlation: finite and greater than 0
/// ([`Error::InvalidInput`] `"re"`), and at most `re_max`, the upper end of the stated range
/// of the correlation ([`Error::OutOfRange`] `"re"`). `re_max` is a constant of the module
/// of the correlation, converted with `T::from_f64`.
pub(crate) fn check_reynolds<T: Float>(re: T, re_max: f64) -> Result<(), Error> {
    check_positive("re", re)?;
    if re <= T::from_f64(re_max) {
        Ok(())
    } else {
        Err(Error::OutOfRange {
            name: "re",
            reason: "above the upper end of the stated range of the correlation",
        })
    }
}

/// Returns `v` when it is finite, else [`Error::NoValue`] (design point C3: a result above
/// the largest value of the type).
pub(crate) fn value<T: Float>(v: T) -> Result<T, Error> {
    if v.is_finite() {
        Ok(v)
    } else {
        Err(Error::NoValue {
            reason: "the result is not a finite value of the type",
        })
    }
}

#[cfg(test)]
mod tests {
    use super::{
        Error, check_finite, check_non_negative, check_open_unit, check_positive, check_reynolds,
        value,
    };

    #[test]
    fn checks() {
        assert_eq!(check_finite("v0", -1e300_f64), Ok(()));
        assert!(matches!(
            check_finite("v0", f32::NEG_INFINITY),
            Err(Error::InvalidInput { name: "v0", .. })
        ));
        assert_eq!(check_non_negative("time", 0.0_f64), Ok(()));
        assert_eq!(check_non_negative("time", -0.0_f32), Ok(()));
        for bad in [-1e-300, f64::NAN, f64::INFINITY] {
            assert!(matches!(
                check_non_negative("time", bad),
                Err(Error::InvalidInput { name: "time", .. })
            ));
        }
        assert_eq!(check_positive("mu", 1e-30_f32), Ok(()));
        assert!(matches!(
            check_positive("mu", 0.0_f64),
            Err(Error::InvalidInput { name: "mu", .. })
        ));
    }

    #[test]
    fn range_checks() {
        assert_eq!(check_open_unit("voidage", 0.5_f64), Ok(()));
        for bad in [0.0, 1.0, -0.5, 1.5, f64::NAN] {
            assert!(matches!(
                check_open_unit("voidage", bad),
                Err(Error::InvalidInput {
                    name: "voidage",
                    ..
                })
            ));
        }
        assert_eq!(check_reynolds(1000.0_f32, 1000.0), Ok(()));
        assert!(matches!(
            check_reynolds(1000.0_f64 * (1.0 + f64::EPSILON), 1000.0),
            Err(Error::OutOfRange { name: "re", .. })
        ));
        assert!(matches!(
            check_reynolds(0.0_f64, 1000.0),
            Err(Error::InvalidInput { name: "re", .. })
        ));
        assert_eq!(value(0.5_f64), Ok(0.5));
        assert!(matches!(value(f64::INFINITY), Err(Error::NoValue { .. })));
        assert!(value(f32::NAN).is_err());
    }

    #[cfg(feature = "std")]
    #[test]
    fn errors_display() {
        let e = Error::InvalidInput {
            name: "re",
            reason: "x",
        };
        assert_eq!(e.to_string(), "invalid input re: x");
        assert_eq!(
            Error::OutOfRange {
                name: "re",
                reason: "r"
            }
            .to_string(),
            "out of range re: r"
        );
        assert_eq!(Error::NoValue { reason: "r" }.to_string(), "no value: r");
        assert_eq!(
            Error::NoConvergence { reason: "r" }.to_string(),
            "no convergence: r"
        );
        let e: &dyn core::error::Error = &e;
        assert!(e.source().is_none());
    }
}
