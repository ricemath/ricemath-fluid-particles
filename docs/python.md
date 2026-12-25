# Python binding

## Status

Parts 1 to 4 are done: the ctypes package and stubs, all functions and callbacks,
fixture replay, thread tests, and this checked example. The package is built as
platform wheels named `pyrmathfluidparticles`, with the C library inside.

## Install

```sh
pip install pyrmathfluidparticles
```

```python
import pyrmathfluidparticles
```

The package needs CPython 3.11 or later.
Wheels are built for these platforms:

- Linux x86_64 and aarch64 (manylinux 2.28).
- macOS x86_64 and arm64 (macOS 11.0 or later).
- Windows x86_64.

A wheel has no runtime dependency.

The wheel is built with maturin. It holds two layers: the compiled abi3 pyo3
module `pyrmathfluidparticles._native_pyo3` (CPython 3.11 or later) and the ctypes
layer with the C library in `pyrmathfluidparticles/_lib/`. On import the package
uses the compiled module `pyrmathfluidparticles._native_pyo3`; only when that module
cannot be imported does it fall back to the ctypes layer. Both layers give the
same names, signatures and exception classes. The ctypes loader tries
`RICEMATH_FLUID_PARTICLES_LIB` first (used alone when set), then `_lib/` next to
`_native.py`, then `target/release/` of a checkout.

### Build from source

You need Rust, Cargo, maturin and Python 3.11 or later.
Run these commands in the root of a checkout.
The `cp` command shows the Linux library name.
On macOS, copy `libricemath_fluid_particles_capi.dylib`.
On Windows, copy `ricemath_fluid_particles_capi.dll`.

```sh
cargo build --release -p ricemath-fluid-particles-capi
mkdir -p python/pyrmathfluidparticles/_lib
cp target/release/libricemath_fluid_particles_capi.so python/pyrmathfluidparticles/_lib/
maturin build --release -m python/pyo3/Cargo.toml --out target/wheels
```

`tools/python_wheel.sh` (the wheel step of `tools/gate.sh`) does these steps
offline, installs the wheel in a fresh virtual environment, checks that
`pyrmathfluidparticles._native_pyo3` is the module in use, and replays the fixtures.

### Call overhead: ctypes vs pyo3

A call through ctypes converts each argument, calls the C function and then reads
an error structure in Python. A call through the pyo3 module converts the arguments
in Rust and calls the Rust function directly. Measured on 2026-12-07 (Linux x86_64,
CPython 3.14, the release wheel, `timeit`, best of 5 runs of 200000 calls of
`particle_reynolds_number(1.0, 0.1, 1e-3, 1e-3)`): about 343 ns a call through
pyo3 and about 8621 ns a call through ctypes, so the pyo3 module is about 25 times
faster per call. For a vectorised loop of many calls, use the default pyo3 module.
The numbers change with the machine; the ratio is the useful part.

## Why ctypes

`python/pyrmathfluidparticles` is pure Python over the C library in `capi/`.
It uses the Python standard library only. Users need a compatible shared library,
but no compiler to use a library that is already built. Building that library
from source requires Rust and Cargo. The binding contains no replacement formulas.

## Setup

From the repository root, build the shared library and run the example:

```sh
cargo build --release -p ricemath-fluid-particles-capi
PYTHONPATH=python python3 python/examples/example.py
```

`PYTHONPATH=python` makes the package importable. By default it loads the release
library from this checkout: `target/release/libricemath_fluid_particles_capi.so`
on Linux, `.dylib` on macOS, or `ricemath_fluid_particles_capi.dll` on Windows.
To select another library, set `RICEMATH_FLUID_PARTICLES_LIB=<path>` before import;
this selects the shared library, not the Python import path. For example on Linux:

```sh
PYTHONPATH=python RICEMATH_FLUID_PARTICLES_LIB=/path/to/libricemath_fluid_particles_capi.so python3 python/examples/example.py
```

## API

Import with `import pyrmathfluidparticles as fp`. Functions return a Python
`float` or raise an exception. Names without a suffix calculate in f64; `_f32`
rounds inputs to f32, calculates in f32, and widens the result to a Python float.
Use consistent units per call. See [the C API](c-api.md) and `spec/` for input
units, domains, and correlation limits. Invalid inputs raise errors; correlations
never extrapolate beyond their stated range.

