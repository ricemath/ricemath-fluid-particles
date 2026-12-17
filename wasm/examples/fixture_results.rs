//! Emit native dispatcher results after checking every fixture against the core.
use ricemath_fluid_particles::{self as core_api, DragLaw, Error, Float};
use ricemath_fluid_particles_wasm::{FUNCTION_NAMES, Fault, call};
use std::io::{self, Write};

type Failure = Box<dyn core::error::Error>;

#[rustfmt::skip]
fn selected<T: Float>(variant: &str) -> Result<(u32, f64, DragLaw<T>), Failure> {
    let (name, shape) = variant.split_once('/').unwrap_or((variant, "NaN"));
    let shape = shape.parse::<f64>()?;
    let laws = [DragLaw::Stokes, DragLaw::Oseen, DragLaw::SchillerNaumann,
        DragLaw::CliftGauvin, DragLaw::HaiderLevenspiel, DragLaw::Morrison,
        DragLaw::Cheng, DragLaw::KhanRichardson, DragLaw::SwameeOjha, DragLaw::Rouse,
        DragLaw::HaiderLevenspielShape { sphericity: T::from_f64(shape) },
        DragLaw::Ganser { sphericity: T::from_f64(shape) }];
    let names = ["stokes", "oseen", "schiller_naumann", "clift_gauvin", "haider_levenspiel",
        "morrison", "cheng", "khan_richardson", "swamee_ojha", "rouse", "haider_levenspiel_shape", "ganser"];
    let index = names.iter().position(|s| *s == name).ok_or("unknown law")?;
    Ok((u32::try_from(index)?, shape, *laws.get(index).ok_or("missing law")?))
}

macro_rules! scalar {
    ($name:ident, $core:path, $args:ident, ($($arg:ident),+)) => {{
        let [$($arg),+] = $args else { return Err(Error::NoValue { reason: "wrong fixture argument count" }); };
        $core($(T::from_f64(*$arg)),+)
    }};
}

