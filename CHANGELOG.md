# Changelog

## Unreleased

- C library `capi/` (static and shared library, generated header `capi/include/ricemath_fluidparticles.h`, every function in f64 and f32, no_std static library, not published).
- WebAssembly module `wasm/` and JavaScript wrapper `wasm/js/` (`@ricemath/fluid-particles`, private, not published); every fixture row replays under Node with the bits of the native build.

- Python package `python/ricemath_fluid_particles` (ctypes over the C library, standard library only, not published); every fixture row replays with the bits of the Rust core.

## 0.1.0 (not yet published)

- Shared API: sealed `Float` trait for f32 and f64 with libm, `Error`, and `DragLaw` dispatch.
- All 36 functions are implemented and re-exported at the crate root:
- `stokes_drag_coefficient`, `oseen_drag_coefficient`, `schiller_naumann_drag_coefficient`.
- `clift_gauvin_drag_coefficient`, `haider_levenspiel_drag_coefficient`, `morrison_drag_coefficient`.
- `haider_levenspiel_shape_drag_coefficient`, `ganser_drag_coefficient`.
- `cheng_drag_coefficient`, `khan_richardson_drag_coefficient`, `swamee_ojha_drag_coefficient`, `rouse_drag_coefficient`.
- `ergun_minimum_fluidization_reynolds`, `wen_yu_minimum_fluidization_reynolds`, `chitester_minimum_fluidization_reynolds`, `grace_minimum_fluidization_reynolds`.
- `richardson_zaki_exponent`, `garside_al_dibouni_exponent`, `rowe_exponent`, `hindered_settling_velocity`, `expanded_bed_voidage`.
- `drag_coefficient`, `settling_velocity`.
- `particle_reynolds_number`, `packed_bed_reynolds_number`, `archimedes_number`.
- `ergun_pressure_gradient`, `kta_pressure_gradient`, `kozeny_carman_pressure_gradient`, `ergun_superficial_velocity`.
- `terminal_reynolds_number`, `terminal_velocity`, `stokes_terminal_velocity`.
- `stokes_relaxation_time`, `stokes_transient_velocity`, `stokes_transient_distance`.
- Oracle replay and property tests cover f64 and f32, input errors and stated ranges.
  [`docs/validation-report.json`](docs/validation-report.json) records fixture counts, route X counts
  and the largest route O error for each function and type; the gate regenerates and compares it.
- Release metadata is 0.1.0; publishing remains disabled pending the owner's checklist and decisions.
