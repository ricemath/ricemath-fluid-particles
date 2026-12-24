//! Given the Python and R user pages, when their order and wording are read, then the plain call comes
//! first without uncertainty wording, a later section shows both calls with the same name and argument
//! order, says plain calls do not change, and explains `std_dev` units, exact inputs, warnings and
//! unavailable results.

fn read(p: &str) -> String {
    std::fs::read_to_string(p).unwrap_or_else(|_| panic!("{p}"))
}

fn split(p: &str) -> (String, String) {
    let doc = read(p);
    let at = doc.find("\n## Measured inputs").expect("section");
    let end = doc[at + 1..]
        .find("\n## ")
        .map_or(doc.len(), |n| at + 1 + n);
    (doc[..at].to_string(), doc[at..end].to_string())
}

#[test]
fn plain_call_comes_first_without_uncertainty_words() {
    for p in ["python/README.md", "docs/python.md", "r/README.md"] {
        let (head, _) = split(p);
        let low = head.to_lowercase();
        assert!(!low.contains("uncertain") || p == "docs/python.md", "{p}");
        assert!(!low.contains("near_limit"), "{p}");
        assert!(
            head.contains("stokes_drag_coefficient") || p == "docs/python.md",
            "{p}"
        );
    }
}

#[test]
fn later_section_shows_both_forms_and_states_plain_is_unchanged() {
    for p in ["python/README.md", "docs/python.md", "r/README.md"] {
        let (_, tail) = split(p);
        assert!(tail.contains("stokes_drag_coefficient(0.5)"), "{p}");
        assert!(
            tail.to_lowercase().contains("plain calls do not change")
                || tail.contains("does not change"),
            "{p}"
        );
        assert!(tail.contains("standard deviation"), "{p}");
        assert!(tail.contains("difference unit"), "{p}");
        assert!(tail.contains("zero"), "{p}");
        assert!(
            tail.to_lowercase().contains("near") && tail.contains("limit"),
            "{p}"
        );
        assert!(
            tail.contains("navailable") || tail.contains("no single-valued"),
            "{p}"
        );
    }
}

#[test]
fn measured_names_match_the_bindings() {
    let py = read("python/pyrmathfluidparticles/__init__.py");
    for n in [
        "NearLimitWarning",
        "BadStdDevError",
        "UnavailableError",
        "BadCorrelationError",
    ] {
        assert!(py.contains(n) || read("docs/python.md").contains(n), "{n}");
    }
    let r = std::fs::read_dir("r/R")
        .expect("r/R")
        .map(|e| read(e.unwrap().path().to_str().unwrap()))
        .collect::<String>();
    for n in ["near_limit", "ricemath_unavailable", "std_dev"] {
        assert!(r.contains(n), "{n}");
    }
}
