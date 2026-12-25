//! Given the C# binding and the scope table, when the coverage test runs, then every in-scope function has a
//! Propagate method and a Measured overload, and the generated file is not out of date.

const GENERATED: &str = "csharp/src/FluidParticles.Uncertain.g.cs";

#[test]
fn every_scoped_function_has_a_propagate_method_and_an_overload() {
    let scope = std::fs::read_to_string("docs/uncertainty-scope.md").expect("scope");
    let cs = std::fs::read_to_string(GENERATED).expect("generated C#");
    let in_scope = scope.lines().filter(|l| l.contains("| in scope |")).count();
    assert!(in_scope > 0);
    assert_eq!(
        cs.matches("Propagate(ReadOnlySpan<double>").count(),
        in_scope
    );
    assert_eq!(cs.matches("        return Propagate(\"").count(), in_scope);
    assert_eq!(cs.matches("(Measured ").count(), in_scope);
}

#[test]
fn the_readme_has_a_later_section_and_the_plain_sentence() {
    let page = std::fs::read_to_string("csharp/README.md").expect("README");
    let functions = page.find("## Functions").expect("functions");
    let section = page
        .find("## Numbers with an uncertainty")
        .expect("section");
    assert!(functions < section);
    assert!(page.contains("Plain calls do not change."));
    assert!(!page[..functions].to_lowercase().contains("uncertain"));
}
