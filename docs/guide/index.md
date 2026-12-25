# Choose a fluid-particle calculation

Find Rust functions for particle drag coefficient, settling velocity in m/s, packed-bed pressure drop in Pa/m, and minimum fluidization Reynolds number. Each guide gives a runnable example, input units and ranges, errors, and numerical validation limits.

## What you can compute

These task groups follow [the README](../../README.md#what-you-can-compute).

- [Drag coefficient of a sphere](drag-coefficient-of-a-sphere.md): Choose Stokes, Oseen, Schiller-Naumann, or another sphere correlation from particle Reynolds number.
- [Drag coefficient of a non-spherical particle](drag-coefficient-of-a-non-spherical-particle.md): Use sphericity with Haider-Levenspiel or Ganser for isometric particles.
- [Terminal settling velocity](terminal-settling-velocity.md): Solve isolated-particle terminal speed with a selected drag law or the Stokes closed form.
- [Transient settling under Stokes drag](transient-settling-under-stokes-drag.md): Compute relaxation time, velocity, and displacement after a time.
- [Hindered settling and bed expansion](hindered-settling-and-bed-expansion.md): Compute Richardson-Zaki, Garside-Al-Dibouni, or Rowe exponents and invert velocity for voidage.
- [Packed-bed pressure drop](packed-bed-pressure-drop.md): Evaluate Ergun, KTA, or Kozeny-Carman pressure gradient and invert Ergun for superficial velocity.
- [Minimum fluidization Reynolds number](minimum-fluidization-reynolds-number.md): Use the Ergun balance, Wen-Yu, Chitester, or Grace and convert Re_mf to velocity.
- [Numbers with an uncertainty](numbers-with-an-uncertainty.md): Add a standard deviation to each input and get one for the result. The plain calls do not change.

## Which function do I need?

| Question or synonym | Function to start with | Guide |
|---|---|---|
| What is the sphere drag coefficient, Cd or drag factor, at a given Re? | `drag_coefficient`, `schiller_naumann_drag_coefficient` | [Sphere drag](drag-coefficient-of-a-sphere.md) |
| How do shape factor and sphericity affect non-spherical particle drag? | `haider_levenspiel_shape_drag_coefficient`, `ganser_drag_coefficient` | [Shape drag](drag-coefficient-of-a-non-spherical-particle.md) |
| What is terminal fall speed, settling velocity, or rise-speed magnitude? | `settling_velocity`, `stokes_terminal_velocity` | [Terminal speed](terminal-settling-velocity.md) |
| How long does settling take to relax, and how far does the particle travel? | `stokes_relaxation_time`, `stokes_transient_velocity`, `stokes_transient_distance` | [Transient settling](transient-settling-under-stokes-drag.md) |
| How does concentration slow settling, or what is expanded-bed voidage? | `hindered_settling_velocity`, `expanded_bed_voidage` | [Hindered settling](hindered-settling-and-bed-expansion.md) |
| What is packed-bed pressure drop, pressure loss per length, or dP/L? | `ergun_pressure_gradient`, `kta_pressure_gradient`, `kozeny_carman_pressure_gradient` | [Packed-bed pressure](packed-bed-pressure-drop.md) |
| What superficial flow velocity gives a specified Ergun pressure gradient? | `ergun_superficial_velocity` | [Inverse Ergun](packed-bed-pressure-drop.md) |
| What is incipient or minimum fluidization velocity, U_mf or Re_mf? | `wen_yu_minimum_fluidization_reynolds`, `ergun_minimum_fluidization_reynolds` | [Minimum fluidization](minimum-fluidization-reynolds-number.md) |
| Do I need particle Reynolds number, packed-bed Re′, or Archimedes number Ar? | `particle_reynolds_number`, `packed_bed_reynolds_number`, `archimedes_number` | [All function inputs](../../README.md#function-index), [Re′](packed-bed-pressure-drop.md), [Ar](minimum-fluidization-reynolds-number.md) |

Use one consistent unit system per call. Dimensionless inputs have no units; the guide tables show SI for physical inputs. The crate returns magnitudes for terminal speed and rejects inputs outside a correlation's stated range. See [error handling](../../README.md#errors-and-input-rules) and [validation results](../validation-report.json) before choosing a method.

See the [arithmetic precision and admissibility policy](../precision-policy.md) for
per-type evaluation, the open D45 discrepancies, and Wen-Yu voidage limits.
Later module APIs are inventoried in the [release scope](../../PLAN.md#later-implemented-rust-api).
