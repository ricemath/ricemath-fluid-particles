//! The measured-value types are the shared ones of `ricemath-core`.
//!
//! Given a shared `Measured`, when it goes into a `_u` function, then no conversion is needed.
use num_core::measured::Measured;
use ricemath_fluid_particles::drag_basic::stokes_drag_coefficient_u;
use ricemath_fluid_particles::uncertain::{Measured as Reexported, UncertainError};

#[test]
fn shared_measured_goes_into_a_u_function() {
    let shared: Measured<f64> = Measured::new(0.5, 0.001).unwrap();
    let from_shared = stokes_drag_coefficient_u(shared).unwrap();
    let local = Reexported::new(0.5_f64, 0.001).unwrap();
    let from_local = stokes_drag_coefficient_u(local).unwrap();
    assert_eq!(from_shared, from_local);
    assert!(from_shared.std_dev > 0.0);
}

#[test]
fn from_fraction_has_no_uncertainty() {
    let half = num_core::Fraction::new(1, 2).unwrap();
    let m = Reexported::<f64>::from_fraction(half).unwrap();
    assert_eq!(m.value().to_bits(), 0.5_f64.to_bits());
    assert_eq!(m.std_dev(), 0.0);
    let result = stokes_drag_coefficient_u(m).unwrap();
    assert_eq!(result.std_dev, 0.0);
}

#[test]
fn bad_std_dev_error_text_is_unchanged() {
    fn make() -> Result<Measured<f64>, UncertainError> {
        Ok(Measured::new(1.0, -1.0)?)
    }
    let e = make().unwrap_err();
    assert_eq!(e, UncertainError::BadStdDev { input: "" });
    assert_eq!(e.to_string(), "std_dev is negative, infinite or NaN");
}
