KEY_TAIL: SVERIF-FIX-1-FLUID-SPHERE
TITLE: Keep the viscosity factor finite at extreme contrast
SIZE: m
DEPENDS_ON: none
TEXT: Resolve F1 in src/drag_shape.rs, tests/sverif.rs and spec/fluid_sphere.yaml; enable extreme_viscosity_factor and extend its checks to f32/f64 and dependent drag/velocity calls. Preserve all passing tests and fixture bounds.
Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given finite viscosity contrast up to MAX in each type, when the factor is called, then it agrees with the independent rational oracle and extreme_viscosity_factor is enabled and passes in tests/sverif.rs.
2. Given valid bubble/drop inputs with extreme contrast, when drag and terminal speed are evaluated, then representable results pass independent oracle bounds and invalid inputs retain named errors in tests/sverif.rs.
KEY_TAIL: SVERIF-FIX-2-DOCUMENTATION
TITLE: State precision policy and complete function examples
SIZE: m
DEPENDS_ON: none
TEXT: Resolve F2 in public Rust documentation, spec/bed_voidage.yaml, docs/ and tests/doc_examples.rs; enumerate precision-policy discrepancies before a separately scoped implementation change. No ignored test is enabled by this documentation row. Keep source citations honest; specify the inertial-voidage admissibility gap without changing formulas.
Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given each public numerical item, when its documentation and examples are audited, then units, range, errors and actual precision policy are explicit and its example compiles in tests/doc_examples.rs or Rust doctests.
2. Given later release functions and inertial voidage outside the physical domain, when the scope and spec are read, then implemented functions and admissibility policy are accurately stated and checked in tests/sverif.rs.
KEY_TAIL: SVERIF-FIX-3-VALIDATION-COVERAGE
TITLE: Complete independent edge and binding validation
SIZE: m
DEPENDS_ON: none
TEXT: Resolve F3 in tests/sverif.rs, tools/sverif/fresh_points.py, tests/sverif/generated/, capi/tests/, wasm replay tests, go/ tests, python/tests/ and docs/sverif/; inspect binding pending-row evidence before treating absent declarations as defects. No F1 ignored test is enabled here. Limits: tests only.
Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given the current binding declarations, when each present function and error path is inventoried and replayed, then omitted functions and live NoConvergence checks are covered with independent expected results in capi/tests/replay.rs, go/cgo/fluidparticlescgo_test.go and python/tests/test_replay.py.
2. Given each spec endpoint, regime switch and typed extreme, when fresh O/X and property checks run, then adjacent typed inputs and named error payloads are covered in tests/sverif.rs; absent sources remain explicitly SKIPPED.
