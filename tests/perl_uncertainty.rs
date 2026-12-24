//! Given the Perl binding and docs/perl.md, when their text is read, then plain calls keep a
//! numeric fast path, uncertain calls follow the shared rules and the page states the contract.

fn read(path: &str) -> String {
    std::fs::read_to_string(path).unwrap_or_else(|e| panic!("{path}: {e}"))
}

#[test]
fn plain_call_checks_for_a_reference_only_after_the_arity_check() {
    let pm = read("perl/lib/Math/RiceMath/FluidParticles.pm");
    let table = pm.find("for my $row (@TABLE)").expect("table loop");
    let body = &pm[table..];
    let arity = body.find("needs $count arguments").expect("arity check");
    let record = body.find("call_uncertain").expect("uncertain call");
    let plain = body.find("FFI::call(").expect("plain call");
    assert!(arity < record && record < plain);
    assert!(body.contains("if ref;"));
}

#[test]
fn uncertain_path_follows_the_shared_rules() {
    let ffi = read("perl/lib/Math/RiceMath/FluidParticles/FFI.pm");
    assert!(ffi.contains("_propagate"));
    assert!(
        ffi.contains("undef,"),
        "independent inputs: no correlation matrix"
    );
    assert!(ffi.contains("correlations would be lost"));
    assert!(ffi.contains("std_dev"));
    assert!(ffi.contains("carp \"near_limit:"));
    assert!(ffi.contains("unavailable"));
    assert!(ffi.contains("gradient"));
}

#[test]
fn every_table_function_has_a_c_propagate_twin() {
    let pm = read("perl/lib/Math/RiceMath/FluidParticles.pm");
    let header = read("capi/include/ricemath_fluid_particles_uncertain.h");
    let start = pm.find("my @TABLE").expect("table");
    let end = pm
        .find("# Functions that take a drag law first")
        .expect("end");
    let mut seen = 0;
    for line in pm[start..end].split("[ '").skip(1) {
        let name: String = line
            .chars()
            .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
            .collect();
        assert!(
            header.contains(&format!("rm_fluidparticles_{name}_propagate(")),
            "{name}"
        );
        seen += 1;
    }
    assert!(seen >= 40);
}

#[test]
fn docs_show_plain_first_then_side_by_side_uncertainty() {
    let doc = read("docs/perl.md");
    let section = doc.find("## Uncertainty calls").expect("section");
    assert!(doc.find("```perl").expect("a Perl block") < section);
    assert!(!doc[..section].contains("std_dev"));
    let tail = &doc[section..];
    assert!(tail.contains("stokes_drag_coefficient(0.5)"));
    assert!(tail.contains("{ value => 0.5, std_dev => 0.0005 }"));
    assert!(tail.contains("Plain calls do not change"));
    assert!(tail.contains("Record inputs are independent"));
    assert!(tail.contains("gradient"));
    assert!(tail.contains("near_limit"));
}