#[rustfmt::skip]
fn reference<T: Float>(name: &str, args: &[f64], law: DragLaw<T>, maximum: f64) -> Result<T, Error> {
    let at = |i| T::from_f64(args.get(i).copied().unwrap_or(f64::NAN));
    match name {
        "particle_reynolds_number" => scalar!(particle_reynolds_number, core_api::numbers::particle_reynolds_number, args, (velocity, diameter, rho_fluid, mu)),
        "packed_bed_reynolds_number" => scalar!(packed_bed_reynolds_number, core_api::numbers::packed_bed_reynolds_number, args, (velocity, diameter, rho_fluid, mu, voidage)),
        "archimedes_number" => scalar!(archimedes_number, core_api::numbers::archimedes_number, args, (diameter, rho_particle, rho_fluid, mu, g)),
        "stokes_drag_coefficient" => scalar!(stokes_drag_coefficient, core_api::drag_basic::stokes_drag_coefficient, args, (re)),
        "oseen_drag_coefficient" => scalar!(oseen_drag_coefficient, core_api::drag_basic::oseen_drag_coefficient, args, (re)),
        "schiller_naumann_drag_coefficient" => scalar!(schiller_naumann_drag_coefficient, core_api::drag_basic::schiller_naumann_drag_coefficient, args, (re)),
        "clift_gauvin_drag_coefficient" => scalar!(clift_gauvin_drag_coefficient, core_api::drag_curve::clift_gauvin_drag_coefficient, args, (re)),
        "haider_levenspiel_drag_coefficient" => scalar!(haider_levenspiel_drag_coefficient, core_api::drag_curve::haider_levenspiel_drag_coefficient, args, (re)),
        "morrison_drag_coefficient" => scalar!(morrison_drag_coefficient, core_api::drag_curve::morrison_drag_coefficient, args, (re)),
        "cheng_drag_coefficient" => scalar!(cheng_drag_coefficient, core_api::drag_simple::cheng_drag_coefficient, args, (re)),
        "khan_richardson_drag_coefficient" => scalar!(khan_richardson_drag_coefficient, core_api::drag_simple::khan_richardson_drag_coefficient, args, (re)),
        "swamee_ojha_drag_coefficient" => scalar!(swamee_ojha_drag_coefficient, core_api::drag_simple::swamee_ojha_drag_coefficient, args, (re)),
        "rouse_drag_coefficient" => scalar!(rouse_drag_coefficient, core_api::drag_simple::rouse_drag_coefficient, args, (re)),
        "haider_levenspiel_shape_drag_coefficient" => scalar!(haider_levenspiel_shape_drag_coefficient, core_api::drag_shape::haider_levenspiel_shape_drag_coefficient, args, (re, sphericity)),
        "ganser_drag_coefficient" => scalar!(ganser_drag_coefficient, core_api::drag_shape::ganser_drag_coefficient, args, (re, sphericity)),
        "ergun_minimum_fluidization_reynolds" => scalar!(ergun_minimum_fluidization_reynolds, core_api::fluidization::ergun_minimum_fluidization_reynolds, args, (ar, voidage, sphericity)),
        "wen_yu_minimum_fluidization_reynolds" => scalar!(wen_yu_minimum_fluidization_reynolds, core_api::fluidization::wen_yu_minimum_fluidization_reynolds, args, (ar)),
        "chitester_minimum_fluidization_reynolds" => scalar!(chitester_minimum_fluidization_reynolds, core_api::fluidization::chitester_minimum_fluidization_reynolds, args, (ar)),
        "grace_minimum_fluidization_reynolds" => scalar!(grace_minimum_fluidization_reynolds, core_api::fluidization::grace_minimum_fluidization_reynolds, args, (ar)),
        "richardson_zaki_exponent" => scalar!(richardson_zaki_exponent, core_api::hindered::richardson_zaki_exponent, args, (re, wall_ratio)),
        "garside_al_dibouni_exponent" => scalar!(garside_al_dibouni_exponent, core_api::hindered::garside_al_dibouni_exponent, args, (re)),
        "rowe_exponent" => scalar!(rowe_exponent, core_api::hindered::rowe_exponent, args, (re)),
        "hindered_settling_velocity" => scalar!(hindered_settling_velocity, core_api::hindered::hindered_settling_velocity, args, (v_terminal, voidage, n)),
        "expanded_bed_voidage" => scalar!(expanded_bed_voidage, core_api::hindered::expanded_bed_voidage, args, (velocity, v_terminal, n)),
        "ergun_pressure_gradient" => scalar!(ergun_pressure_gradient, core_api::packed_bed::ergun_pressure_gradient, args, (diameter, voidage, velocity, rho_fluid, mu)),
        "kta_pressure_gradient" => scalar!(kta_pressure_gradient, core_api::packed_bed::kta_pressure_gradient, args, (diameter, voidage, velocity, rho_fluid, mu)),
        "kozeny_carman_pressure_gradient" => scalar!(kozeny_carman_pressure_gradient, core_api::packed_bed::kozeny_carman_pressure_gradient, args, (diameter, voidage, velocity, rho_fluid, mu)),
        "ergun_superficial_velocity" => scalar!(ergun_superficial_velocity, core_api::packed_bed::ergun_superficial_velocity, args, (diameter, voidage, gradient, rho_fluid, mu)),
        "stokes_relaxation_time" => scalar!(stokes_relaxation_time, core_api::transient::stokes_relaxation_time, args, (diameter, rho_particle, mu)),
        "stokes_transient_velocity" => scalar!(stokes_transient_velocity, core_api::transient::stokes_transient_velocity, args, (time, tau, v0, v_terminal)),
        "stokes_transient_distance" => scalar!(stokes_transient_distance, core_api::transient::stokes_transient_distance, args, (time, tau, v0, v_terminal)),
        "stokes_terminal_velocity" => scalar!(stokes_terminal_velocity, core_api::terminal::stokes_terminal_velocity, args, (diameter, rho_particle, rho_fluid, mu, g)),
        "drag_coefficient" => core_api::law::drag_coefficient(law, at(0)),
        "settling_velocity" => core_api::law::settling_velocity(law, at(0), at(1), at(2), at(3), at(4)),
        "terminal_reynolds_number" => core_api::terminal::terminal_reynolds_number(at(0), T::from_f64(maximum), |re| core_api::law::drag_coefficient(law, re)),
        "terminal_velocity" => core_api::terminal::terminal_velocity(at(0), at(1), at(2), at(3), at(4), T::from_f64(maximum), |re| core_api::law::drag_coefficient(law, re)),
        "almedeij_drag_coefficient" => scalar!(almedeij_drag_coefficient, core_api::drag_curve::almedeij_drag_coefficient, args, (re)),
        "ceylan_drag_coefficient" => scalar!(ceylan_drag_coefficient, core_api::drag_curve::ceylan_drag_coefficient, args, (re)),
        "engelund_hansen_drag_coefficient" => scalar!(engelund_hansen_drag_coefficient, core_api::drag_simple::engelund_hansen_drag_coefficient, args, (re)),
        "graf_drag_coefficient" => scalar!(graf_drag_coefficient, core_api::drag_simple::graf_drag_coefficient, args, (re)),
        "mikhailov_freire_drag_coefficient" => scalar!(mikhailov_freire_drag_coefficient, core_api::drag_simple::mikhailov_freire_drag_coefficient, args, (re)),
        "wen_yu_voidage_inertial" => scalar!(wen_yu_voidage_inertial, core_api::fluidization::wen_yu_voidage_inertial, args, (sphericity)),
        "wen_yu_voidage_viscous" => scalar!(wen_yu_voidage_viscous, core_api::fluidization::wen_yu_voidage_viscous, args, (sphericity)),
        "fluidized_bed_pressure_drop" => scalar!(fluidized_bed_pressure_drop, core_api::fluidization::fluidized_bed_pressure_drop, args, (height, voidage, rho_particle, rho_fluid, g)),
        "bed_height_at_voidage" => scalar!(bed_height_at_voidage, core_api::fluidization::bed_height_at_voidage, args, (height0, voidage0, voidage)),
        "richardson_minimum_fluidization_reynolds" => scalar!(richardson_minimum_fluidization_reynolds, core_api::fluidization::richardson_minimum_fluidization_reynolds, args, (ar)),
        "saxena_vogel_minimum_fluidization_reynolds" => scalar!(saxena_vogel_minimum_fluidization_reynolds, core_api::fluidization::saxena_vogel_minimum_fluidization_reynolds, args, (ar)),
        "babu_minimum_fluidization_reynolds" => scalar!(babu_minimum_fluidization_reynolds, core_api::fluidization::babu_minimum_fluidization_reynolds, args, (ar)),
        "thonglimp_minimum_fluidization_reynolds" => scalar!(thonglimp_minimum_fluidization_reynolds, core_api::fluidization::thonglimp_minimum_fluidization_reynolds, args, (ar)),
        "power_law_particle_reynolds_number" => scalar!(power_law_particle_reynolds_number, core_api::non_newtonian::power_law_particle_reynolds_number, args, (velocity, diameter, rho_fluid, consistency, flow_index)),
        "power_law_drag_coefficient_amu" => scalar!(power_law_drag_coefficient_amu, core_api::non_newtonian::power_law_drag_coefficient_amu, args, (re, flow_index)),
        "power_law_drag_coefficient_kmy" => scalar!(power_law_drag_coefficient_kmy, core_api::non_newtonian::power_law_drag_coefficient_kmy, args, (re, flow_index)),
        "power_law_terminal_velocity_amu" => scalar!(power_law_terminal_velocity_amu, core_api::non_newtonian::power_law_terminal_velocity_amu, args, (diameter, rho_particle, rho_fluid, consistency, flow_index, g)),
        "power_law_terminal_velocity_kmy" => scalar!(power_law_terminal_velocity_kmy, core_api::non_newtonian::power_law_terminal_velocity_kmy, args, (diameter, rho_particle, rho_fluid, consistency, flow_index, g)),
        "gravity_yield_number" => scalar!(gravity_yield_number, core_api::non_newtonian::gravity_yield_number, args, (yield_stress, diameter, rho_particle, rho_fluid, g)),
        "eotvos_number" => scalar!(eotvos_number, core_api::fluid_particle::eotvos_number, args, (diameter, rho_particle, rho_fluid, surface_tension, g)),
        "morton_number" => scalar!(morton_number, core_api::fluid_particle::morton_number, args, (rho_particle, rho_fluid, mu, surface_tension, g)),
        "mendelson_bubble_velocity" => scalar!(mendelson_bubble_velocity, core_api::fluid_particle::mendelson_bubble_velocity, args, (diameter, rho_fluid, surface_tension, g)),
        "davies_taylor_bubble_velocity" => scalar!(davies_taylor_bubble_velocity, core_api::fluid_particle::davies_taylor_bubble_velocity, args, (curvature_radius, g)),
        "bubble_drag_coefficient_tomiyama_clean" => scalar!(bubble_drag_coefficient_tomiyama_clean, core_api::fluid_particle::bubble_drag_coefficient_tomiyama_clean, args, (re, eotvos)),
        "bubble_drag_coefficient_tomiyama_contaminated" => scalar!(bubble_drag_coefficient_tomiyama_contaminated, core_api::fluid_particle::bubble_drag_coefficient_tomiyama_contaminated, args, (re, eotvos)),
        "distorted_drag_coefficient_ishii_zuber" => scalar!(distorted_drag_coefficient_ishii_zuber, core_api::fluid_particle::distorted_drag_coefficient_ishii_zuber, args, (eotvos)),
        "grace_terminal_velocity" => scalar!(grace_terminal_velocity, core_api::fluid_particle::grace_terminal_velocity, args, (diameter, rho_particle, rho_fluid, mu, surface_tension, g)),
        "random_bed_voidage_jeschar" => scalar!(random_bed_voidage_jeschar, core_api::random_bed::random_bed_voidage_jeschar, args, (diameter_ratio)),
        "random_bed_voidage_dixon" => scalar!(random_bed_voidage_dixon, core_api::random_bed::random_bed_voidage_dixon, args, (diameter_ratio)),
        _ => Err(Error::NoValue { reason: "unknown fixture function" }),
    }
}

