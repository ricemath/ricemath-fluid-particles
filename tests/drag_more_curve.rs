//! Independent data replay and properties of the Almedeij and Ceylan sphere fits.
use ricemath_fluid_particles::drag_curve::{
    almedeij_drag_coefficient, ceylan_drag_coefficient,
};

#[test]
fn finite_f32_and_properties() {
    for re in [1.0_f32, 100.0] {
        let a = almedeij_drag_coefficient(re).unwrap();
        let b = almedeij_drag_coefficient(f64::from(re)).unwrap();
        assert!(a.is_finite());
        assert!((f64::from(a) / b - 1.0).abs() < 1e-5);
    }
    assert!((almedeij_drag_coefficient(1e-6_f64).unwrap() * 1e-6 / 24.0 - 1.0).abs() < 1e-3);
    for f in [almedeij_drag_coefficient::<f64>, ceylan_drag_coefficient] {
        let mut last = f64::MAX;
        for re in [0.1, 1.0, 10.0, 100.0, 1000.0] {
            let cd = f(re).unwrap();
            assert!(cd < last);
            last = cd;
        }
    }
}
