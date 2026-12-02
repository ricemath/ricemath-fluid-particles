#[cfg(test)]
mod tests {
    use super::*;
    use core::ffi::CStr;

    macro_rules! parity {
        ($name:ident, $c64:ident, $c32:ident, $module:ident, ($($arg:expr),+)) => {
            #[test]
            fn $name() {
                macro_rules! check {
                    ($ty:ty, $call:ident, ($($value:expr),+)) => {{
                        let mut out: $ty = -17.0;
                        let expected = ricemath_fluid_particles::$module::$name::<$ty>($($value),+);
                        // SAFETY: out is an aligned, live, exclusively borrowed scalar.
                        let status = unsafe { $call($($value),+, &raw mut out) };
                        match expected {
                            Ok(value) => {
                                assert_eq!(status, 0);
                                assert_eq!(out.to_bits(), value.to_bits());
                            }
                            Err(e) => {
                                assert_eq!(status, error_code(&e, &[]));
                                assert_eq!(out.to_bits(), { let marker: $ty = -17.0; marker.to_bits() });
                            }
                        }
                    }};
                }
                check!(f64, $c64, ($($arg),+));
                check!(f32, $c32, ($($arg),+));
            }
        };
    }
    #[rustfmt::skip]
    parity!(particle_reynolds_number, rm_fluidparticles_particle_reynolds_number, rm_fluidparticles_particle_reynolds_number_f32, numbers, (-0.5, 0.0001, 1000.0, 0.001));
    #[rustfmt::skip]
    parity!(packed_bed_reynolds_number, rm_fluidparticles_packed_bed_reynolds_number, rm_fluidparticles_packed_bed_reynolds_number_f32, numbers, (-0.5, 0.0001, 1000.0, 0.001, 0.4));
    #[rustfmt::skip]
    parity!(archimedes_number, rm_fluidparticles_archimedes_number, rm_fluidparticles_archimedes_number_f32, numbers, (1e-06, 2650.0, 1000.0, 0.001, 9.80665));
    #[rustfmt::skip]
    parity!(stokes_drag_coefficient, rm_fluidparticles_stokes_drag_coefficient, rm_fluidparticles_stokes_drag_coefficient_f32, drag_basic, (1e-38));
    #[rustfmt::skip]
    parity!(oseen_drag_coefficient, rm_fluidparticles_oseen_drag_coefficient, rm_fluidparticles_oseen_drag_coefficient_f32, drag_basic, (1e-38));
    #[rustfmt::skip]
    parity!(schiller_naumann_drag_coefficient, rm_fluidparticles_schiller_naumann_drag_coefficient, rm_fluidparticles_schiller_naumann_drag_coefficient_f32, drag_basic, (1e-38));
    #[rustfmt::skip]
    parity!(clift_gauvin_drag_coefficient, rm_fluidparticles_clift_gauvin_drag_coefficient, rm_fluidparticles_clift_gauvin_drag_coefficient_f32, drag_curve, (1e-38));
    #[rustfmt::skip]
    parity!(haider_levenspiel_drag_coefficient, rm_fluidparticles_haider_levenspiel_drag_coefficient, rm_fluidparticles_haider_levenspiel_drag_coefficient_f32, drag_curve, (1e-38));
    #[rustfmt::skip]
    parity!(morrison_drag_coefficient, rm_fluidparticles_morrison_drag_coefficient, rm_fluidparticles_morrison_drag_coefficient_f32, drag_curve, (1e-38));
    #[rustfmt::skip]
    parity!(cheng_drag_coefficient, rm_fluidparticles_cheng_drag_coefficient, rm_fluidparticles_cheng_drag_coefficient_f32, drag_simple, (1e-38));
    #[rustfmt::skip]
    parity!(khan_richardson_drag_coefficient, rm_fluidparticles_khan_richardson_drag_coefficient, rm_fluidparticles_khan_richardson_drag_coefficient_f32, drag_simple, (1e-38));
    #[rustfmt::skip]
    parity!(swamee_ojha_drag_coefficient, rm_fluidparticles_swamee_ojha_drag_coefficient, rm_fluidparticles_swamee_ojha_drag_coefficient_f32, drag_simple, (1e-38));
    #[rustfmt::skip]
    parity!(rouse_drag_coefficient, rm_fluidparticles_rouse_drag_coefficient, rm_fluidparticles_rouse_drag_coefficient_f32, drag_simple, (1e-38));
    #[rustfmt::skip]
    parity!(haider_levenspiel_shape_drag_coefficient, rm_fluidparticles_haider_levenspiel_shape_drag_coefficient, rm_fluidparticles_haider_levenspiel_shape_drag_coefficient_f32, drag_shape, (1e-06, 1.0));
    #[rustfmt::skip]
    parity!(ganser_drag_coefficient, rm_fluidparticles_ganser_drag_coefficient, rm_fluidparticles_ganser_drag_coefficient_f32, drag_shape, (1e-06, 1.0));
}
