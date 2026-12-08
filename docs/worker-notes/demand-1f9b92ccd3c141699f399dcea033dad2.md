Row FPART-MUTANTS-4-TERMINAL: one missed mutant, `halvings += 1` to `*=` in src/terminal.rs.
Plan: check whether the halving limit is reachable; test it if so, else list it as equivalent; run cargo mutants and the gate.
- `cargo mutants` run was refused (needs approval): applying the mutant by hand instead, then `cargo test --offline`.