// Given a fixture row, when the native dispatcher runs, then core bits and fixture errors agree.
#[rustfmt::skip]
fn emit<T: Float>(name: &str, variant: &str, error: &str, mut args: Vec<f64>, id: &str, precision: &str) -> Result<bool, Failure> {
    use core_api::drag_basic::{OSEEN_RE_MAX, SCHILLER_NAUMANN_RE_MAX, STOKES_RE_MAX};
    let numbered = FUNCTION_NAMES.iter().position(|s| s.to_bytes() == name.as_bytes()).ok_or("unknown function")?;
    let special = matches!(name, "drag_coefficient" | "settling_velocity" | "terminal_reynolds_number" | "terminal_velocity");
    let (code, shape, law) = if special { selected::<T>(variant)? } else { (0, f64::NAN, DragLaw::Stokes) };
    let maximum = match variant {
        "stokes" => STOKES_RE_MAX, "oseen" => OSEEN_RE_MAX,
        "schiller_naumann" => SCHILLER_NAUMANN_RE_MAX, _ => f64::NAN,
    };
    let expected = reference(name, &args, law, maximum);
    if special { args.splice(0..0, [f64::from(code), shape]); }
    if matches!(name, "terminal_reynolds_number" | "terminal_velocity") { args.push(maximum); }
    let mut out = Vec::new();
    let (status, field, valid) = match call::<T>(u32::try_from(numbered)?, &args, &mut out) {
        Ok(()) => (0, String::new(), expected.is_ok_and(|v| out.len() == 1 && out.first().is_some_and(|o| o.to_bits() == v.to_f64().to_bits()))),
        Err(Fault::C(detail)) => {
            let bytes: Vec<_> = detail.field.iter().take_while(|c| **c != 0).map(|c| c.to_ne_bytes()[0]).collect();
            (detail.code, String::from_utf8(bytes)?, expected.is_err() && out.is_empty())
        }
        Err(Fault::BadCall(reason)) => { writeln!(io::stderr(), "{id} {precision} {name}: bad call: {reason}")?; (100, String::new(), false) }
    };
    let (kind, want_field) = error.split_once(':').unwrap_or((error, ""));
    let want_kind = match kind { "-" => 0, "InvalidInput" => 1, "OutOfRange" => 2, "NoValue" => 3, _ => return Err("unknown fixture error".into()) };
    let matches = valid && status & 255 == want_kind && (want_field.is_empty() || field == want_field);
    if !matches { writeln!(io::stderr(), "{id} {precision} {name}: core/dispatcher/fixture mismatch (status {status}, field {field}, expected {error})")?; }
    let encoded = args.iter().map(|a| format!("{:016x}", a.to_bits())).collect::<Vec<_>>().join(",");
    let result = out.first().map_or_else(|| "-".to_owned(), |v| format!("{:016x}", v.to_bits()));
    writeln!(io::stdout(), "R\t{precision}\t{name}\t{id}\t{encoded}\t{status}\t{result}\t{}", if field.is_empty() { "-" } else { &field })?;
    Ok(matches)
}

