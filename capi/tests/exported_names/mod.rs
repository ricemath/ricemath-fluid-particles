// Names that `nm` prints for a library. On macOS (Apple targets) every C symbol has one
// underscore in front of its name, so one leading underscore is taken off; on other systems the
// names are used as printed.

use std::collections::BTreeSet;

/// Returns the exported names of an `nm -g --defined-only` listing. `apple` says whether the
/// listing came from an Apple target, where one leading underscore is removed from each name.
pub(crate) fn exported_names(listing: &str, apple: bool) -> BTreeSet<&str> {
    listing
        .lines()
        .filter_map(|l| l.split_whitespace().last())
        .map(|n| {
            if apple {
                n.strip_prefix('_').unwrap_or(n)
            } else {
                n
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::exported_names;

    const LINUX: &str = "0000000000001234 T rm_fluidparticles_alpha_u\n\
                         0000000000001240 T rm_fluidparticles_beta_propagate\n";
    const MACOS: &str = "0000000000001234 T _rm_fluidparticles_alpha_u\n\
                         0000000000001240 T _rm_fluidparticles_beta_propagate\n";

    #[test]
    fn macos_and_linux_listings_give_the_same_names() {
        // Given a macOS listing and a Linux listing of the same library, when their names are read, then both give the same names.
        let mac = exported_names(MACOS, true);
        let linux = exported_names(LINUX, false);
        assert_eq!(mac, linux);
        assert!(mac.contains("rm_fluidparticles_alpha_u"));
        assert!(mac.contains("rm_fluidparticles_beta_propagate"));
        assert_eq!(mac.len(), 2);
    }

    #[test]
    fn a_missing_name_is_still_missing() {
        // Given a macOS listing without one declared name, when the names are read, then that name is not found.
        let mac = exported_names(MACOS, true);
        assert!(!mac.contains("rm_fluidparticles_gamma_u"));
        let linux = exported_names(LINUX, false);
        assert!(!linux.contains("rm_fluidparticles_gamma_u"));
    }

    #[test]
    fn only_one_underscore_is_removed_on_apple() {
        // Given a macOS name with two leading underscores, when the names are read, then one underscore remains.
        let names = exported_names("0 T __rm_x\n", true);
        assert!(names.contains("_rm_x"));
        assert!(!names.contains("rm_x"));
    }

    #[test]
    fn non_apple_names_keep_their_underscore() {
        // Given a Linux listing with a leading underscore, when the names are read, then the underscore is kept.
        let names = exported_names("0 T _rm_x\n", false);
        assert!(names.contains("_rm_x"));
    }

    #[test]
    fn empty_listing_gives_no_names() {
        // Given an empty listing, when the names are read, then no names are returned.
        assert!(exported_names("", true).is_empty());
        assert!(exported_names("", false).is_empty());
    }
}
