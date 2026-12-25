//! The pyo3 extension module `pyrmathfluidparticles._native_pyo3`.
//!
//! The exception classes have the names, bases, fields and status numbers of
//! `python/pyrmathfluidparticles/_errors.py`. A Rust [`Error`] becomes the class that the ctypes
//! layer raises for the same C status: the status is the kind plus 256 times one more than the
//! position of the named argument, as in `capi/src/lib.rs`.

mod keep;

use core::cell::RefCell;
use core::time::Duration;

use pyo3::prelude::*;
use ricemath_fluid_particles::law::DragLaw;
use ricemath_fluid_particles::{Error, Float};

/// The names of the ctypes package that are Python code there: the drag law codes, the
/// callback factories and the loader error. They run after the native functions are added.
const TABLE: &core::ffi::CStr = cr#"
import enum as _enum
import math as _math


class LibraryNotFoundError(OSError):
    """The configured library or repository release library cannot be loaded."""

    __module__ = "pyrmathfluidparticles._native_pyo3"


class DragLaw(_enum.IntEnum):
    """Stable law codes of the C header."""

    __module__ = "pyrmathfluidparticles._native_pyo3"

    STOKES = 0
    OSEEN = 1
    SCHILLER_NAUMANN = 2
    CLIFT_GAUVIN = 3
    HAIDER_LEVENSPIEL = 4
    MORRISON = 5
    CHENG = 6
    KHAN_RICHARDSON = 7
    SWAMEE_OJHA = 8
    ROUSE = 9
    HAIDER_LEVENSPIEL_SHAPE = 10
    GANSER = 11


def drag_law(law, sphericity=_math.nan):
    """Return a double-precision drag callback for a built-in law."""
    return lambda re: drag_coefficient(law, sphericity, re)


def drag_law_f32(law, sphericity=_math.nan):
    """Return a single-precision drag callback for a built-in law."""
    return lambda re: drag_coefficient_f32(law, sphericity, re)


drag_law.__module__ = drag_law_f32.__module__ = "pyrmathfluidparticles._native_pyo3"
"#;

/// The full name of the module.
const MODULE: &str = "pyrmathfluidparticles._native_pyo3";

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

    __module__ = "pyrmathfluidparticles._native_pyo3"

    def __init__(self, status, name, reason=None):
        """Copy the call's error fields into an independent exception."""
        if reason is None:
            # The ctypes form (status, detail): detail has the bytes fields field and reason.
            name, reason = name.field.decode("utf-8"), name.reason.decode("utf-8")
        self.status = status
        self.kind = status & 255
        self.status_name = _KIND_NAMES.get(self.kind, "unknown")
        self.position = (status >> 8) - 1
        self.name = name
        self.reason = reason
        super().__init__(f"{self.status_name}: {self.name}: {self.reason}")


class InvalidInputError(FluidParticlesError, ValueError):
    """An input is outside its domain."""

    __module__ = "pyrmathfluidparticles._native_pyo3"


class OutOfRangeError(FluidParticlesError, ValueError):
    """An input exceeds the correlation range."""

    __module__ = "pyrmathfluidparticles._native_pyo3"


class NoValueError(FluidParticlesError, ArithmeticError):
    """No finite result exists."""

    __module__ = "pyrmathfluidparticles._native_pyo3"


class NoConvergenceError(FluidParticlesError, ArithmeticError):
    """The solver did not converge."""

    __module__ = "pyrmathfluidparticles._native_pyo3"


class NearLimitWarning(UserWarning):
    """A valid input has a two-standard-deviation interval that reaches a limit or a corner."""

    __module__ = "pyrmathfluidparticles._native_pyo3"


class BadStdDevError(FluidParticlesError, ValueError):
    """A standard deviation is negative, infinite or NaN."""

    __module__ = "pyrmathfluidparticles._native_pyo3"


