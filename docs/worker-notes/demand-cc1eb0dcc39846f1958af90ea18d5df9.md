start: check header for basset_history_force/particle_trajectory_step, then add C exports
added C exports in capi/src/lib.rs; next: build, header, C test
writing capi/tests/particle_motion.rs (tsv replay through C ABI)
C exports+header+capi test pass; committing; next run capi tests, docs