#[rustfmt::skip]
fn replay<T: Float>(file: &str, input: &str, precision: &str, expected: usize) -> Result<usize, Failure> {
    let mut lines = input.lines().enumerate().filter(|(_, line)| !line.starts_with('#'));
    let header = if expected > 0 { lines.next().ok_or("missing fixture header")?.1 } else { "" };
    let columns: Vec<_> = header.split('\t').collect();
    let column = |name| columns.iter().position(|s| *s == name).ok_or("missing column");
    let mut count = 0;
    let mut failed = false;
    for (line, text) in lines {
        let cells: Vec<_> = text.split('\t').collect();
        let cell = |name| -> Result<&str, Failure> { Ok(*cells.get(column(name)?).ok_or("missing cell")?) };
        let mut args = Vec::new();
        let (name, variant, error) = if expected > 0 {
            for label in ["a1", "a2", "a3", "a4", "a5"] {
                let value = cell(label)?;
                if value != "-" { args.push(value.parse::<f64>()?); }
            }
            (cell("function")?, cell("variant")?, cell("error")?)
        } else {
            let tail = if file.starts_with("bed_voidage") { 2 } else { 4 };
            args = cells.iter().skip(1).take(cells.len() - 1 - tail).map(|v| v.parse::<f64>()).collect::<Result<Vec<_>, _>>()?;
            (*cells.first().ok_or("missing function")?, "-", if tail == 2 { "-" } else { *cells.get(cells.len() - 4).ok_or("missing error")? })
        };
        failed |= !emit::<T>(name, variant, error, args, &format!("{file}:{}", line + 1), precision)?;
        count += 1;
    }
    if expected > 0 { assert_eq!(count, expected, "{precision} fixture row count"); }
    if failed { return Err(format!("{precision} fixture rows failed").into()); }
    Ok(count)
}

