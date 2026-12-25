//! Given the uncertainty guide, when its Rust examples run, then each prints the text block after it.
use ricemath_fluid_particles::drag_basic::stokes_drag_coefficient_u;
use ricemath_fluid_particles::stokes_drag_coefficient;
use ricemath_fluid_particles::uncertain::Measured;

#[test]
fn probe() {
    let plain = stokes_drag_coefficient(0.5_f64).unwrap();
    let r = stokes_drag_coefficient_u(Measured::new(0.5_f64, 0.01).unwrap()).unwrap();
    println!("{plain}\n{r}");
    let r = stokes_drag_coefficient_u(Measured::new(0.99_f64, 0.01).unwrap()).unwrap();
    println!("{r}");
    println!("{}", Measured::new(0.5_f64, f64::NAN).unwrap_err());
    println!("{}", stokes_drag_coefficient_u(Measured::exact(2.0_f64)).unwrap_err());
}