The table lists every numerical function and its C entry point. Each last cell
names the Python f32 twin followed by its C entry point.

| Python f64 function | C f64 function | Python f32 / C f32 |
|---|---|---|
| `particle_reynolds_number` | `rm_fluidparticles_particle_reynolds_number` | `particle_reynolds_number_f32` / `rm_fluidparticles_particle_reynolds_number_f32` |
| `packed_bed_reynolds_number` | `rm_fluidparticles_packed_bed_reynolds_number` | `packed_bed_reynolds_number_f32` / `rm_fluidparticles_packed_bed_reynolds_number_f32` |
| `archimedes_number` | `rm_fluidparticles_archimedes_number` | `archimedes_number_f32` / `rm_fluidparticles_archimedes_number_f32` |
| `stokes_drag_coefficient` | `rm_fluidparticles_stokes_drag_coefficient` | `stokes_drag_coefficient_f32` / `rm_fluidparticles_stokes_drag_coefficient_f32` |
| `oseen_drag_coefficient` | `rm_fluidparticles_oseen_drag_coefficient` | `oseen_drag_coefficient_f32` / `rm_fluidparticles_oseen_drag_coefficient_f32` |
| `schiller_naumann_drag_coefficient` | `rm_fluidparticles_schiller_naumann_drag_coefficient` | `schiller_naumann_drag_coefficient_f32` / `rm_fluidparticles_schiller_naumann_drag_coefficient_f32` |
| `clift_gauvin_drag_coefficient` | `rm_fluidparticles_clift_gauvin_drag_coefficient` | `clift_gauvin_drag_coefficient_f32` / `rm_fluidparticles_clift_gauvin_drag_coefficient_f32` |
| `haider_levenspiel_drag_coefficient` | `rm_fluidparticles_haider_levenspiel_drag_coefficient` | `haider_levenspiel_drag_coefficient_f32` / `rm_fluidparticles_haider_levenspiel_drag_coefficient_f32` |
| `morrison_drag_coefficient` | `rm_fluidparticles_morrison_drag_coefficient` | `morrison_drag_coefficient_f32` / `rm_fluidparticles_morrison_drag_coefficient_f32` |
| `cheng_drag_coefficient` | `rm_fluidparticles_cheng_drag_coefficient` | `cheng_drag_coefficient_f32` / `rm_fluidparticles_cheng_drag_coefficient_f32` |
| `khan_richardson_drag_coefficient` | `rm_fluidparticles_khan_richardson_drag_coefficient` | `khan_richardson_drag_coefficient_f32` / `rm_fluidparticles_khan_richardson_drag_coefficient_f32` |
| `swamee_ojha_drag_coefficient` | `rm_fluidparticles_swamee_ojha_drag_coefficient` | `swamee_ojha_drag_coefficient_f32` / `rm_fluidparticles_swamee_ojha_drag_coefficient_f32` |
| `rouse_drag_coefficient` | `rm_fluidparticles_rouse_drag_coefficient` | `rouse_drag_coefficient_f32` / `rm_fluidparticles_rouse_drag_coefficient_f32` |
| `haider_levenspiel_shape_drag_coefficient` | `rm_fluidparticles_haider_levenspiel_shape_drag_coefficient` | `haider_levenspiel_shape_drag_coefficient_f32` / `rm_fluidparticles_haider_levenspiel_shape_drag_coefficient_f32` |
| `ganser_drag_coefficient` | `rm_fluidparticles_ganser_drag_coefficient` | `ganser_drag_coefficient_f32` / `rm_fluidparticles_ganser_drag_coefficient_f32` |
| `ergun_minimum_fluidization_reynolds` | `rm_fluidparticles_ergun_minimum_fluidization_reynolds` | `ergun_minimum_fluidization_reynolds_f32` / `rm_fluidparticles_ergun_minimum_fluidization_reynolds_f32` |
| `wen_yu_minimum_fluidization_reynolds` | `rm_fluidparticles_wen_yu_minimum_fluidization_reynolds` | `wen_yu_minimum_fluidization_reynolds_f32` / `rm_fluidparticles_wen_yu_minimum_fluidization_reynolds_f32` |
| `chitester_minimum_fluidization_reynolds` | `rm_fluidparticles_chitester_minimum_fluidization_reynolds` | `chitester_minimum_fluidization_reynolds_f32` / `rm_fluidparticles_chitester_minimum_fluidization_reynolds_f32` |
| `grace_minimum_fluidization_reynolds` | `rm_fluidparticles_grace_minimum_fluidization_reynolds` | `grace_minimum_fluidization_reynolds_f32` / `rm_fluidparticles_grace_minimum_fluidization_reynolds_f32` |
| `richardson_zaki_exponent` | `rm_fluidparticles_richardson_zaki_exponent` | `richardson_zaki_exponent_f32` / `rm_fluidparticles_richardson_zaki_exponent_f32` |
| `garside_al_dibouni_exponent` | `rm_fluidparticles_garside_al_dibouni_exponent` | `garside_al_dibouni_exponent_f32` / `rm_fluidparticles_garside_al_dibouni_exponent_f32` |
| `rowe_exponent` | `rm_fluidparticles_rowe_exponent` | `rowe_exponent_f32` / `rm_fluidparticles_rowe_exponent_f32` |
| `di_felice_wall_factor` | `rm_fluidparticles_di_felice_wall_factor` | `di_felice_wall_factor_f32` / `rm_fluidparticles_di_felice_wall_factor_f32` |
| `dimensionless_diameter` | `rm_fluidparticles_dimensionless_diameter` | `dimensionless_diameter_f32` / `rm_fluidparticles_dimensionless_diameter_f32` |
| `dimensionless_velocity` | `rm_fluidparticles_dimensionless_velocity` | `dimensionless_velocity_f32` / `rm_fluidparticles_dimensionless_velocity_f32` |
| `ferguson_church_dimensionless_velocity` | `rm_fluidparticles_ferguson_church_dimensionless_velocity` | `ferguson_church_dimensionless_velocity_f32` / `rm_fluidparticles_ferguson_church_dimensionless_velocity_f32` |
| `francis_wall_factor` | `rm_fluidparticles_francis_wall_factor` | `francis_wall_factor_f32` / `rm_fluidparticles_francis_wall_factor_f32` |
| `haberman_sayre_wall_factor` | `rm_fluidparticles_haberman_sayre_wall_factor` | `haberman_sayre_wall_factor_f32` / `rm_fluidparticles_haberman_sayre_wall_factor_f32` |
| `hadamard_rybczynski_drag_coefficient` | `rm_fluidparticles_hadamard_rybczynski_drag_coefficient` | `hadamard_rybczynski_drag_coefficient_f32` / `rm_fluidparticles_hadamard_rybczynski_drag_coefficient_f32` |
| `hadamard_rybczynski_factor` | `rm_fluidparticles_hadamard_rybczynski_factor` | `hadamard_rybczynski_factor_f32` / `rm_fluidparticles_hadamard_rybczynski_factor_f32` |
| `hadamard_rybczynski_terminal_velocity` | `rm_fluidparticles_hadamard_rybczynski_terminal_velocity` | `hadamard_rybczynski_terminal_velocity_f32` / `rm_fluidparticles_hadamard_rybczynski_terminal_velocity_f32` |
| `holzer_sommerfeld_drag_coefficient` | `rm_fluidparticles_holzer_sommerfeld_drag_coefficient` | `holzer_sommerfeld_drag_coefficient_f32` / `rm_fluidparticles_holzer_sommerfeld_drag_coefficient_f32` |
| `munroe_wall_factor` | `rm_fluidparticles_munroe_wall_factor` | `munroe_wall_factor_f32` / `rm_fluidparticles_munroe_wall_factor_f32` |
| `stokes_number` | `rm_fluidparticles_stokes_number` | `stokes_number_f32` / `rm_fluidparticles_stokes_number_f32` |
| `tran_cong_drag_coefficient` | `rm_fluidparticles_tran_cong_drag_coefficient` | `tran_cong_drag_coefficient_f32` / `rm_fluidparticles_tran_cong_drag_coefficient_f32` |
| `hindered_settling_velocity` | `rm_fluidparticles_hindered_settling_velocity` | `hindered_settling_velocity_f32` / `rm_fluidparticles_hindered_settling_velocity_f32` |
| `expanded_bed_voidage` | `rm_fluidparticles_expanded_bed_voidage` | `expanded_bed_voidage_f32` / `rm_fluidparticles_expanded_bed_voidage_f32` |
| `ergun_pressure_gradient` | `rm_fluidparticles_ergun_pressure_gradient` | `ergun_pressure_gradient_f32` / `rm_fluidparticles_ergun_pressure_gradient_f32` |
| `kta_pressure_gradient` | `rm_fluidparticles_kta_pressure_gradient` | `kta_pressure_gradient_f32` / `rm_fluidparticles_kta_pressure_gradient_f32` |
| `kozeny_carman_pressure_gradient` | `rm_fluidparticles_kozeny_carman_pressure_gradient` | `kozeny_carman_pressure_gradient_f32` / `rm_fluidparticles_kozeny_carman_pressure_gradient_f32` |
| `ergun_superficial_velocity` | `rm_fluidparticles_ergun_superficial_velocity` | `ergun_superficial_velocity_f32` / `rm_fluidparticles_ergun_superficial_velocity_f32` |
| `stokes_relaxation_time` | `rm_fluidparticles_stokes_relaxation_time` | `stokes_relaxation_time_f32` / `rm_fluidparticles_stokes_relaxation_time_f32` |
| `stokes_transient_velocity` | `rm_fluidparticles_stokes_transient_velocity` | `stokes_transient_velocity_f32` / `rm_fluidparticles_stokes_transient_velocity_f32` |
| `stokes_transient_distance` | `rm_fluidparticles_stokes_transient_distance` | `stokes_transient_distance_f32` / `rm_fluidparticles_stokes_transient_distance_f32` |
| `stokes_terminal_velocity` | `rm_fluidparticles_stokes_terminal_velocity` | `stokes_terminal_velocity_f32` / `rm_fluidparticles_stokes_terminal_velocity_f32` |
| `drag_coefficient` | `rm_fluidparticles_drag_coefficient` | `drag_coefficient_f32` / `rm_fluidparticles_drag_coefficient_f32` |
| `settling_velocity` | `rm_fluidparticles_settling_velocity` | `settling_velocity_f32` / `rm_fluidparticles_settling_velocity_f32` |
| `terminal_reynolds_number` | `rm_fluidparticles_terminal_reynolds_number` | `terminal_reynolds_number_f32` / `rm_fluidparticles_terminal_reynolds_number_f32` |
| `terminal_velocity` | `rm_fluidparticles_terminal_velocity` | `terminal_velocity_f32` / `rm_fluidparticles_terminal_velocity_f32` |
| `power_law_particle_reynolds_number` | `rm_fluidparticles_power_law_particle_reynolds_number` | `power_law_particle_reynolds_number_f32` / `rm_fluidparticles_power_law_particle_reynolds_number_f32` |
| `power_law_drag_coefficient_amu` | `rm_fluidparticles_power_law_drag_coefficient_amu` | `power_law_drag_coefficient_amu_f32` / `rm_fluidparticles_power_law_drag_coefficient_amu_f32` |
| `power_law_drag_coefficient_kmy` | `rm_fluidparticles_power_law_drag_coefficient_kmy` | `power_law_drag_coefficient_kmy_f32` / `rm_fluidparticles_power_law_drag_coefficient_kmy_f32` |
| `power_law_terminal_velocity_amu` | `rm_fluidparticles_power_law_terminal_velocity_amu` | `power_law_terminal_velocity_amu_f32` / `rm_fluidparticles_power_law_terminal_velocity_amu_f32` |
| `power_law_terminal_velocity_kmy` | `rm_fluidparticles_power_law_terminal_velocity_kmy` | `power_law_terminal_velocity_kmy_f32` / `rm_fluidparticles_power_law_terminal_velocity_kmy_f32` |
| `gravity_yield_number` | `rm_fluidparticles_gravity_yield_number` | `gravity_yield_number_f32` / `rm_fluidparticles_gravity_yield_number_f32` |
| `eotvos_number` | `rm_fluidparticles_eotvos_number` | `eotvos_number_f32` / `rm_fluidparticles_eotvos_number_f32` |
| `morton_number` | `rm_fluidparticles_morton_number` | `morton_number_f32` / `rm_fluidparticles_morton_number_f32` |
| `mendelson_bubble_velocity` | `rm_fluidparticles_mendelson_bubble_velocity` | `mendelson_bubble_velocity_f32` / `rm_fluidparticles_mendelson_bubble_velocity_f32` |
| `davies_taylor_bubble_velocity` | `rm_fluidparticles_davies_taylor_bubble_velocity` | `davies_taylor_bubble_velocity_f32` / `rm_fluidparticles_davies_taylor_bubble_velocity_f32` |
| `bubble_drag_coefficient_tomiyama_clean` | `rm_fluidparticles_bubble_drag_coefficient_tomiyama_clean` | `bubble_drag_coefficient_tomiyama_clean_f32` / `rm_fluidparticles_bubble_drag_coefficient_tomiyama_clean_f32` |
| `bubble_drag_coefficient_tomiyama_contaminated` | `rm_fluidparticles_bubble_drag_coefficient_tomiyama_contaminated` | `bubble_drag_coefficient_tomiyama_contaminated_f32` / `rm_fluidparticles_bubble_drag_coefficient_tomiyama_contaminated_f32` |
| `distorted_drag_coefficient_ishii_zuber` | `rm_fluidparticles_distorted_drag_coefficient_ishii_zuber` | `distorted_drag_coefficient_ishii_zuber_f32` / `rm_fluidparticles_distorted_drag_coefficient_ishii_zuber_f32` |
| `grace_terminal_velocity` | `rm_fluidparticles_grace_terminal_velocity` | `grace_terminal_velocity_f32` / `rm_fluidparticles_grace_terminal_velocity_f32` |
| `random_bed_voidage_jeschar` | `rm_fluidparticles_random_bed_voidage_jeschar` | `random_bed_voidage_jeschar_f32` / `rm_fluidparticles_random_bed_voidage_jeschar_f32` |
| `random_bed_voidage_dixon` | `rm_fluidparticles_random_bed_voidage_dixon` | `random_bed_voidage_dixon_f32` / `rm_fluidparticles_random_bed_voidage_dixon_f32` |