class BadCorrelationError(FluidParticlesError, ValueError):
    """The correlation matrix is invalid."""

    __module__ = "pyrmathfluidparticles._native_pyo3"


class UnavailableError(FluidParticlesError, ArithmeticError):
    """No finite, single-valued uncertainty exists for the output."""

    __module__ = "pyrmathfluidparticles._native_pyo3"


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
#[pyfunction(name = "_raise_for_status")]
fn raise_for_status(py: Python<'_>, status: i32) -> PyResult<()> {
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

/// Runs the pure-math `call` with the GIL released and maps its error for the names `inputs`.
fn detached<T, F>(inputs: &[&str], call: F) -> PyResult<T>
where
    T: Send,
    F: Send + FnOnce() -> Result<T, Error>,
{
    Python::attach(|py| py.detach(call).map_err(|e| to_py_err(py, &e, inputs)))
}

/// Test helper: sleeps `seconds` on the same GIL-free path as the pure-math functions.
#[pyfunction(name = "_detached_sleep")]
fn detached_sleep(seconds: f64) -> PyResult<()> {
    detached(&["seconds"], move || {
        let time = Duration::try_from_secs_f64(seconds).map_err(|_| Error::InvalidInput {
            name: "seconds",
            reason: "must be a finite number that is not negative",
        })?;
        std::thread::sleep(time);
        Ok(())
    })
}

/// Defines the f64 and f32 forms of a scalar function of the C table.
macro_rules! scalar {
    ($c64:ident, $c32:ident, $core:path, $($arg:ident),+) => {
        scalar!(@one $c64, f64, $core, $($arg),+);
        scalar!(@one $c32, f32, $core, $($arg),+);
    };
    (@one $name:ident, $ty:ty, $core:path, $($arg:ident),+) => {
        #[doc = concat!("Computes `", stringify!($name), "`; the GIL is released.")]
        #[pyfunction]
        fn $name($($arg: $ty),+) -> PyResult<$ty> {
            detached(&[$(stringify!($arg),)+ "out"], move || $core($($arg),+))
        }
    };
}

/// Selects a drag law by its C code, as `law_of` of the C API does.
fn law_of<T: Float>(law: i32, sphericity: T) -> Result<DragLaw<T>, Error> {
    Ok(match law {
        0 => DragLaw::Stokes,
        1 => DragLaw::Oseen,
        2 => DragLaw::SchillerNaumann,
        3 => DragLaw::CliftGauvin,
        4 => DragLaw::HaiderLevenspiel,
        5 => DragLaw::Morrison,
        6 => DragLaw::Cheng,
        7 => DragLaw::KhanRichardson,
        8 => DragLaw::SwameeOjha,
        9 => DragLaw::Rouse,
        10 => DragLaw::HaiderLevenspielShape { sphericity },
        11 => DragLaw::Ganser { sphericity },
        _ => {
            return Err(Error::InvalidInput {
                name: "law",
                reason: "must be a drag law code from 0 to 11",
            });
        }
    })
}

/// Defines the f64 and f32 forms of a function that takes a drag law code.
macro_rules! law {
    ($c64:ident, $c32:ident, $core:path, $($arg:ident),+) => {
        law!(@one $c64, f64, $core, $($arg),+);
        law!(@one $c32, f32, $core, $($arg),+);
    };
    (@one $name:ident, $ty:ty, $core:path, $($arg:ident),+) => {
        #[doc = concat!("Computes `", stringify!($name), "` for a drag law code; the GIL is released.")]
        #[pyfunction]
        fn $name(law: i32, sphericity: $ty, $($arg: $ty),+) -> PyResult<$ty> {
            detached(&["law", "sphericity", $(stringify!($arg),)+ "out"], move || {
                $core(law_of(law, sphericity)?, $($arg),+)
            })
        }
    };
}

/// The reason of the error for a drag callback that fails or gives a value that is not finite.
const NOT_FINITE: &str = "the drag callback gave a value that is not finite";

/// Defines the f64 and f32 forms of a function with a Python drag callback. The GIL is kept,
/// as the callback runs Python code. An exception of the callback is raised again after the
/// call, with the library error as its cause, as the ctypes layer does.
macro_rules! drag_callback {
    ($c64:ident, $c32:ident, $core:path, $($arg:ident),+) => {
        drag_callback!(@one $c64, f64, $core, $($arg),+);
        drag_callback!(@one $c32, f32, $core, $($arg),+);
    };
    (@one $name:ident, $ty:ty, $core:path, $($arg:ident),+) => {
        #[doc = concat!("Computes `", stringify!($name), "` with a Python drag callback.")]
        #[pyfunction]
        fn $name(drag: &Bound<'_, PyAny>, $($arg: $ty),+) -> PyResult<$ty> {
            let py = drag.py();
            let failure: RefCell<Option<PyErr>> = RefCell::new(None);
            let callback = |re: $ty| -> Result<$ty, Error> {
                if failure.borrow().is_some() {
                    return Err(Error::NoValue { reason: NOT_FINITE });
                }
                match drag.call1((re,)).and_then(|cd| cd.extract::<$ty>().map_err(PyErr::from)) {
                    Ok(cd) if cd.is_finite() => Ok(cd),
                    Ok(_) => Err(Error::NoValue { reason: NOT_FINITE }),
                    Err(error) => {
                        failure.replace(Some(error));
                        Err(Error::NoValue { reason: NOT_FINITE })
                    }
                }
            };
            let result = $core($($arg,)+ callback);
            let inputs = ["drag", "ctx", $(stringify!($arg),)+ "out"];
            match (result, failure.into_inner()) {
                (Err(e), Some(raised)) => {
                    raised.set_cause(py, Some(to_py_err(py, &e, &inputs)));
                    Err(raised)
                }
                (Err(e), None) => Err(to_py_err(py, &e, &inputs)),
                (Ok(_), Some(raised)) => Err(raised),
                (Ok(value), None) => Ok(value),
            }
        }
    };
}

// numbers
#[rustfmt::skip]
scalar!(particle_reynolds_number, particle_reynolds_number_f32, ricemath_fluid_particles::numbers::particle_reynolds_number, velocity, diameter, rho_fluid, mu);
#[rustfmt::skip]
scalar!(packed_bed_reynolds_number, packed_bed_reynolds_number_f32, ricemath_fluid_particles::numbers::packed_bed_reynolds_number, velocity, diameter, rho_fluid, mu, voidage);
#[rustfmt::skip]
scalar!(archimedes_number, archimedes_number_f32, ricemath_fluid_particles::numbers::archimedes_number, diameter, rho_particle, rho_fluid, mu, g);
// drag_basic
#[rustfmt::skip]
scalar!(stokes_drag_coefficient, stokes_drag_coefficient_f32, ricemath_fluid_particles::drag_basic::stokes_drag_coefficient, re);
#[rustfmt::skip]
scalar!(oseen_drag_coefficient, oseen_drag_coefficient_f32, ricemath_fluid_particles::drag_basic::oseen_drag_coefficient, re);
#[rustfmt::skip]
scalar!(schiller_naumann_drag_coefficient, schiller_naumann_drag_coefficient_f32, ricemath_fluid_particles::drag_basic::schiller_naumann_drag_coefficient, re);
// drag_curve
#[rustfmt::skip]
scalar!(clift_gauvin_drag_coefficient, clift_gauvin_drag_coefficient_f32, ricemath_fluid_particles::drag_curve::clift_gauvin_drag_coefficient, re);
#[rustfmt::skip]
scalar!(haider_levenspiel_drag_coefficient, haider_levenspiel_drag_coefficient_f32, ricemath_fluid_particles::drag_curve::haider_levenspiel_drag_coefficient, re);
#[rustfmt::skip]
scalar!(morrison_drag_coefficient, morrison_drag_coefficient_f32, ricemath_fluid_particles::drag_curve::morrison_drag_coefficient, re);
// drag_simple
#[rustfmt::skip]
scalar!(cheng_drag_coefficient, cheng_drag_coefficient_f32, ricemath_fluid_particles::drag_simple::cheng_drag_coefficient, re);
#[rustfmt::skip]
scalar!(khan_richardson_drag_coefficient, khan_richardson_drag_coefficient_f32, ricemath_fluid_particles::drag_simple::khan_richardson_drag_coefficient, re);
#[rustfmt::skip]
scalar!(swamee_ojha_drag_coefficient, swamee_ojha_drag_coefficient_f32, ricemath_fluid_particles::drag_simple::swamee_ojha_drag_coefficient, re);
#[rustfmt::skip]
scalar!(rouse_drag_coefficient, rouse_drag_coefficient_f32, ricemath_fluid_particles::drag_simple::rouse_drag_coefficient, re);
// drag_shape
#[rustfmt::skip]
scalar!(haider_levenspiel_shape_drag_coefficient, haider_levenspiel_shape_drag_coefficient_f32, ricemath_fluid_particles::drag_shape::haider_levenspiel_shape_drag_coefficient, re, sphericity);
#[rustfmt::skip]
scalar!(ganser_drag_coefficient, ganser_drag_coefficient_f32, ricemath_fluid_particles::drag_shape::ganser_drag_coefficient, re, sphericity);
// fluidization
#[rustfmt::skip]
scalar!(ergun_minimum_fluidization_reynolds, ergun_minimum_fluidization_reynolds_f32, ricemath_fluid_particles::fluidization::ergun_minimum_fluidization_reynolds, ar, voidage, sphericity);
#[rustfmt::skip]
scalar!(wen_yu_minimum_fluidization_reynolds, wen_yu_minimum_fluidization_reynolds_f32, ricemath_fluid_particles::fluidization::wen_yu_minimum_fluidization_reynolds, ar);
#[rustfmt::skip]
scalar!(chitester_minimum_fluidization_reynolds, chitester_minimum_fluidization_reynolds_f32, ricemath_fluid_particles::fluidization::chitester_minimum_fluidization_reynolds, ar);
#[rustfmt::skip]
scalar!(grace_minimum_fluidization_reynolds, grace_minimum_fluidization_reynolds_f32, ricemath_fluid_particles::fluidization::grace_minimum_fluidization_reynolds, ar);
// hindered
#[rustfmt::skip]
scalar!(richardson_zaki_exponent, richardson_zaki_exponent_f32, ricemath_fluid_particles::hindered::richardson_zaki_exponent, re, wall_ratio);
#[rustfmt::skip]
scalar!(garside_al_dibouni_exponent, garside_al_dibouni_exponent_f32, ricemath_fluid_particles::hindered::garside_al_dibouni_exponent, re);
#[rustfmt::skip]
scalar!(rowe_exponent, rowe_exponent_f32, ricemath_fluid_particles::hindered::rowe_exponent, re);
#[rustfmt::skip]
scalar!(hindered_settling_velocity, hindered_settling_velocity_f32, ricemath_fluid_particles::hindered::hindered_settling_velocity, v_terminal, voidage, n);
#[rustfmt::skip]
scalar!(expanded_bed_voidage, expanded_bed_voidage_f32, ricemath_fluid_particles::hindered::expanded_bed_voidage, velocity, v_terminal, n);
// packed_bed
#[rustfmt::skip]
scalar!(ergun_pressure_gradient, ergun_pressure_gradient_f32, ricemath_fluid_particles::packed_bed::ergun_pressure_gradient, diameter, voidage, velocity, rho_fluid, mu);
#[rustfmt::skip]
scalar!(kta_pressure_gradient, kta_pressure_gradient_f32, ricemath_fluid_particles::packed_bed::kta_pressure_gradient, diameter, voidage, velocity, rho_fluid, mu);
#[rustfmt::skip]
scalar!(kozeny_carman_pressure_gradient, kozeny_carman_pressure_gradient_f32, ricemath_fluid_particles::packed_bed::kozeny_carman_pressure_gradient, diameter, voidage, velocity, rho_fluid, mu);
#[rustfmt::skip]
scalar!(ergun_superficial_velocity, ergun_superficial_velocity_f32, ricemath_fluid_particles::packed_bed::ergun_superficial_velocity, diameter, voidage, gradient, rho_fluid, mu);
// transient
#[rustfmt::skip]
scalar!(stokes_relaxation_time, stokes_relaxation_time_f32, ricemath_fluid_particles::transient::stokes_relaxation_time, diameter, rho_particle, mu);
#[rustfmt::skip]
scalar!(stokes_transient_velocity, stokes_transient_velocity_f32, ricemath_fluid_particles::transient::stokes_transient_velocity, time, tau, v0, v_terminal);
#[rustfmt::skip]
scalar!(stokes_transient_distance, stokes_transient_distance_f32, ricemath_fluid_particles::transient::stokes_transient_distance, time, tau, v0, v_terminal);
// terminal
#[rustfmt::skip]
scalar!(stokes_terminal_velocity, stokes_terminal_velocity_f32, ricemath_fluid_particles::terminal::stokes_terminal_velocity, diameter, rho_particle, rho_fluid, mu, g);
// law
#[rustfmt::skip]
law!(drag_coefficient, drag_coefficient_f32, ricemath_fluid_particles::law::drag_coefficient, re);
#[rustfmt::skip]
law!(settling_velocity, settling_velocity_f32, ricemath_fluid_particles::law::settling_velocity, diameter, rho_particle, rho_fluid, mu, g);
// x34
#[rustfmt::skip]
scalar!(power_law_particle_reynolds_number, power_law_particle_reynolds_number_f32, ricemath_fluid_particles::non_newtonian::power_law_particle_reynolds_number, velocity, diameter, rho_fluid, consistency, flow_index);
#[rustfmt::skip]
scalar!(power_law_drag_coefficient_amu, power_law_drag_coefficient_amu_f32, ricemath_fluid_particles::non_newtonian::power_law_drag_coefficient_amu, re, flow_index);
#[rustfmt::skip]
scalar!(power_law_drag_coefficient_kmy, power_law_drag_coefficient_kmy_f32, ricemath_fluid_particles::non_newtonian::power_law_drag_coefficient_kmy, re, flow_index);
#[rustfmt::skip]
scalar!(power_law_terminal_velocity_amu, power_law_terminal_velocity_amu_f32, ricemath_fluid_particles::non_newtonian::power_law_terminal_velocity_amu, diameter, rho_particle, rho_fluid, consistency, flow_index, g);
#[rustfmt::skip]
scalar!(power_law_terminal_velocity_kmy, power_law_terminal_velocity_kmy_f32, ricemath_fluid_particles::non_newtonian::power_law_terminal_velocity_kmy, diameter, rho_particle, rho_fluid, consistency, flow_index, g);
#[rustfmt::skip]
scalar!(gravity_yield_number, gravity_yield_number_f32, ricemath_fluid_particles::non_newtonian::gravity_yield_number, yield_stress, diameter, rho_particle, rho_fluid, g);
#[rustfmt::skip]
scalar!(eotvos_number, eotvos_number_f32, ricemath_fluid_particles::fluid_particle::eotvos_number, diameter, rho_particle, rho_fluid, surface_tension, g);
#[rustfmt::skip]
scalar!(morton_number, morton_number_f32, ricemath_fluid_particles::fluid_particle::morton_number, rho_particle, rho_fluid, mu, surface_tension, g);
#[rustfmt::skip]
scalar!(mendelson_bubble_velocity, mendelson_bubble_velocity_f32, ricemath_fluid_particles::fluid_particle::mendelson_bubble_velocity, diameter, rho_fluid, surface_tension, g);
#[rustfmt::skip]
scalar!(davies_taylor_bubble_velocity, davies_taylor_bubble_velocity_f32, ricemath_fluid_particles::fluid_particle::davies_taylor_bubble_velocity, curvature_radius, g);
#[rustfmt::skip]
scalar!(bubble_drag_coefficient_tomiyama_clean, bubble_drag_coefficient_tomiyama_clean_f32, ricemath_fluid_particles::fluid_particle::bubble_drag_coefficient_tomiyama_clean, re, eotvos);
#[rustfmt::skip]
scalar!(bubble_drag_coefficient_tomiyama_contaminated, bubble_drag_coefficient_tomiyama_contaminated_f32, ricemath_fluid_particles::fluid_particle::bubble_drag_coefficient_tomiyama_contaminated, re, eotvos);
#[rustfmt::skip]
scalar!(distorted_drag_coefficient_ishii_zuber, distorted_drag_coefficient_ishii_zuber_f32, ricemath_fluid_particles::fluid_particle::distorted_drag_coefficient_ishii_zuber, eotvos);
#[rustfmt::skip]
scalar!(grace_terminal_velocity, grace_terminal_velocity_f32, ricemath_fluid_particles::fluid_particle::grace_terminal_velocity, diameter, rho_particle, rho_fluid, mu, surface_tension, g);
#[rustfmt::skip]
scalar!(random_bed_voidage_jeschar, random_bed_voidage_jeschar_f32, ricemath_fluid_particles::random_bed::random_bed_voidage_jeschar, diameter_ratio);
#[rustfmt::skip]
scalar!(random_bed_voidage_dixon, random_bed_voidage_dixon_f32, ricemath_fluid_particles::random_bed::random_bed_voidage_dixon, diameter_ratio);
// missing13
#[rustfmt::skip]
scalar!(di_felice_wall_factor, di_felice_wall_factor_f32, ricemath_fluid_particles::hindered::di_felice_wall_factor, re, wall_ratio);
#[rustfmt::skip]
scalar!(dimensionless_diameter, dimensionless_diameter_f32, ricemath_fluid_particles::numbers::dimensionless_diameter, diameter, rho_particle, rho_fluid, mu, g);
#[rustfmt::skip]
scalar!(dimensionless_velocity, dimensionless_velocity_f32, ricemath_fluid_particles::numbers::dimensionless_velocity, velocity, rho_particle, rho_fluid, mu, g);
#[rustfmt::skip]
scalar!(ferguson_church_dimensionless_velocity, ferguson_church_dimensionless_velocity_f32, ricemath_fluid_particles::numbers::ferguson_church_dimensionless_velocity, d_star, c1, c2);
#[rustfmt::skip]
scalar!(francis_wall_factor, francis_wall_factor_f32, ricemath_fluid_particles::hindered::francis_wall_factor, wall_ratio);
#[rustfmt::skip]
scalar!(haberman_sayre_wall_factor, haberman_sayre_wall_factor_f32, ricemath_fluid_particles::hindered::haberman_sayre_wall_factor, wall_ratio);
#[rustfmt::skip]
scalar!(hadamard_rybczynski_drag_coefficient, hadamard_rybczynski_drag_coefficient_f32, ricemath_fluid_particles::drag_shape::hadamard_rybczynski_drag_coefficient, re, viscosity_ratio);
#[rustfmt::skip]
scalar!(hadamard_rybczynski_factor, hadamard_rybczynski_factor_f32, ricemath_fluid_particles::drag_shape::hadamard_rybczynski_factor, viscosity_ratio);
#[rustfmt::skip]
scalar!(hadamard_rybczynski_terminal_velocity, hadamard_rybczynski_terminal_velocity_f32, ricemath_fluid_particles::drag_shape::hadamard_rybczynski_terminal_velocity, diameter, rho_particle, rho_fluid, mu, mu_particle, g);
#[rustfmt::skip]
scalar!(holzer_sommerfeld_drag_coefficient, holzer_sommerfeld_drag_coefficient_f32, ricemath_fluid_particles::drag_shape::holzer_sommerfeld_drag_coefficient, re, sphericity, crosswise_sphericity);
#[rustfmt::skip]
scalar!(munroe_wall_factor, munroe_wall_factor_f32, ricemath_fluid_particles::hindered::munroe_wall_factor, wall_ratio);
#[rustfmt::skip]
scalar!(stokes_number, stokes_number_f32, ricemath_fluid_particles::numbers::stokes_number, velocity, diameter, rho_particle, mu, length);
#[rustfmt::skip]
scalar!(tran_cong_drag_coefficient, tran_cong_drag_coefficient_f32, ricemath_fluid_particles::drag_shape::tran_cong_drag_coefficient, re, diameter_ratio, circularity);
// terminal, with a Python callback
#[rustfmt::skip]
drag_callback!(terminal_reynolds_number, terminal_reynolds_number_f32, ricemath_fluid_particles::terminal::terminal_reynolds_number, ar, re_max);
#[rustfmt::skip]
drag_callback!(terminal_velocity, terminal_velocity_f32, ricemath_fluid_particles::terminal::terminal_velocity, diameter, rho_particle, rho_fluid, mu, g, re_max);

/// Adds the table functions to the module `m` and appends their names to the list `names`.
macro_rules! add_functions {
    ($m:ident, $names:ident, $($name:ident),+) => {{
        $($m.add_function(wrap_pyfunction!($name, $m)?)?;)+
        $($names.push(stringify!($name));)+
    }};
}

/// The module `pyrmathfluidparticles._native_pyo3`.
#[cfg_attr(not(feature = "free-threaded"), pymodule(name = "_native_pyo3"))]
#[cfg_attr(feature = "free-threaded", pymodule(name = "_native_pyo3", gil_used = false))]
fn native_pyo3(m: &Bound<'_, PyModule>) -> PyResult<()> {
    let py = m.py();
    py.run(CLASSES, Some(&m.dict()), None)?;
    m.add("__version__", ricemath_fluid_particles::VERSION)?;
    m.add_function(wrap_pyfunction!(raise_for_status, m)?)?;
    m.add_function(wrap_pyfunction!(detached_sleep, m)?)?;
    let mut names: Vec<&str> = Vec::new();
    add_functions!(m, names,particle_reynolds_number, particle_reynolds_number_f32, packed_bed_reynolds_number, packed_bed_reynolds_number_f32, archimedes_number, archimedes_number_f32);
    add_functions!(m, names,stokes_drag_coefficient, stokes_drag_coefficient_f32, oseen_drag_coefficient, oseen_drag_coefficient_f32, schiller_naumann_drag_coefficient, schiller_naumann_drag_coefficient_f32);
    add_functions!(m, names,clift_gauvin_drag_coefficient, clift_gauvin_drag_coefficient_f32, haider_levenspiel_drag_coefficient, haider_levenspiel_drag_coefficient_f32, morrison_drag_coefficient, morrison_drag_coefficient_f32);
    add_functions!(m, names,cheng_drag_coefficient, cheng_drag_coefficient_f32, khan_richardson_drag_coefficient, khan_richardson_drag_coefficient_f32, swamee_ojha_drag_coefficient, swamee_ojha_drag_coefficient_f32, rouse_drag_coefficient, rouse_drag_coefficient_f32);
    add_functions!(m, names,haider_levenspiel_shape_drag_coefficient, haider_levenspiel_shape_drag_coefficient_f32, ganser_drag_coefficient, ganser_drag_coefficient_f32);
    add_functions!(m, names,ergun_minimum_fluidization_reynolds, ergun_minimum_fluidization_reynolds_f32, wen_yu_minimum_fluidization_reynolds, wen_yu_minimum_fluidization_reynolds_f32, chitester_minimum_fluidization_reynolds, chitester_minimum_fluidization_reynolds_f32, grace_minimum_fluidization_reynolds, grace_minimum_fluidization_reynolds_f32);
    add_functions!(m, names,richardson_zaki_exponent, richardson_zaki_exponent_f32, garside_al_dibouni_exponent, garside_al_dibouni_exponent_f32, rowe_exponent, rowe_exponent_f32, hindered_settling_velocity, hindered_settling_velocity_f32, expanded_bed_voidage, expanded_bed_voidage_f32);
    add_functions!(m, names,ergun_pressure_gradient, ergun_pressure_gradient_f32, kta_pressure_gradient, kta_pressure_gradient_f32, kozeny_carman_pressure_gradient, kozeny_carman_pressure_gradient_f32, ergun_superficial_velocity, ergun_superficial_velocity_f32);
    add_functions!(m, names,stokes_relaxation_time, stokes_relaxation_time_f32, stokes_transient_velocity, stokes_transient_velocity_f32, stokes_transient_distance, stokes_transient_distance_f32, stokes_terminal_velocity, stokes_terminal_velocity_f32);
    add_functions!(m, names,drag_coefficient, drag_coefficient_f32, settling_velocity, settling_velocity_f32, terminal_reynolds_number, terminal_reynolds_number_f32, terminal_velocity, terminal_velocity_f32);
    add_functions!(m, names,power_law_particle_reynolds_number, power_law_particle_reynolds_number_f32, power_law_drag_coefficient_amu, power_law_drag_coefficient_amu_f32, power_law_drag_coefficient_kmy, power_law_drag_coefficient_kmy_f32, power_law_terminal_velocity_amu, power_law_terminal_velocity_amu_f32, power_law_terminal_velocity_kmy, power_law_terminal_velocity_kmy_f32, gravity_yield_number, gravity_yield_number_f32, eotvos_number, eotvos_number_f32, morton_number, morton_number_f32, mendelson_bubble_velocity, mendelson_bubble_velocity_f32, davies_taylor_bubble_velocity, davies_taylor_bubble_velocity_f32, bubble_drag_coefficient_tomiyama_clean, bubble_drag_coefficient_tomiyama_clean_f32, bubble_drag_coefficient_tomiyama_contaminated, bubble_drag_coefficient_tomiyama_contaminated_f32, distorted_drag_coefficient_ishii_zuber, distorted_drag_coefficient_ishii_zuber_f32, grace_terminal_velocity, grace_terminal_velocity_f32, random_bed_voidage_jeschar, random_bed_voidage_jeschar_f32, random_bed_voidage_dixon, random_bed_voidage_dixon_f32, di_felice_wall_factor, di_felice_wall_factor_f32, dimensionless_diameter, dimensionless_diameter_f32, dimensionless_velocity, dimensionless_velocity_f32, ferguson_church_dimensionless_velocity, ferguson_church_dimensionless_velocity_f32, francis_wall_factor, francis_wall_factor_f32, haberman_sayre_wall_factor, haberman_sayre_wall_factor_f32, hadamard_rybczynski_drag_coefficient, hadamard_rybczynski_drag_coefficient_f32, hadamard_rybczynski_factor, hadamard_rybczynski_factor_f32, hadamard_rybczynski_terminal_velocity, hadamard_rybczynski_terminal_velocity_f32, holzer_sommerfeld_drag_coefficient, holzer_sommerfeld_drag_coefficient_f32, munroe_wall_factor, munroe_wall_factor_f32, stokes_number, stokes_number_f32, tran_cong_drag_coefficient, tran_cong_drag_coefficient_f32);
    m.add("_FUNCTION_NAMES", pyo3::types::PyTuple::new(py, names)?)?;
    py.run(TABLE, Some(&m.dict()), None)?;
    Ok(())
}
