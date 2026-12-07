//! The pyo3 extension module `pyrmfluidparticles._native_pyo3`.
//!
//! The exception classes have the names, bases, fields and status numbers of
//! `python/pyrmfluidparticles/_errors.py`. A Rust [`Error`] becomes the class that the ctypes
//! layer raises for the same C status: the status is the kind plus 256 times one more than the
//! position of the named argument, as in `capi/src/lib.rs`.

use pyo3::prelude::*;
use ricemath_fluid_particles::Error;

/// The full name of the module.
const MODULE: &str = "pyrmfluidparticles._native_pyo3";

/// The exception classes. pyo3 `create_exception!` takes one base only, and these classes have
/// two (for example `FluidParticlesError` and `ValueError`), so Python source defines them.
const CLASSES: &core::ffi::CStr = cr#"
_KIND_NAMES = {
    0: "ok",
    1: "invalid_input",
    2: "out_of_range",
    3: "no_value",
    4: "no_convergence",
    5: "null_pointer",
    6: "panic",
    7: "unknown_error",
}


class FluidParticlesError(Exception):
    """A native error with its kind, argument position, field and reason."""

    __module__ = "pyrmfluidparticles._native_pyo3"

    def __init__(self, status, name, reason):
        """Copy the call's error fields into an independent exception."""
        self.status = status
        self.kind = status & 255
        self.status_name = _KIND_NAMES.get(self.kind, "unknown")
        self.position = (status >> 8) - 1
        self.name = name
        self.reason = reason
        super().__init__(f"{self.status_name}: {self.name}: {self.reason}")


class InvalidInputError(FluidParticlesError, ValueError):
    """An input is outside its domain."""

    __module__ = "pyrmfluidparticles._native_pyo3"


class OutOfRangeError(FluidParticlesError, ValueError):
    """An input exceeds the correlation range."""

    __module__ = "pyrmfluidparticles._native_pyo3"


class NoValueError(FluidParticlesError, ArithmeticError):
    """No finite result exists."""

    __module__ = "pyrmfluidparticles._native_pyo3"


class NoConvergenceError(FluidParticlesError, ArithmeticError):
    """The solver did not converge."""

    __module__ = "pyrmfluidparticles._native_pyo3"


STATUS_CLASSES = {
    1: InvalidInputError,
    2: OutOfRangeError,
    3: NoValueError,
    4: NoConvergenceError,
}
"#;

/// Kind of an unknown error variant (`RM_FLUIDPARTICLES_UNKNOWN_ERROR`).
const UNKNOWN_ERROR: i32 = 7;

/// Length of the C detail `field` array; the text keeps one byte less.
const FIELD_LEN: usize = 32;

/// Length of the C detail `reason` array; the text keeps one byte less.
const REASON_LEN: usize = 128;

/// Argument names of the test helper `_raise_for_status`, by position.
const HELPER_INPUTS: [&str; 8] = [
    "re",
    "diameter",
    "rho_particle",
    "rho_fluid",
    "mu",
    "voidage",
    "sphericity",
    "g",
];

/// The reason that the test helper `_raise_for_status` puts in its error.
const HELPER_REASON: &str = "raised by the test helper";

/// Cuts `text` to at most `size - 1` bytes at a UTF-8 character boundary, as the C detail does.
fn truncated(text: &str, size: usize) -> &str {
    let mut length = text.len().min(size.saturating_sub(1));
    while !text.is_char_boundary(length) {
        length -= 1;
    }
    text.get(..length).unwrap_or("")
}

/// The C status, field and reason of `e`, for the argument names `inputs`.
fn status_of(e: &Error, inputs: &[&str]) -> (i32, &'static str, &'static str) {
    let (kind, name, reason) = match e {
        Error::InvalidInput { name, reason } => (1, Some(*name), *reason),
        Error::OutOfRange { name, reason } => (2, Some(*name), *reason),
        Error::NoValue { reason } => (3, None, *reason),
        Error::NoConvergence { reason } => (4, None, *reason),
        _ => (UNKNOWN_ERROR, None, ""),
    };
    let status = name
        .and_then(|name| inputs.iter().position(|input| *input == name))
        .and_then(|k| i32::try_from(k).ok())
        .and_then(|k| k.checked_add(1))
        .and_then(|k| k.checked_mul(256))
        .and_then(|offset| offset.checked_add(kind))
        .unwrap_or(kind);
    (status, name.unwrap_or(""), reason)
}

/// The exception for a C status, with the class that the ctypes layer raises for it.
fn status_error(py: Python<'_>, status: i32, field: &str, reason: &str) -> PyErr {
    let built = (|| -> PyResult<PyErr> {
        let module = py.import(MODULE)?;
        let classes = module.getattr("STATUS_CLASSES")?;
        let class = match classes.get_item(status & 255) {
            Ok(class) => class,
            Err(_) => module.getattr("FluidParticlesError")?,
        };
        let value = class.call1((
            status,
            truncated(field, FIELD_LEN),
            truncated(reason, REASON_LEN),
        ))?;
        Ok(PyErr::from_value(value))
    })();
    built.unwrap_or_else(|e| e)
}

/// The Python exception for the Rust error `e` of a function with argument names `inputs`.
fn to_py_err(py: Python<'_>, e: &Error, inputs: &[&str]) -> PyErr {
    let (status, field, reason) = status_of(e, inputs);
    status_error(py, status, field, reason)
}

/// Raises the exception for `status`. For kinds 1 to 4 it makes the Rust error of that kind
/// (named by the argument at the position of the status) and maps it; for other kinds it
/// raises the status directly, as the core crate has no error of that kind.
#[pyfunction]
fn _raise_for_status(py: Python<'_>, status: i32) -> PyResult<()> {
    let name = usize::try_from((status >> 8) - 1)
        .ok()
        .and_then(|k| HELPER_INPUTS.get(k).copied())
        .unwrap_or("");
    let error = match status & 255 {
        1 => Error::InvalidInput {
            name,
            reason: HELPER_REASON,
        },
        2 => Error::OutOfRange {
            name,
            reason: HELPER_REASON,
        },
        3 => Error::NoValue {
            reason: HELPER_REASON,
        },
        4 => Error::NoConvergence {
            reason: HELPER_REASON,
        },
        _ => return Err(status_error(py, status, "", "")),
    };
    Err(to_py_err(py, &error, &HELPER_INPUTS))
}

/// The module `pyrmfluidparticles._native_pyo3`.
#[pymodule]
fn _native_pyo3(m: &Bound<'_, PyModule>) -> PyResult<()> {
    let py = m.py();
    py.run(CLASSES, Some(&m.dict()), None)?;
    m.add_function(wrap_pyfunction!(_raise_for_status, m)?)?;
    Ok(())
}