Other public exports:

| Python name | Meaning |
|---|---|
| `DragLaw` | IntEnum with the twelve stable C law codes, from STOKES to GANSER |
| `drag_law` | Make an f64 callback from a law and optional sphericity |
| `drag_law_f32` | Make an f32 callback from a law and optional sphericity |
| `FluidParticlesError` | Base exception for a native failure |
| `InvalidInputError` | Kind 1, also a ValueError |
| `OutOfRangeError` | Kind 2, also a ValueError |
| `NoValueError` | Kind 3, also an ArithmeticError |
| `NoConvergenceError` | Kind 4, also an ArithmeticError |
| `BadCorrelationError` | Invalid correlation matrix passed with uncertain inputs |
| `BadStdDevError` | Negative, infinite or NaN std_dev of an uncertain input |
| `UnavailableError` | Every requested uncertain output is unavailable |
| `NearLimitWarning` | UserWarning: an input lies within two standard deviations of its limit |
| `LibraryNotFoundError` | OSError raised if the shared library cannot be loaded |
| `__version__` | Version string from rm_fluidparticles_version |

`drag_coefficient(law, sphericity, re)` and
`settling_velocity(law, sphericity, diameter, rho_particle, rho_fluid, mu, g)`
accept `DragLaw` or its integer code. Shape laws HAIDER_LEVENSPIEL_SHAPE and GANSER
use sphericity; sphere laws ignore it. Their f32 twins have the same arguments.
`drag_law(law, sphericity=math.nan)` returns a callable for a built-in law.

