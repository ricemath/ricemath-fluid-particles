# Changelog

## Unreleased

- Repository seeded from the ricemath-ht-hx seed (gate, rules, licences) with lint standard v1.
- Shared API: the sealed `Float` trait (f32, f64, libm) and `Error` with the input checks and the
  range check of a correlation (`OutOfRange`).
- `particle_reynolds_number`, `packed_bed_reynolds_number`, `archimedes_number`,
  `stokes_drag_coefficient`, `oseen_drag_coefficient` and `schiller_naumann_drag_coefficient`, with unit
  tests and the replay of every fixture row (f64 and f32).
- Stub modules and specs for the other 30 functions; fixtures for all of them with an mpmath oracle, an
  independent mpmath route and `fluids`, numpy or scipy values; fixture, spec and lint checks in the gate.
