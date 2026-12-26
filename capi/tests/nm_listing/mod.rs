// The one call of `nm` that both symbol tests use. The nm of Xcode (macOS) cannot read some members
// of the Rust standard library and exits with an error, so the printed lines are read even after an
// error exit. A missing wanted name, and an empty listing, still fail the check.

use super::exported_names::exported_names;
use std::path::Path;
use std::process::Command;

/// Runs `nm -g --defined-only` on the library and returns the lines it printed, also after an error exit.
pub(crate) fn nm_listing(lib: &Path) -> String {
    let out = Command::new("nm")
        .arg("-g")
        .arg("--defined-only")
        .arg(lib)
        .output();
    assert!(out.is_ok(), "nm did not start");
    let Ok(out) = out else { return String::new() };
    if !out.status.success() {
        let note = format!(
            "nm exited with an error; reading the lines it printed: {}\n",
            String::from_utf8_lossy(&out.stderr)
        );
        let _ = std::io::Write::write_all(&mut std::io::stderr(), note.as_bytes());
    }
    String::from_utf8_lossy(&out.stdout).into_owned()
}

/// Checks a listing: it must not be empty, and each wanted name must be among its exported names.
/// `apple` says whether the listing came from an Apple target.
pub(crate) fn check_listing(listing: &str, apple: bool, wanted: &[&str]) -> Result<(), String> {
    if listing.trim().is_empty() {
        return Err("the listing is empty".to_string());
    }
    let exported = exported_names(listing, apple);
    for name in wanted {
        if !exported.contains(name) {
            return Err(format!("{name} is not exported"));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::check_listing;

    const MACOS: &str = "0000000000001234 T _rm_fluidparticles_alpha_u\n\
                         0000000000001240 T _rm_fluidparticles_beta_propagate\n";

    #[test]
    fn printed_lines_with_every_wanted_name_pass() {
        // Given a macOS listing with two wanted names, when it is checked, then the check passes.
        assert!(
            check_listing(
                MACOS,
                true,
                &[
                    "rm_fluidparticles_alpha_u",
                    "rm_fluidparticles_beta_propagate"
                ]
            )
            .is_ok()
        );
    }

    #[test]
    fn a_missing_symbol_fails_the_check() {
        // Given a macOS listing without gamma, when gamma is wanted, then the check fails and names it.
        let err = check_listing(
            MACOS,
            true,
            &["rm_fluidparticles_alpha_u", "rm_fluidparticles_gamma_u"],
        );
        assert_eq!(
            err,
            Err("rm_fluidparticles_gamma_u is not exported".to_string())
        );
    }

    #[test]
    fn an_empty_listing_fails_the_check() {
        // Given an empty listing, when a name is wanted, then the check fails, also for a blank text.
        assert!(check_listing("", false, &["rm_fluidparticles_alpha_u"]).is_err());
        assert!(check_listing("  \n", true, &[]).is_err());
    }
}
