start: check header for basset_history_force/particle_trajectory_step, then add C exports
added C exports in capi/src/lib.rs; next: build, header, C test
writing capi/tests/particle_motion.rs (tsv replay through C ABI)
C exports+header+capi test pass; committing; next run capi tests, docs
c-api.md sections done; next: other tools' header checks (check_pages, matlab/r/fortran generators), CHANGELOG
generators (csharp/cobol/r/fortran/java test) mis-handle pointer args: adding skip of pointer-array exports; the languages stay open
java tests skip the 2 pointer exports; next: cargo tests plain_api_unchanged, fortran_foundation, x34_bindings, perl; CHANGELOG; docs functions.md
final: C done+tested; other 9 languages open (PARTIAL)
