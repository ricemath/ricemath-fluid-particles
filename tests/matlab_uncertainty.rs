//! Given the MATLAB binding and docs/matlab.md, when their text is read, then plain calls keep a
//! numeric fast path, measured calls follow the shared rules and the page states the contract.

fn read(path: &str) -> String {
    std::fs::read_to_string(path).unwrap_or_else(|e| panic!("{path}: {e}"))
}

#[test]
fn records_are_inspected_only_after_the_numeric_test_fails() {
    let call = read("matlab/src/ricemath_fluidparticles_call.m");
    let prepare = call
        .find("function [args, use_single, records]")
        .expect("prepare");
    let body = &call[prepare..];
    let numeric = body.find("isnumeric(x)").expect("numeric test");
    let record = body.find("isstruct(x)").expect("struct test");
    assert!(numeric < record);
}

#[test]
fn measured_path_follows_the_shared_rules() {
    let call = read("matlab/src/ricemath_fluidparticles_call.m");
    assert!(call.contains("_propagate"));
    assert!(call.contains("ricemath:fluidparticles:near_limit"));
    assert!(call.contains("bad_std_dev"));
    assert!(call.contains("unavailable"));
    assert!(call.contains("gradient"));
    let mex = read("matlab/src/mex_core.c");
    assert!(read("matlab/generated/ricemath_fluidparticles_mex_table.h").contains("NULL, &o"));
    assert!(
        !mex.contains("correlation"),
        "independent inputs: no matrix"
    );
}

#[test]
fn every_bound_function_with_a_c_twin_has_a_measured_entry() {
    let table = read("matlab/generated/ricemath_fluidparticles_mex_table.h");
    let header = read("capi/include/ricemath_fluid_particles_uncertain.h");
    let mut seen = 0;
    for line in table
        .lines()
        .filter(|l| l.starts_with("  {\"") && l.contains("_propagate\""))
    {
        let name = line[4..].split("_propagate\"").next().expect("name");
        assert!(
            header.contains(&format!("rm_fluidparticles_{name}_propagate(")),
            "{name}"
        );
        seen += 1;
    }
    assert!(seen >= 60);
}

#[test]
fn docs_show_plain_first_then_side_by_side_uncertainty() {
    let doc = read("docs/matlab.md");
    let section = doc.find("## Uncertainty calls").expect("section");
    assert!(doc.find("```matlab").expect("a MATLAB block") < section);
    assert!(!doc[..section].contains("std_dev"));
    let tail = &doc[section..];
    assert!(tail.contains("stokes_drag_coefficient(0.5)"));
    assert!(tail.contains("struct('value', 0.5, 'std_dev', 0.0005)"));
    assert!(tail.contains("Plain calls do not change"));
    assert!(tail.contains("Record inputs are independent"));
    assert!(tail.contains("gradient"));
    assert!(tail.contains("near_limit"));
    assert!(tail.contains("cannot be recognized"));
}
