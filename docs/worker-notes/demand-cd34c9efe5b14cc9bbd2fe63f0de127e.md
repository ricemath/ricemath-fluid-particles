Plan: add c-release.yml, docs section, capi/tests/c_release_workflow.rs.
The gate bans macos-14 runners, so the workflow uses macos-15-intel and macos-15.
Next: run the focused test, then the gate.