`terminal_reynolds_number(drag, ar, re_max)` and
`terminal_velocity(drag, diameter, rho_particle, rho_fluid, mu, g, re_max)` accept
a Python callable `drag(re)` returning Cd. No C context argument is exposed.
Choose `re_max` inside the callback range. The callback runs synchronously on the
calling thread, and the binding keeps it alive until the native call returns.
For f32 use the f32 terminal function and an f32 callback such as `drag_law_f32`.
Callback exceptions are captured per call, represented by NaN across the C
boundary, then re-raised as the original Python exception after the C call;
the native error is chained as its cause. A non-finite callback result raises
`NoValueError`. No Python exception unwinds across the C boundary.

Every `FluidParticlesError` carries `status` (full C status), `kind` (low byte),
`status_name` (C kind name), `position` (zero-based C argument position, or -1),
`name` (core input field, possibly empty), and `reason` (core error explanation).
The status is `kind + 256 * (position + 1)` when a position is known.
The core field can name an internally computed quantity with no C position.
`LibraryNotFoundError` reports the override and fallback paths; it has no native
error fields because no C call was made.

## Measured inputs

Plain calls do not change: `fp.stokes_drag_coefficient(0.5)` gives the same float as before.
A measured number is an object with the attributes `nominal` and `std_dev`. The call with a
measured input uses the same function name and the same argument order:

