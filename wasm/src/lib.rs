//! Plain C ABI over the particle functions. One instance is for one thread.
//! A Rust panic is a WebAssembly trap. See docs/wasm.md for memory ownership.
use core::cell::RefCell;
use core::ffi::{CStr, c_char, c_void};
#[cfg(test)]
use ricemath_fluid_particles as core_api;
use ricemath_fluid_particles::Float;
use ricemath_fluid_particles_capi::{self as c, RmFluidparticlesErrorDetail as Detail};
/// A malformed numbered call.
pub const RM_FLUIDPARTICLES_WASM_BAD_CALL: i32 = 100;
/// Failure of argument decoding or of the C function.
#[derive(Debug)]
pub enum Fault {
    /// Unknown function, wrong count, or invalid law code.
    BadCall(&'static str),
    /// The C library's complete error detail.
    C(Box<Detail>),
}
#[rustfmt::skip]
fn detail(code: i32) -> Detail {
    Detail { code, set: 0, expected: 0, found: 0, index: 0, expected_value: 0.0,
        found_value: 0.0, field: [0; 32], reason: [0; 128] }
}
#[derive(Debug)]
#[rustfmt::skip]
enum DispatchFault { BadCall(&'static str), C }
#[rustfmt::skip]
fn law_code(value: f64) -> Result<i32, DispatchFault> {
    (0..=11).find(|code| f64::from(*code).to_bits() == (value + 0.0).to_bits()).ok_or(DispatchFault::BadCall("law must be a whole number from 0 to 11"))
}
macro_rules! trampoline {
    ($name:ident, $ty:ty, $drag:ident) => {
        unsafe extern "C" fn $name(re: $ty, ctx: *mut c_void) -> $ty {
            // SAFETY: dispatch supplies a live, aligned (law, sphericity) until the C call returns.
            let (law, shape) = unsafe { *ctx.cast::<(i32, $ty)>() };
            let mut out = <$ty>::NAN;
            let mut detail = detail(0);
            // SAFETY: output and detail are separate live storage; ctx remains untouched.
            let status = unsafe { c::$drag(law, shape, re, &raw mut out, &raw mut detail) };
            if status == 0 { out } else { <$ty>::NAN }
        }
    };
}
trampoline!(drag64, f64, rm_fluidparticles_drag_coefficient);
trampoline!(drag32, f32, rm_fluidparticles_drag_coefficient_f32);
macro_rules! invoke {
    (scalar, $ty:ty, $c:ident, $callback:ident, $args:ident, $out:ident, $detail:ident, ($($arg:ident),+)) => {{
        let [$($arg),+] = $args else { return Err(DispatchFault::BadCall("wrong argument count")); };
        // SAFETY: output and detail are separate live, aligned, exclusive locals.
        unsafe { c::$c($(<$ty>::from_f64(*$arg),)+ &raw mut $out, &raw mut $detail) }
    }};
    (law, $ty:ty, $c:ident, $callback:ident, $args:ident, $out:ident, $detail:ident, ($($arg:ident),+)) => {{
        let [law, shape, $($arg),+] = $args else { return Err(DispatchFault::BadCall("wrong argument count")); };
        let law = law_code(*law)?;
        // SAFETY: output and detail are separate live, aligned, exclusive locals.
        unsafe { c::$c(law, <$ty>::from_f64(*shape), $(<$ty>::from_f64(*$arg),)+ &raw mut $out, &raw mut $detail) }
    }};
    (callback, $ty:ty, $c:ident, $callback:ident, $args:ident, $out:ident, $detail:ident, ($($arg:ident),+)) => {{
        let [law, shape, $($arg,)+ re_max] = $args else { return Err(DispatchFault::BadCall("wrong argument count")); };
        let mut context = (law_code(*law)?, <$ty>::from_f64(*shape));
        // SAFETY: the callback uses only this live context; output and detail are separate locals.
        unsafe { c::$c(Some($callback), (&raw mut context).cast(), $(<$ty>::from_f64(*$arg),)+ <$ty>::from_f64(*re_max), &raw mut $out, &raw mut $detail) }
    }};
}
#[cfg(test)]
macro_rules! expected {
    (scalar, $core:path, $args:ident, ($($arg:ident),+)) => {{
        let mut it = $args.iter().copied().map(T::from_f64); $(let $arg = it.next().unwrap();)+ $core($($arg),+) }};
    (law, $core:path, $args:ident, ($($arg:ident),+)) => {{
        let mut it = $args.iter().copied(); let code = law_code(it.next().unwrap()).unwrap();
        let law = c::law_of(code, T::from_f64(it.next().unwrap()))?;
        $(let $arg = T::from_f64(it.next().unwrap());)+ $core(law, $($arg),+) }};
    (callback, $core:path, $args:ident, ($($arg:ident),+)) => {{
        let mut it = $args.iter().copied(); let code = law_code(it.next().unwrap()).unwrap();
        let law = c::law_of(code, T::from_f64(it.next().unwrap()))?;
        $(let $arg = T::from_f64(it.next().unwrap());)+
        $core($($arg,)+ T::from_f64(it.next().unwrap()), |re| core_api::law::drag_coefficient(law, re)) }};
}
macro_rules! dispatch {
    ($($mode:ident $name:ident, $core:path, $c64:ident, $c32:ident, ($($arg:ident),+);)+) => {
        /// Function names in numbered call order, as static NUL-terminated strings.
        pub const FUNCTION_NAMES: [&CStr; 78] = [$(match CStr::from_bytes_with_nul(concat!(stringify!($name), "\0").as_bytes()) { Ok(name) => name, Err(_) => c"" }),+];
        /// Argument names of the numbered functions in plain order (after any law and shape), comma separated.
        pub const ARGUMENT_NAMES: [&CStr; 78] = [$(match CStr::from_bytes_with_nul(concat!(stringify!($($arg),+), "\0").as_bytes()) { Ok(name) => name, Err(_) => c"" }),+];
        dispatch!(@one dispatch64, f64, drag64; $($mode $name, $c64, ($($arg),+);)+);
        dispatch!(@one dispatch32, f32, drag32; $($mode $name, $c32, ($($arg),+);)+);
        #[cfg(test)]
        fn reference<T: Float>(function: u32, args: &[f64]) -> Result<T, core_api::Error> {
            match FUNCTION_NAMES.get(usize::try_from(function).unwrap()).unwrap().to_str().unwrap() {
                $(stringify!($name) => expected!($mode, $core, args, ($($arg),+)),)+
                _ => panic!("unknown function"),
            } }
    };
    (@one $dispatch:ident, $ty:ty, $callback:ident; $($mode:ident $name:ident, $c:ident, ($($arg:ident),+);)+) => {
        fn $dispatch(function: u32, args: &[f64], error: &mut Detail) -> Result<f64, DispatchFault> {
            let name = usize::try_from(function).ok().and_then(|i| FUNCTION_NAMES.get(i)).ok_or(DispatchFault::BadCall("unknown function number"))?;
            let mut out = <$ty>::NAN; let mut detail = detail(0);
            let status = match name.to_bytes() {
                $(s if s == stringify!($name).as_bytes() => invoke!($mode, $ty, $c, $callback, args, out, detail, ($($arg),+)),)+
                _ => return Err(DispatchFault::BadCall("unknown function number")),
            };
            if status == 0 { Ok(out.to_f64()) } else { *error = detail; Err(DispatchFault::C) } }
    };
}
#[rustfmt::skip]
dispatch! {
    scalar particle_reynolds_number, core_api::numbers::particle_reynolds_number, rm_fluidparticles_particle_reynolds_number, rm_fluidparticles_particle_reynolds_number_f32, (velocity, diameter, rho_fluid, mu);
    scalar packed_bed_reynolds_number, core_api::numbers::packed_bed_reynolds_number, rm_fluidparticles_packed_bed_reynolds_number, rm_fluidparticles_packed_bed_reynolds_number_f32, (velocity, diameter, rho_fluid, mu, voidage);
    scalar archimedes_number, core_api::numbers::archimedes_number, rm_fluidparticles_archimedes_number, rm_fluidparticles_archimedes_number_f32, (diameter, rho_particle, rho_fluid, mu, g);
    scalar stokes_drag_coefficient, core_api::drag_basic::stokes_drag_coefficient, rm_fluidparticles_stokes_drag_coefficient, rm_fluidparticles_stokes_drag_coefficient_f32, (re);
    scalar oseen_drag_coefficient, core_api::drag_basic::oseen_drag_coefficient, rm_fluidparticles_oseen_drag_coefficient, rm_fluidparticles_oseen_drag_coefficient_f32, (re);
    scalar schiller_naumann_drag_coefficient, core_api::drag_basic::schiller_naumann_drag_coefficient, rm_fluidparticles_schiller_naumann_drag_coefficient, rm_fluidparticles_schiller_naumann_drag_coefficient_f32, (re);
    scalar clift_gauvin_drag_coefficient, core_api::drag_curve::clift_gauvin_drag_coefficient, rm_fluidparticles_clift_gauvin_drag_coefficient, rm_fluidparticles_clift_gauvin_drag_coefficient_f32, (re);
    scalar haider_levenspiel_drag_coefficient, core_api::drag_curve::haider_levenspiel_drag_coefficient, rm_fluidparticles_haider_levenspiel_drag_coefficient, rm_fluidparticles_haider_levenspiel_drag_coefficient_f32, (re);
    scalar morrison_drag_coefficient, core_api::drag_curve::morrison_drag_coefficient, rm_fluidparticles_morrison_drag_coefficient, rm_fluidparticles_morrison_drag_coefficient_f32, (re);
    scalar cheng_drag_coefficient, core_api::drag_simple::cheng_drag_coefficient, rm_fluidparticles_cheng_drag_coefficient, rm_fluidparticles_cheng_drag_coefficient_f32, (re);
    scalar khan_richardson_drag_coefficient, core_api::drag_simple::khan_richardson_drag_coefficient, rm_fluidparticles_khan_richardson_drag_coefficient, rm_fluidparticles_khan_richardson_drag_coefficient_f32, (re);
    scalar swamee_ojha_drag_coefficient, core_api::drag_simple::swamee_ojha_drag_coefficient, rm_fluidparticles_swamee_ojha_drag_coefficient, rm_fluidparticles_swamee_ojha_drag_coefficient_f32, (re);
    scalar rouse_drag_coefficient, core_api::drag_simple::rouse_drag_coefficient, rm_fluidparticles_rouse_drag_coefficient, rm_fluidparticles_rouse_drag_coefficient_f32, (re);
    scalar haider_levenspiel_shape_drag_coefficient, core_api::drag_shape::haider_levenspiel_shape_drag_coefficient, rm_fluidparticles_haider_levenspiel_shape_drag_coefficient, rm_fluidparticles_haider_levenspiel_shape_drag_coefficient_f32, (re, sphericity);
    scalar ganser_drag_coefficient, core_api::drag_shape::ganser_drag_coefficient, rm_fluidparticles_ganser_drag_coefficient, rm_fluidparticles_ganser_drag_coefficient_f32, (re, sphericity);
    scalar ergun_minimum_fluidization_reynolds, core_api::fluidization::ergun_minimum_fluidization_reynolds, rm_fluidparticles_ergun_minimum_fluidization_reynolds, rm_fluidparticles_ergun_minimum_fluidization_reynolds_f32, (ar, voidage, sphericity);
    scalar wen_yu_minimum_fluidization_reynolds, core_api::fluidization::wen_yu_minimum_fluidization_reynolds, rm_fluidparticles_wen_yu_minimum_fluidization_reynolds, rm_fluidparticles_wen_yu_minimum_fluidization_reynolds_f32, (ar);
    scalar chitester_minimum_fluidization_reynolds, core_api::fluidization::chitester_minimum_fluidization_reynolds, rm_fluidparticles_chitester_minimum_fluidization_reynolds, rm_fluidparticles_chitester_minimum_fluidization_reynolds_f32, (ar);
    scalar grace_minimum_fluidization_reynolds, core_api::fluidization::grace_minimum_fluidization_reynolds, rm_fluidparticles_grace_minimum_fluidization_reynolds, rm_fluidparticles_grace_minimum_fluidization_reynolds_f32, (ar);
    scalar richardson_zaki_exponent, core_api::hindered::richardson_zaki_exponent, rm_fluidparticles_richardson_zaki_exponent, rm_fluidparticles_richardson_zaki_exponent_f32, (re, wall_ratio);
    scalar garside_al_dibouni_exponent, core_api::hindered::garside_al_dibouni_exponent, rm_fluidparticles_garside_al_dibouni_exponent, rm_fluidparticles_garside_al_dibouni_exponent_f32, (re);
    scalar rowe_exponent, core_api::hindered::rowe_exponent, rm_fluidparticles_rowe_exponent, rm_fluidparticles_rowe_exponent_f32, (re);
    scalar hindered_settling_velocity, core_api::hindered::hindered_settling_velocity, rm_fluidparticles_hindered_settling_velocity, rm_fluidparticles_hindered_settling_velocity_f32, (v_terminal, voidage, n);
    scalar expanded_bed_voidage, core_api::hindered::expanded_bed_voidage, rm_fluidparticles_expanded_bed_voidage, rm_fluidparticles_expanded_bed_voidage_f32, (velocity, v_terminal, n);
    scalar ergun_pressure_gradient, core_api::packed_bed::ergun_pressure_gradient, rm_fluidparticles_ergun_pressure_gradient, rm_fluidparticles_ergun_pressure_gradient_f32, (diameter, voidage, velocity, rho_fluid, mu);
    scalar kta_pressure_gradient, core_api::packed_bed::kta_pressure_gradient, rm_fluidparticles_kta_pressure_gradient, rm_fluidparticles_kta_pressure_gradient_f32, (diameter, voidage, velocity, rho_fluid, mu);
    scalar kozeny_carman_pressure_gradient, core_api::packed_bed::kozeny_carman_pressure_gradient, rm_fluidparticles_kozeny_carman_pressure_gradient, rm_fluidparticles_kozeny_carman_pressure_gradient_f32, (diameter, voidage, velocity, rho_fluid, mu);
    scalar ergun_superficial_velocity, core_api::packed_bed::ergun_superficial_velocity, rm_fluidparticles_ergun_superficial_velocity, rm_fluidparticles_ergun_superficial_velocity_f32, (diameter, voidage, gradient, rho_fluid, mu);
    scalar stokes_relaxation_time, core_api::transient::stokes_relaxation_time, rm_fluidparticles_stokes_relaxation_time, rm_fluidparticles_stokes_relaxation_time_f32, (diameter, rho_particle, mu);
    scalar stokes_transient_velocity, core_api::transient::stokes_transient_velocity, rm_fluidparticles_stokes_transient_velocity, rm_fluidparticles_stokes_transient_velocity_f32, (time, tau, v0, v_terminal);
    scalar stokes_transient_distance, core_api::transient::stokes_transient_distance, rm_fluidparticles_stokes_transient_distance, rm_fluidparticles_stokes_transient_distance_f32, (time, tau, v0, v_terminal);
    scalar stokes_terminal_velocity, core_api::terminal::stokes_terminal_velocity, rm_fluidparticles_stokes_terminal_velocity, rm_fluidparticles_stokes_terminal_velocity_f32, (diameter, rho_particle, rho_fluid, mu, g);
    law drag_coefficient, core_api::law::drag_coefficient, rm_fluidparticles_drag_coefficient, rm_fluidparticles_drag_coefficient_f32, (re);
    law settling_velocity, core_api::law::settling_velocity, rm_fluidparticles_settling_velocity, rm_fluidparticles_settling_velocity_f32, (diameter, rho_particle, rho_fluid, mu, g);
    callback terminal_reynolds_number, core_api::terminal::terminal_reynolds_number, rm_fluidparticles_terminal_reynolds_number, rm_fluidparticles_terminal_reynolds_number_f32, (ar);
    callback terminal_velocity, core_api::terminal::terminal_velocity, rm_fluidparticles_terminal_velocity, rm_fluidparticles_terminal_velocity_f32, (diameter, rho_particle, rho_fluid, mu, g);
    scalar almedeij_drag_coefficient, core_api::drag_curve::almedeij_drag_coefficient, rm_fluidparticles_almedeij_drag_coefficient, rm_fluidparticles_almedeij_drag_coefficient_f32, (re);
    scalar ceylan_drag_coefficient, core_api::drag_curve::ceylan_drag_coefficient, rm_fluidparticles_ceylan_drag_coefficient, rm_fluidparticles_ceylan_drag_coefficient_f32, (re);
    scalar engelund_hansen_drag_coefficient, core_api::drag_simple::engelund_hansen_drag_coefficient, rm_fluidparticles_engelund_hansen_drag_coefficient, rm_fluidparticles_engelund_hansen_drag_coefficient_f32, (re);
    scalar graf_drag_coefficient, core_api::drag_simple::graf_drag_coefficient, rm_fluidparticles_graf_drag_coefficient, rm_fluidparticles_graf_drag_coefficient_f32, (re);
    scalar mikhailov_freire_drag_coefficient, core_api::drag_simple::mikhailov_freire_drag_coefficient, rm_fluidparticles_mikhailov_freire_drag_coefficient, rm_fluidparticles_mikhailov_freire_drag_coefficient_f32, (re);
    scalar wen_yu_voidage_inertial, core_api::fluidization::wen_yu_voidage_inertial, rm_fluidparticles_wen_yu_voidage_inertial, rm_fluidparticles_wen_yu_voidage_inertial_f32, (sphericity);
    scalar wen_yu_voidage_viscous, core_api::fluidization::wen_yu_voidage_viscous, rm_fluidparticles_wen_yu_voidage_viscous, rm_fluidparticles_wen_yu_voidage_viscous_f32, (sphericity);
    scalar fluidized_bed_pressure_drop, core_api::fluidization::fluidized_bed_pressure_drop, rm_fluidparticles_fluidized_bed_pressure_drop, rm_fluidparticles_fluidized_bed_pressure_drop_f32, (height, voidage, rho_particle, rho_fluid, g);
    scalar bed_height_at_voidage, core_api::fluidization::bed_height_at_voidage, rm_fluidparticles_bed_height_at_voidage, rm_fluidparticles_bed_height_at_voidage_f32, (height0, voidage0, voidage);
    scalar richardson_minimum_fluidization_reynolds, core_api::fluidization::richardson_minimum_fluidization_reynolds, rm_fluidparticles_richardson_minimum_fluidization_reynolds, rm_fluidparticles_richardson_minimum_fluidization_reynolds_f32, (ar);
    scalar saxena_vogel_minimum_fluidization_reynolds, core_api::fluidization::saxena_vogel_minimum_fluidization_reynolds, rm_fluidparticles_saxena_vogel_minimum_fluidization_reynolds, rm_fluidparticles_saxena_vogel_minimum_fluidization_reynolds_f32, (ar);
    scalar babu_minimum_fluidization_reynolds, core_api::fluidization::babu_minimum_fluidization_reynolds, rm_fluidparticles_babu_minimum_fluidization_reynolds, rm_fluidparticles_babu_minimum_fluidization_reynolds_f32, (ar);
    scalar thonglimp_minimum_fluidization_reynolds, core_api::fluidization::thonglimp_minimum_fluidization_reynolds, rm_fluidparticles_thonglimp_minimum_fluidization_reynolds, rm_fluidparticles_thonglimp_minimum_fluidization_reynolds_f32, (ar);
    scalar power_law_particle_reynolds_number, core_api::non_newtonian::power_law_particle_reynolds_number, rm_fluidparticles_power_law_particle_reynolds_number, rm_fluidparticles_power_law_particle_reynolds_number_f32, (velocity, diameter, rho_fluid, consistency, flow_index);
    scalar power_law_drag_coefficient_amu, core_api::non_newtonian::power_law_drag_coefficient_amu, rm_fluidparticles_power_law_drag_coefficient_amu, rm_fluidparticles_power_law_drag_coefficient_amu_f32, (re, flow_index);
    scalar power_law_drag_coefficient_kmy, core_api::non_newtonian::power_law_drag_coefficient_kmy, rm_fluidparticles_power_law_drag_coefficient_kmy, rm_fluidparticles_power_law_drag_coefficient_kmy_f32, (re, flow_index);
    scalar power_law_terminal_velocity_amu, core_api::non_newtonian::power_law_terminal_velocity_amu, rm_fluidparticles_power_law_terminal_velocity_amu, rm_fluidparticles_power_law_terminal_velocity_amu_f32, (diameter, rho_particle, rho_fluid, consistency, flow_index, g);
    scalar power_law_terminal_velocity_kmy, core_api::non_newtonian::power_law_terminal_velocity_kmy, rm_fluidparticles_power_law_terminal_velocity_kmy, rm_fluidparticles_power_law_terminal_velocity_kmy_f32, (diameter, rho_particle, rho_fluid, consistency, flow_index, g);
    scalar gravity_yield_number, core_api::non_newtonian::gravity_yield_number, rm_fluidparticles_gravity_yield_number, rm_fluidparticles_gravity_yield_number_f32, (yield_stress, diameter, rho_particle, rho_fluid, g);
    scalar eotvos_number, core_api::fluid_particle::eotvos_number, rm_fluidparticles_eotvos_number, rm_fluidparticles_eotvos_number_f32, (diameter, rho_particle, rho_fluid, surface_tension, g);
    scalar morton_number, core_api::fluid_particle::morton_number, rm_fluidparticles_morton_number, rm_fluidparticles_morton_number_f32, (rho_particle, rho_fluid, mu, surface_tension, g);
    scalar mendelson_bubble_velocity, core_api::fluid_particle::mendelson_bubble_velocity, rm_fluidparticles_mendelson_bubble_velocity, rm_fluidparticles_mendelson_bubble_velocity_f32, (diameter, rho_fluid, surface_tension, g);
    scalar davies_taylor_bubble_velocity, core_api::fluid_particle::davies_taylor_bubble_velocity, rm_fluidparticles_davies_taylor_bubble_velocity, rm_fluidparticles_davies_taylor_bubble_velocity_f32, (curvature_radius, g);
    scalar bubble_drag_coefficient_tomiyama_clean, core_api::fluid_particle::bubble_drag_coefficient_tomiyama_clean, rm_fluidparticles_bubble_drag_coefficient_tomiyama_clean, rm_fluidparticles_bubble_drag_coefficient_tomiyama_clean_f32, (re, eotvos);
    scalar bubble_drag_coefficient_tomiyama_contaminated, core_api::fluid_particle::bubble_drag_coefficient_tomiyama_contaminated, rm_fluidparticles_bubble_drag_coefficient_tomiyama_contaminated, rm_fluidparticles_bubble_drag_coefficient_tomiyama_contaminated_f32, (re, eotvos);
    scalar distorted_drag_coefficient_ishii_zuber, core_api::fluid_particle::distorted_drag_coefficient_ishii_zuber, rm_fluidparticles_distorted_drag_coefficient_ishii_zuber, rm_fluidparticles_distorted_drag_coefficient_ishii_zuber_f32, (eotvos);
    scalar grace_terminal_velocity, core_api::fluid_particle::grace_terminal_velocity, rm_fluidparticles_grace_terminal_velocity, rm_fluidparticles_grace_terminal_velocity_f32, (diameter, rho_particle, rho_fluid, mu, surface_tension, g);
    scalar random_bed_voidage_jeschar, core_api::random_bed::random_bed_voidage_jeschar, rm_fluidparticles_random_bed_voidage_jeschar, rm_fluidparticles_random_bed_voidage_jeschar_f32, (diameter_ratio);
    scalar random_bed_voidage_dixon, core_api::random_bed::random_bed_voidage_dixon, rm_fluidparticles_random_bed_voidage_dixon, rm_fluidparticles_random_bed_voidage_dixon_f32, (diameter_ratio);
    scalar di_felice_wall_factor, core_api::hindered::di_felice_wall_factor, rm_fluidparticles_di_felice_wall_factor, rm_fluidparticles_di_felice_wall_factor_f32, (re, wall_ratio);
    scalar dimensionless_diameter, core_api::numbers::dimensionless_diameter, rm_fluidparticles_dimensionless_diameter, rm_fluidparticles_dimensionless_diameter_f32, (diameter, rho_particle, rho_fluid, mu, g);
    scalar dimensionless_velocity, core_api::numbers::dimensionless_velocity, rm_fluidparticles_dimensionless_velocity, rm_fluidparticles_dimensionless_velocity_f32, (velocity, rho_particle, rho_fluid, mu, g);
    scalar ferguson_church_dimensionless_velocity, core_api::numbers::ferguson_church_dimensionless_velocity, rm_fluidparticles_ferguson_church_dimensionless_velocity, rm_fluidparticles_ferguson_church_dimensionless_velocity_f32, (d_star, c1, c2);
    scalar francis_wall_factor, core_api::hindered::francis_wall_factor, rm_fluidparticles_francis_wall_factor, rm_fluidparticles_francis_wall_factor_f32, (wall_ratio);
    scalar haberman_sayre_wall_factor, core_api::hindered::haberman_sayre_wall_factor, rm_fluidparticles_haberman_sayre_wall_factor, rm_fluidparticles_haberman_sayre_wall_factor_f32, (wall_ratio);
    scalar hadamard_rybczynski_drag_coefficient, core_api::drag_shape::hadamard_rybczynski_drag_coefficient, rm_fluidparticles_hadamard_rybczynski_drag_coefficient, rm_fluidparticles_hadamard_rybczynski_drag_coefficient_f32, (re, viscosity_ratio);
    scalar hadamard_rybczynski_factor, core_api::drag_shape::hadamard_rybczynski_factor, rm_fluidparticles_hadamard_rybczynski_factor, rm_fluidparticles_hadamard_rybczynski_factor_f32, (viscosity_ratio);
    scalar hadamard_rybczynski_terminal_velocity, core_api::drag_shape::hadamard_rybczynski_terminal_velocity, rm_fluidparticles_hadamard_rybczynski_terminal_velocity, rm_fluidparticles_hadamard_rybczynski_terminal_velocity_f32, (diameter, rho_particle, rho_fluid, mu, mu_particle, g);
    scalar holzer_sommerfeld_drag_coefficient, core_api::drag_shape::holzer_sommerfeld_drag_coefficient, rm_fluidparticles_holzer_sommerfeld_drag_coefficient, rm_fluidparticles_holzer_sommerfeld_drag_coefficient_f32, (re, sphericity, crosswise_sphericity);
    scalar munroe_wall_factor, core_api::hindered::munroe_wall_factor, rm_fluidparticles_munroe_wall_factor, rm_fluidparticles_munroe_wall_factor_f32, (wall_ratio);
    scalar stokes_number, core_api::numbers::stokes_number, rm_fluidparticles_stokes_number, rm_fluidparticles_stokes_number_f32, (velocity, diameter, rho_particle, mu, length);
    scalar tran_cong_drag_coefficient, core_api::drag_shape::tran_cong_drag_coefficient, rm_fluidparticles_tran_cong_drag_coefficient, rm_fluidparticles_tran_cong_drag_coefficient_f32, (re, diameter_ratio, circularity);
}
/// One propagation function for each precision: inputs are `values`, `std_devs`, then an optional
/// row-major correlation matrix; the result is `value`, `std_dev`, `note`, then the gradient.
macro_rules! propagate_rows {
    ($($name:ident, $c64:ident, $c32:ident, $n:literal;)+) => {
        propagate_rows!(@one propagate64, f64, $($name, $c64, $n;)+);
        propagate_rows!(@one propagate32, f32, $($name, $c32, $n;)+);
    };
    (@one $dispatch:ident, $ty:ty, $($name:ident, $c:ident, $n:literal;)+) => {
        fn $dispatch(function: u32, args: &[f64], out: &mut Vec<f64>, error: &mut Detail) -> Result<(), DispatchFault> {
            let name = usize::try_from(function).ok().and_then(|i| FUNCTION_NAMES.get(i)).ok_or(DispatchFault::BadCall("unknown function number"))?;
            let n: usize = match name.to_bytes() {
                $(s if s == stringify!($name).as_bytes() => $n,)+
                _ => return Err(DispatchFault::BadCall("function has no uncertainty form")),
            };
            let bad_count = DispatchFault::BadCall("wrong argument count");
            let (values, rest) = args.split_at_checked(n).ok_or(DispatchFault::BadCall("wrong argument count"))?;
            let (std_devs, matrix) = rest.split_at_checked(n).ok_or(DispatchFault::BadCall("wrong argument count"))?;
            if !matrix.is_empty() && matrix.len() != n * n { return Err(bad_count); }
            let values: Vec<$ty> = values.iter().map(|x| <$ty>::from_f64(*x)).collect();
            let std_devs: Vec<$ty> = std_devs.iter().map(|x| <$ty>::from_f64(*x)).collect();
            let matrix: Vec<$ty> = matrix.iter().map(|x| <$ty>::from_f64(*x)).collect();
            let correlation = if matrix.is_empty() { core::ptr::null() } else { matrix.as_ptr() };
            let mut output = c::uncertain::RmMeasuredOut { value: <$ty>::NAN, std_dev: <$ty>::NAN, note: 0 };
            let mut gradient = vec![<$ty>::NAN; n];
            let mut d = detail(0);
            let status = match name.to_bytes() {
                // SAFETY: inputs have n values (n * n for the matrix); output, gradient and detail are separate live locals.
                $(s if s == stringify!($name).as_bytes() => unsafe { c::uncertain::$c(values.as_ptr(), std_devs.as_ptr(), correlation, &raw mut output, gradient.as_mut_ptr(), &raw mut d) },)+
                _ => return Err(DispatchFault::BadCall("function has no uncertainty form")),
            };
            if status != 0 { *error = d; return Err(DispatchFault::C); }
            out.extend([output.value.to_f64(), output.std_dev.to_f64(), f64::from(output.note)]);
            out.extend(gradient.iter().map(|g| g.to_f64()));
            Ok(())
        }
    };
}
include!("propagate_table.rs");
include!("number_forms.rs");
/// Propagates uncertainty through one numbered function; replaces results on success and clears them on failure.
/// # Errors
/// Returns `BadCall` for invalid call structure, or the unchanged C error detail.
#[rustfmt::skip]
pub fn call_propagate<T: Float>(function: u32, args: &[f64], out: &mut Vec<f64>) -> Result<(), Fault> {
    out.clear();
    let mut detail = detail(0);
    let result = if T::MANTISSA_DIGITS == 24 { propagate32(function, args, out, &mut detail) }
        else { propagate64(function, args, out, &mut detail) };
    result.map_err(|e| { out.clear(); match e {
        DispatchFault::BadCall(reason) => Fault::BadCall(reason), DispatchFault::C => Fault::C(Box::new(detail)),
    } })
}
/// Calls one numbered C function, replacing results on success and clearing them on failure.
/// # Errors
/// Returns `BadCall` for invalid call structure, or the unchanged C error detail.
#[rustfmt::skip]
pub fn call<T: Float>(function: u32, args: &[f64], out: &mut Vec<f64>) -> Result<(), Fault> {
    out.clear();
    let mut detail = detail(0);
    let result = if T::MANTISSA_DIGITS == 24 { dispatch32(function, args, &mut detail) }
        else { dispatch64(function, args, &mut detail) };
    out.push(result.map_err(|e| match e {
        DispatchFault::BadCall(reason) => Fault::BadCall(reason), DispatchFault::C => Fault::C(Box::new(detail)),
    })?);
    Ok(())
}
/// A numbered call: function, arguments, results.
type Caller = fn(u32, &[f64], &mut Vec<f64>) -> Result<(), Fault>;
#[rustfmt::skip]
struct State { args: Vec<f64>, out: Vec<f64>, detail: Detail }
std::thread_local! {
    static STATE: RefCell<State> = RefCell::new(State { args: Vec::new(), out: Vec::new(), detail: detail(0) });
}
#[rustfmt::skip]
fn args_ptr(count: u32) -> *mut f64 {
    STATE.with(|state| { let mut s = state.borrow_mut(); s.args.clear();
        s.args.resize(usize::try_from(count).unwrap_or(0), 0.0); s.args.as_mut_ptr() })
}
#[rustfmt::skip]
fn run<T: Float>(function: u32) -> i32 { run_with(function, call::<T>) }
#[rustfmt::skip]
fn run_with(function: u32, call: Caller) -> i32 {
    STATE.with(|state| {
        let mut s = state.borrow_mut(); let State { args, out, detail: d } = &mut *s;
        *d = match call(function, args, out) {
            Ok(()) => detail(0), Err(Fault::C(d)) => *d,
            Err(Fault::BadCall(reason)) => {
                let mut d = detail(RM_FLUIDPARTICLES_WASM_BAD_CALL);
                for (slot, byte) in d.reason.iter_mut().take(127).zip(reason.bytes()) { *slot = c_char::from_ne_bytes([byte]); }
                d
            }
        }; d.code
    })
}
#[rustfmt::skip]
fn address<T>(ptr: *const T) -> u32 { u32::try_from(ptr as usize).unwrap_or(0) }
#[rustfmt::skip]
fn status_name(status: i32) -> *const c_char {
    if status == RM_FLUIDPARTICLES_WASM_BAD_CALL { c"bad_call".as_ptr() } else { c::rm_fluidparticles_error_kind_name(status) }
}
macro_rules! exports {
    ($($doc:literal, $name:ident($($arg:ident: $ty:ty),*) -> $ret:ty, $body:expr;)+) => {$(
        #[doc = $doc] #[unsafe(no_mangle)]
        pub extern "C" fn $name($($arg: $ty),*) -> $ret { $body } )+};
}
#[rustfmt::skip]
exports! {
    "Resets arguments to count zeros and returns their address.", rm_fluidparticles_wasm_args(count: u32) -> u32, address(args_ptr(count));
    "Runs a ratio form: arguments are pairs of signed i64 bit patterns; exact results use the same format.", rm_fluidparticles_wasm_call_ratio(function: u32) -> i32, run_with(function, call_ratio);
    "Runs the numbered function in f64 precision.", rm_fluidparticles_wasm_call(function: u32) -> i32, run::<f64>(function);
    "Runs the numbered function in f32 precision with f64 input and result storage.", rm_fluidparticles_wasm_call_f32(function: u32) -> i32, run::<f32>(function);
    "Propagates uncertainty in f64 precision: args are values, standard deviations, then an optional correlation matrix; the result is value, deviation, note and the gradient.", rm_fluidparticles_wasm_propagate(function: u32) -> i32, run_with(function, call_propagate::<f64>);
    "Propagates uncertainty in f32 precision with f64 input and result storage.", rm_fluidparticles_wasm_propagate_f32(function: u32) -> i32, run_with(function, call_propagate::<f32>);
    "Returns the static comma separated argument names of a numbered function, or zero.", rm_fluidparticles_wasm_argument_names(function: u32) -> u32, usize::try_from(function) .ok() .and_then(|i| ARGUMENT_NAMES.get(i)) .map_or(0, |n| address(n.as_ptr()));
    "Returns the result address, valid until the next call.", rm_fluidparticles_wasm_result_ptr() -> u32, STATE.with(|s| address(s.borrow().out.as_ptr()));
    "Returns the result count (zero or one).", rm_fluidparticles_wasm_result_len() -> u32, STATE.with(|s| u32::try_from(s.borrow().out.len()).unwrap_or(0));
    "Returns the address of the last call detail (208 bytes).", rm_fluidparticles_wasm_detail_ptr() -> u32, STATE.with(|s| address(&raw const s.borrow().detail));
    "Returns the number of numbered functions.", rm_fluidparticles_wasm_function_count() -> u32, 78;
    "Returns a static function name, or zero for an unknown number.", rm_fluidparticles_wasm_function_name(function: u32) -> u32, usize::try_from(function) .ok() .and_then(|i| FUNCTION_NAMES.get(i)) .map_or(0, |n| address(n.as_ptr()));
    "Returns a static NUL-terminated status name.", rm_fluidparticles_wasm_status_name(status: i32) -> u32, address(status_name(status));
    "Returns the static NUL-terminated core version.", rm_fluidparticles_wasm_version() -> u32, address(c::rm_fluidparticles_version());
}
#[cfg(test)]
#[rustfmt::skip]
mod tests {
    use super::*;
    fn text(bytes: &[c_char]) -> String { bytes.iter().take_while(|b| **b != 0).map(|b| char::from(b.to_ne_bytes()[0])).collect() }
    fn parity<T: Float>() {
        for (number, name) in FUNCTION_NAMES.iter().take(36).enumerate() {
            let name = name.to_str().unwrap(); let mut checked = false;
            for line in include_str!("../../tests/fixtures/values.tsv").lines().filter(|l| !l.starts_with('#')) {
                let fields: Vec<_> = line.split('\t').collect();
                if fields.first() != Some(&name) || fields.get(7) != Some(&"-") { continue; }
                let mut args: Vec<f64> = fields.iter().skip(2).take(5).filter(|s| **s != "-").map(|s| s.parse().unwrap()).collect();
                if number >= 32 {
                    let (law, shape) = fields.get(1).unwrap().split_once('/').unwrap_or((fields.get(1).unwrap(), "NaN"));
                    let code = ["stokes", "oseen", "schiller_naumann", "clift_gauvin", "haider_levenspiel", "morrison", "cheng", "khan_richardson", "swamee_ojha", "rouse", "haider_levenspiel_shape", "ganser"].iter().position(|s| *s == law).unwrap();
                    args.splice(0..0, [f64::from(u32::try_from(code).unwrap()), shape.parse().unwrap()]);
                    if number >= 34 { args.push([1.0, 5.0, 1000.0].get(code).copied().unwrap()); }
                }
                let number = u32::try_from(number).unwrap();
                let Ok(expected) = reference::<T>(number, &args) else { continue; };
                let mut out = vec![-17.0]; call::<T>(number, &args, &mut out).unwrap();
                assert_eq!(out.len(), 1); assert_eq!(out.first().unwrap().to_bits(), expected.to_f64().to_bits(), "{name}");
                STATE.with(|state| state.borrow_mut().args = args);
                assert_eq!(run::<T>(number), 0);
                STATE.with(|state| { let s = state.borrow(); assert_eq!(s.detail, detail(0)); assert_eq!(s.out, out); });
                checked = true; break;
            }
            assert!(checked, "no valid input for {name}");
        } }
    // Given fixture inputs, when all numbered calls run in both precisions, then their bits equal the core.
    #[test]
    fn all_functions_both_precisions() { parity::<f64>(); parity::<f32>(); }
    // Given malformed calls or a C error, when run executes, then status, detail and empty results agree.
    #[test]
    fn errors_clear_results_and_success_clears_detail() {
        for (number, args) in [(3, vec![2.0]), (36, vec![]), (3, vec![]), (32, vec![1.5, 1.0, 1.0]), (32, vec![12.0, 1.0, 1.0]), (32, vec![f64::NAN, 1.0, 1.0]), (34, vec![-1.0, 1.0, 1.0, 1.0])] {
            let mut ignored = Vec::new(); let fault = call::<f64>(number, &args, &mut ignored).unwrap_err();
            STATE.with(|state| { let mut s = state.borrow_mut(); s.args = args; s.out = vec![17.0]; });
            assert_eq!(run::<f64>(number), if number == 3 && STATE.with(|s| s.borrow().args.len()) == 1 { 258 } else { 100 });
            STATE.with(|state| {
                let s = state.borrow(); assert_eq!(s.out, Vec::<f64>::new());
                if s.detail.code == 258 {
                    let mut expected = detail(0); let mut out = 0.0;
                    // SAFETY: output and detail are separate, live, aligned storage.
                    assert_eq!(unsafe { c::rm_fluidparticles_stokes_drag_coefficient(2.0, &raw mut out, &raw mut expected) }, 258);
                    assert_eq!(s.detail, expected); assert_eq!(text(&s.detail.field), "re");
                    assert_eq!(text(&s.detail.reason), "above the upper end of the stated range of the correlation");
                } else { let Fault::BadCall(reason) = fault else { panic!("expected bad call"); }; assert_eq!(s.detail.code, 100); assert_eq!(text(&s.detail.field), ""); assert_eq!(text(&s.detail.reason), reason); }
            });
        }
        let ptr = args_ptr(1); STATE.with(|s| { let mut s = s.borrow_mut(); assert_eq!(ptr, s.args.as_mut_ptr()); assert_eq!(s.args, vec![0.0]); s.args = vec![0.5]; });
        assert_eq!(run::<f64>(3), 0); STATE.with(|s| assert_eq!(s.borrow().detail, detail(0)));
    }
    // Given the ABI metadata, when queried, then function order, status names and version match C.
    #[test]
    fn names_status_and_version() {
        let source = include_str!("../../capi/tests/replay.rs"); let table = source.split("dispatch! {").nth(1).unwrap().split('}').next().unwrap();
        let names: Vec<_> = table.lines().filter_map(|line| line.split(',').next()?.split_whitespace().nth(1)).collect();
        assert_eq!(FUNCTION_NAMES.iter().map(|n| n.to_str().unwrap()).take(36).collect::<Vec<_>>(), names);
        assert_eq!(rm_fluidparticles_wasm_function_count(), 78); assert_eq!(rm_fluidparticles_wasm_function_name(78), 0);
        // SAFETY: status_name returns a static NUL-terminated string.
        assert_eq!(unsafe { CStr::from_ptr(status_name(100)) }, c"bad_call");
        // SAFETY: status_name returns a static NUL-terminated string.
        assert_eq!(unsafe { CStr::from_ptr(status_name(258)) }, c"out_of_range");
        // SAFETY: the C version export returns a static NUL-terminated string.
        assert_eq!(unsafe { CStr::from_ptr(c::rm_fluidparticles_version()) }.to_bytes(), core_api::VERSION.as_bytes());
    }
}