// Given each scalar X34 oracle row, when replayed natively, then the dispatcher agrees with the core.
#[rustfmt::skip]
fn replay_x34<T: Float>(precision: &str) -> Result<usize, Failure> {
    let mut count = 0;
    let mut failed = false;
    for (line, text) in include_str!("../../tests/data/x34.tsv").lines().enumerate().filter(|(_, l)| !l.starts_with('#')) {
        let mut cells = text.split('\t');
        let short = cells.next().ok_or("missing function")?;
        let name = match short {
            "re_pl" => "power_law_particle_reynolds_number", "cd_amu" => "power_law_drag_coefficient_amu",
            "cd_kmy" => "power_law_drag_coefficient_kmy", "vt_amu" => "power_law_terminal_velocity_amu",
            "vt_kmy" => "power_law_terminal_velocity_kmy", "yield" => "gravity_yield_number",
            "eotvos" => "eotvos_number", "morton" => "morton_number",
            "mendelson" => "mendelson_bubble_velocity", "davies_taylor" => "davies_taylor_bubble_velocity",
            "tom_clean" => "bubble_drag_coefficient_tomiyama_clean",
            "tom_dirty" => "bubble_drag_coefficient_tomiyama_contaminated",
            "ishii_zuber" => "distorted_drag_coefficient_ishii_zuber", "grace" => "grace_terminal_velocity",
            "jeschar" => "random_bed_voidage_jeschar", "dixon" => "random_bed_voidage_dixon",
            "path" | "basset" => continue,
            _ => return Err("unknown x34 row".into()),
        };
        let args = cells.next().ok_or("missing arguments")?.split(',').map(str::parse::<f64>).collect::<Result<Vec<_>, _>>()?;
        failed |= !emit::<T>(name, "-", "-", args, &format!("x34.tsv:{}", line + 1), precision)?;
        count += 1;
    }
    if failed { return Err(format!("{precision} x34 rows failed").into()); }
    Ok(count)
}

#[rustfmt::skip]
fn main() -> Result<(), Failure> {
    let a = replay::<f64>("values.tsv", include_str!("../../tests/fixtures/values.tsv"), "f64", 2162);
    let b = replay::<f32>("values_f32.tsv", include_str!("../../tests/fixtures/values_f32.tsv"), "f32", 2160);
    let mut total = a? + b?;
    macro_rules! pair { ($file:literal) => {
        total += replay::<f64>(concat!($file, ".tsv"), include_str!(concat!("../../tests/data/", $file, ".tsv")), "f64", 0)?;
        total += replay::<f32>(concat!($file, "_f32.tsv"), include_str!(concat!("../../tests/data/", $file, "_f32.tsv")), "f32", 0)?;
    }; }
    pair!("bed_voidage"); pair!("drag_more_curve"); pair!("drag_more_simple"); pair!("fluidization_more");
    total += replay_x34::<f64>("f64")? + replay_x34::<f32>("f32")?;
    writeln!(io::stdout(), "END {total}")?;
    Ok(())
}
