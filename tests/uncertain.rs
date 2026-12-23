//! Uncertainty contracts, independent derivative replay and propagation properties.
use ricemath_fluid_particles::{drag_basic::*, uncertain::*};

#[test]
fn measured_contract_and_plain_bits() {
    for bad in [-1.0, f64::INFINITY, f64::NAN] {
        assert!(Measured::new(1.0, bad).is_err());
    }
    let re = Measured::new(0.5_f64, 0.01).unwrap();
    let out = stokes_drag_coefficient_u(re).unwrap();
    assert_eq!(
        out.value.to_bits(),
        stokes_drag_coefficient(0.5_f64).unwrap().to_bits()
    );
    assert!((out.std_dev - 0.96).abs() < 1e-14);
    assert_eq!(
        stokes_drag_coefficient_u(Measured::exact(0.5_f64))
            .unwrap()
            .std_dev
            .to_bits(),
        0
    );
}
