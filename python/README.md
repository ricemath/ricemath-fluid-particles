# pyrmathfluidparticles

This package calculates how particles move in a fluid and how a fluid flows through particle beds.
It is for engineers and scientists who use Python.
It uses published correlations, for example Schiller-Naumann, Richardson-Zaki, Ergun and Wen-Yu.
A correlation never extrapolates: an input outside its stated range raises an exception.

## Install

```sh
pip install pyrmathfluidparticles
```

The package needs CPython 3.11 or later.
Wheels are built for these platforms:

- Linux x86_64 and aarch64 (manylinux 2.28).
- macOS x86_64 and arm64 (macOS 11.0 or later).
- Windows x86_64.

A wheel has no runtime dependency.
For more, read the [install guide](https://github.com/ricemath/ricemath-fluid-particles/blob/main/docs/python-install.md), the [wheel notes](https://github.com/ricemath/ricemath-fluid-particles/blob/main/docs/python-wheels.md) and the [Python notes](https://github.com/ricemath/ricemath-fluid-particles/blob/main/docs/python-notes.md).

## Example

This example calculates the settling velocity of a sand grain in water.
The inputs are in SI units.

```python
import pyrmathfluidparticles as fp

diameter = 1e-4  # m
rho_particle = 2650.0  # kg/m^3
rho_fluid = 1000.0  # kg/m^3
mu = 1e-3  # dynamic viscosity, Pa s
g = 9.81  # m/s^2

velocity = fp.settling_velocity(
    fp.DragLaw.SCHILLER_NAUMANN, 1.0, diameter, rho_particle, rho_fluid, mu, g
)
print(f"Settling velocity: {velocity:.6g} m/s")

try:
    fp.stokes_drag_coefficient(2.0)
except fp.OutOfRangeError as error:
    print(f"{error.name}: {error.reason}")
```

Output:

```text
Settling velocity: 0.00796964 m/s
re: above the upper end of the stated range of the correlation
```

## What you can calculate

Each function also has an `_f32` form, for example `archimedes_number_f32`.
The package has no fixed units. Use one consistent set of units in each call.
The [Python document](https://github.com/ricemath/ricemath-fluid-particles/blob/main/docs/python.md) gives the full API.

Dimensionless numbers:

- `particle_reynolds_number`: Reynolds number of a particle.
- `packed_bed_reynolds_number`: Reynolds number of a packed bed.
- `archimedes_number`: Archimedes number.

Drag coefficient of a sphere:

- `stokes_drag_coefficient`: Stokes law.
- `oseen_drag_coefficient`: Oseen law.
- `schiller_naumann_drag_coefficient`: Schiller-Naumann.
- `clift_gauvin_drag_coefficient`: Clift-Gauvin.
- `haider_levenspiel_drag_coefficient`: Haider-Levenspiel.
- `morrison_drag_coefficient`: Morrison.
- `cheng_drag_coefficient`: Cheng.
- `khan_richardson_drag_coefficient`: Khan-Richardson.
- `swamee_ojha_drag_coefficient`: Swamee-Ojha.
- `rouse_drag_coefficient`: Rouse.

Drag coefficient of a non-spherical particle, and selection of a law:

- `haider_levenspiel_shape_drag_coefficient`: Haider-Levenspiel with sphericity.
- `ganser_drag_coefficient`: Ganser with sphericity.
- `drag_coefficient`: coefficient for a `DragLaw`.
- `drag_law`, `drag_law_f32`: make a drag function from a `DragLaw`.

Settling:

- `settling_velocity`: terminal velocity for a `DragLaw`.
- `terminal_velocity`: terminal velocity with your drag function.
- `terminal_reynolds_number`: terminal Reynolds number with your drag function.
- `stokes_terminal_velocity`: terminal velocity with Stokes drag.
- `stokes_relaxation_time`: relaxation time with Stokes drag.
- `stokes_transient_velocity`: velocity after a given time.
- `stokes_transient_distance`: distance after a given time.

Hindered settling and bed expansion:

- `richardson_zaki_exponent`: Richardson-Zaki exponent.
- `garside_al_dibouni_exponent`: Garside-Al-Dibouni exponent.
- `rowe_exponent`: Rowe exponent.
- `hindered_settling_velocity`: velocity of a suspension.
- `expanded_bed_voidage`: voidage of an expanded bed.

Packed beds:

- `ergun_pressure_gradient`: Ergun pressure gradient.
- `kta_pressure_gradient`: KTA pressure gradient.
- `kozeny_carman_pressure_gradient`: Kozeny-Carman pressure gradient.
- `ergun_superficial_velocity`: velocity from an Ergun pressure gradient.

Minimum fluidization Reynolds number:

- `ergun_minimum_fluidization_reynolds`: from the Ergun balance.
- `wen_yu_minimum_fluidization_reynolds`: Wen-Yu.
- `chitester_minimum_fluidization_reynolds`: Chitester.
- `grace_minimum_fluidization_reynolds`: Grace.

## Errors and number types

All native errors are subclasses of `FluidParticlesError`:

- `InvalidInputError` (also a `ValueError`): an input is outside its domain.
- `OutOfRangeError` (also a `ValueError`): an input is outside the range of the correlation.
- `NoValueError` (also an `ArithmeticError`): no finite result exists.
- `NoConvergenceError` (also an `ArithmeticError`): the solver did not converge.

Each of these errors has the attributes `status`, `kind`, `status_name`, `position`, `name` and `reason`.
`LibraryNotFoundError` (an `OSError`) tells you that the shared library cannot be loaded.

The functions accept `float` and `int` inputs.
They also accept other numbers that convert to `float`, for example `Fraction`.
They return a Python `float`.
A name without a suffix calculates in f64.
An `_f32` name rounds the inputs to f32 and calculates in f32.

## Accuracy

The [validation report](https://github.com/ricemath/ricemath-fluid-particles/blob/main/docs/validation-report.json) covers 36 functions in f64 and f32.
It checks 4322 reference cases, and 1196 of them are error cases.
The largest error is 39.34 in units of `eps * scale` (`khan_richardson_drag_coefficient`, f64).
Some coefficients come from commonly quoted forms and are not yet checked against their papers.

## Rust core

The package calls the Rust crate [`ricemath-fluid-particles`](https://crates.io/crates/ricemath-fluid-particles).
The wheel holds a compiled module and the C library of this crate in `pyrmathfluidparticles/_lib/`.
If the compiled module cannot be imported, the package uses the C library through `ctypes`.
In that case, set `RICEMATH_FLUID_PARTICLES_LIB=<path>` to load another build of the library.

## Licence

`MIT OR Apache-2.0`
