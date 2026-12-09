# Milestone FPART-MS-RELEASE-1aa5c7a8: Release: the next version

- FPART-GATE-PREFIX-CHECK-SKIPS-PLANNING | Gate prefix check skips docs/planning records | 4645bf40fdd026a9b1e3f042364af69f9d21986a
- FPART-PYTHON-PYO3-PYRMFLUIDPARTICLES | Python pyrmfluidparticles by pyo3: a compiled module with the same names as the ctypes package, inside the same wheel | none (closed without a recorded merge)
  - FPART-PYTHON-PYO3-PYRMFLUIDPARTICLES-1 | pyo3 package python/pyo3 for pyrmfluidparticles._native_pyo3 with exception classes equal to the ctypes errors | 061943a51149eb814b1a90f0c84979a40ed4eb57
  - FPART-PYTHON-PYO3-PYRMFLUIDPARTICLES-2 | pyo3 functions with the same names, parameters and defaults as the ctypes package, and import fallback in __init__.py | 579f14dbd90511300ac82fc71b48d9e725a4a9c3
  - FPART-PYTHON-PYO3-PYRMFLUIDPARTICLES-3 | pyo3 replay, maturin wheel with pyo3 and ctypes layer, gate wheel step and docs | 2e2b666980538c68adf588b84a3df7abe735fcf4
  - FPART-PYTHON-WHEEL-PYRMFLUIDPARTICLES | Python wheel pyrmfluidparticles: the Rust C library inside a platform wheel, import package pyrmfluidparticles, gate step, wheel workflow | 47f3007022febdb828136cd842ff8f4aac4c6d43
- FPART-SVERIF-4-RECHECK-3 | Fluidparticles SVERIF recheck 3: check the open findings again after the fix rows, write the new grade and the next follow-ups | e61ad6771d8bf053fa20c71bde0af4de72b41754
  - FPART-SVERIF-FIX-R3-1-CORE-EXTREMES | Add finite-extreme and pair-precedence checks | ad71208426be36506a0a2306a8f79a132fbe450d
  - FPART-SVERIF-FIX-R3-2-BINDINGS-ERRORS | Complete binding boundary and error matrices | 0a525a0384846d7a9c30cd8c793f47f034796c18
  - FPART-SVERIF-FIX-R3-3-COMMON-REPLAY | Move later suites to the shared replay | a3eb76bbd4c6576a1aad6b11897177e0549cb1b8