| Plain | Measured |
|---|---|
| `fp.stokes_drag_coefficient(0.5)` | `fp.stokes_drag_coefficient(m)` with `m.nominal == 0.5` and `m.std_dev == 0.01` |

- `std_dev` is one standard deviation in the unit of the input; a temperature difference uses
  the difference unit.
- A `std_dev` of zero means the input is exact. A plain number is exact.
- A `NearLimitWarning` says the interval of two standard deviations reaches a limit; the result
  is still returned.
- `BadStdDevError` names `std_dev`. `UnavailableError` means the output has no single-valued
  uncertainty.

## Threads

The C library keeps no stored error data. Each Python call creates its own output
and detail struct, and copies error fields into its own exception. Independent
calls may run concurrently. ctypes releases the Python lock during a C call;
Python callbacks reacquire it. Synchronize shared mutable callback data yourself.
See [Output, panic and thread rules](c-api.md#output-panic-and-thread-rules).

`python/tests/test_threads.py` uses eight workers to replay every fixture case
four times, comparing with serial result bits and error classes and fields.
It also decodes a detail-free error code on another thread after that thread
makes a different failing call. The thread replay must finish within 20 seconds.

## Equal bits

Part 3, `python/tests/test_replay.py`, compares all 4,322 generated fixture rows
for 36 functions in f64 and f32 with native Rust results from the same checkout.
It checks exact result bits and error status and field names. f32 outputs are
widened exactly to f64 for comparison. The rows include domain and range errors,
overflow, and solver cases. This proves the binding preserves the native result
for those cases; it does not establish accuracy for inputs outside the fixtures.
The crate validation routes and tolerances are described in [PLAN.md](../PLAN.md).

## Example

[`python/examples/example.py`](../python/examples/example.py) uses the same sand
grain in water as the [C example](../capi/examples/example.c): diameter 1e-4 m,
particle density 2650 kg/m³, fluid density 1000 kg/m³, viscosity 1e-3 Pa s,
and gravity 9.81 m/s². It shows Stokes Cd, Archimedes number, settling with
`DragLaw.SCHILLER_NAUMANN`, Stokes terminal velocity, a Python callback with
`re_max=1000`, Ergun pressure gradient, f32 settling, and a range error.
It writes f64 values with 15 significant digits and f32 with 6, matching the C
formats `%.15g` and `%.6g`. `python/tests/test_example.py` runs the example and
checks its output against this block and the C document; it also checks the
sections above and that the API tables cover every public export.

<!-- expected output of python/examples/example.py -->
```text
Stokes Cd: 48
Archimedes number: 16.1865
Settling velocity: 0.00796963582293183 m/s
Stokes terminal velocity: 0.0089925 m/s
Callback terminal velocity: 0.00796963582293183 m/s
Ergun pressure gradient: 10078.125 Pa/m
Settling velocity f32: 0.00796964 m/s
Stokes at Re=2: status=258 kind=2 name=out_of_range position=0 field=re reason=above the upper end of the stated range of the correlation
```
