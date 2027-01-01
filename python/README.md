# pyrmathfluidparticles

**Languages:** [Rust](https://github.com/ricemath/ricemath-fluid-particles/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fluid-particles/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fluid-particles/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-fluid-particles/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-fluid-particles/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-fluid-particles/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-fluid-particles/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-fluid-particles/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-fluid-particles/blob/main/docs/ada.md) | [COBOL](https://github.com/ricemath/ricemath-fluid-particles/blob/main/cobol/README.md) | [Kotlin](https://github.com/ricemath/ricemath-fluid-particles/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-fluid-particles/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-fluid-particles/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-fluid-particles/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-fluid-particles/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-fluid-particles/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-fluid-particles/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-fluid-particles/blob/main/vb/README.md)

This library calculates how small particles move through a fluid. A fluid is a gas or a liquid. For example, you can ask how fast a grain of sand sinks in a river. You can also ask how much pressure you lose when water flows through a tube that is full of gravel. Engineers, scientists and students use it to size filters, settling tanks and fluidized beds. You give it sizes, densities and fluid properties in SI units (metres, kilograms, seconds). It gives you a number back, or an error that says what is wrong with your input. It never guesses outside the range where a published method is valid.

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

| Platform | Package | State |
| --- | --- | --- |
| Linux, macOS and Windows (CPython 3.11 or later) | wheel | on PyPI |
| Other platforms with Rust (for example FreeBSD, riscv64 or ppc64le) | source package | not on PyPI yet |
| Free-threaded Python 3.14t | wheel without abi3 | built for release tags that end with .0.0; not on PyPI yet |

Use this line to import the package:

```python
import pyrmathfluidparticles as fp
```

For more, read the [install guide](https://github.com/ricemath/ricemath-fluid-particles/blob/main/docs/python-install.md), the [wheel notes](https://github.com/ricemath/ricemath-fluid-particles/blob/main/docs/python-wheels.md) and the [Python notes](https://github.com/ricemath/ricemath-fluid-particles/blob/main/docs/python-notes.md).

## Quick start

This program calculates the settling velocity of a sand grain in water.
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
```

Output:

```text
Settling velocity: 0.00796964 m/s
```

This program shows an error.
The Reynolds number 2.0 is above the range of the Stokes law, so the call raises an exception.

```python
import pyrmathfluidparticles as fp

try:
    fp.stokes_drag_coefficient(2.0)
except fp.OutOfRangeError as error:
    print(f"{error.name}: {error.reason}")
```

Output:

```text
re: above the upper end of the stated range of the correlation
```

## Functions

The package has no fixed units. Use one consistent set of units in each call.
The [Python document](https://github.com/ricemath/ricemath-fluid-particles/blob/main/docs/python.md) gives more detail about the package.
Each function has an `_f32` form, for example `archimedes_number_f32`.
The table below is the index. Each name links to its section.

| Function | What it does |
| --- | --- |
| [`particle_reynolds_number`](#particle_reynolds_number) | Tells you if the flow around a moving particle is smooth or turbulent. |
| [`packed_bed_reynolds_number`](#packed_bed_reynolds_number) | Tells you if the flow between the grains of a packed bed is smooth or turbulent. |
| [`archimedes_number`](#archimedes_number) | Tells you how strongly gravity drives a particle through a fluid, compared with the drag of the fluid. |
| [`stokes_drag_coefficient`](#stokes_drag_coefficient) | Gives the drag on a sphere when the flow is very slow and smooth. |
| [`oseen_drag_coefficient`](#oseen_drag_coefficient) | Gives the drag on a sphere for slow flow, a little more exact than the Stokes value. |
| [`schiller_naumann_drag_coefficient`](#schiller_naumann_drag_coefficient) | Gives the drag on a sphere for flow from slow up to fast but not yet chaotic. |
| [`clift_gauvin_drag_coefficient`](#clift_gauvin_drag_coefficient) | Gives the drag on a sphere over a very wide range of flow speed. |
| [`haider_levenspiel_drag_coefficient`](#haider_levenspiel_drag_coefficient) | Gives the drag on a sphere with the sphere form of the Haider and Levenspiel fit. |
| [`morrison_drag_coefficient`](#morrison_drag_coefficient) | Gives the drag on a sphere for the widest range of the sphere fits of this library. |
| [`cheng_drag_coefficient`](#cheng_drag_coefficient) | Gives the drag on a sphere with a short formula by Cheng. |
| [`khan_richardson_drag_coefficient`](#khan_richardson_drag_coefficient) | Gives the drag on a sphere with a short formula by Khan and Richardson. |
| [`swamee_ojha_drag_coefficient`](#swamee_ojha_drag_coefficient) | Gives the drag on a sphere with a short formula by Swamee and Ojha. |
| [`rouse_drag_coefficient`](#rouse_drag_coefficient) | Gives the drag on a sphere with the simple formula that Rouse proposed. |
| [`haider_levenspiel_shape_drag_coefficient`](#haider_levenspiel_shape_drag_coefficient) | Gives the drag on a grain that is not round, when you know its sphericity. |
| [`ganser_drag_coefficient`](#ganser_drag_coefficient) | Gives the drag on a grain of about equal size in all directions (such as a cube or a rounded stone), when you know its sphericity. |
| [`ergun_minimum_fluidization_reynolds`](#ergun_minimum_fluidization_reynolds) | Tells you at which flow the bed starts to float, when you know the grain shape and the bed voidage. |
| [`wen_yu_minimum_fluidization_reynolds`](#wen_yu_minimum_fluidization_reynolds) | Tells you at which flow the bed starts to float, with the fit of Wen and Yu. |
| [`chitester_minimum_fluidization_reynolds`](#chitester_minimum_fluidization_reynolds) | Tells you at which flow the bed starts to float, with the fit of Chitester and others. |
| [`grace_minimum_fluidization_reynolds`](#grace_minimum_fluidization_reynolds) | Tells you at which flow the bed starts to float, with the fit of Grace. |
| [`richardson_zaki_exponent`](#richardson_zaki_exponent) | Gives the exponent that tells how strongly a crowd of particles slows the settling. |
| [`garside_al_dibouni_exponent`](#garside_al_dibouni_exponent) | Gives the exponent for the slowdown of a crowd of particles, with the method of Garside and Al-Dibouni. |
| [`rowe_exponent`](#rowe_exponent) | Gives the exponent for the slowdown of a crowd of particles, with the method of Rowe. |
| [`di_felice_wall_factor`](#di_felice_wall_factor) | Gives the wall factor for a sphere that settles in a tube, with the method of Di Felice. |
| [`dimensionless_diameter`](#dimensionless_diameter) | Gives the dimensionless diameter of a particle that settles in a fluid. |
| [`dimensionless_velocity`](#dimensionless_velocity) | Gives the dimensionless velocity of a particle that settles in a fluid. |
| [`ferguson_church_dimensionless_velocity`](#ferguson_church_dimensionless_velocity) | Gives the dimensionless settling velocity, with the method of Ferguson and Church. |
| [`francis_wall_factor`](#francis_wall_factor) | Gives the wall factor for a sphere that settles in a tube, with the method of Francis. |
| [`haberman_sayre_wall_factor`](#haberman_sayre_wall_factor) | Gives the wall factor for a sphere that settles in a tube, with the method of Haberman and Sayre. |
| [`hadamard_rybczynski_drag_coefficient`](#hadamard_rybczynski_drag_coefficient) | Gives the drag coefficient of a fluid sphere (a drop or a bubble) at low flow, with the method of Hadamard and Rybczynski. |
| [`hadamard_rybczynski_factor`](#hadamard_rybczynski_factor) | Gives the factor by which a fluid sphere is faster than a solid sphere at low flow, with the method of Hadamard and Rybczynski. |
| [`hadamard_rybczynski_terminal_velocity`](#hadamard_rybczynski_terminal_velocity) | Gives the settling velocity of a fluid sphere (a drop or a bubble) at low flow, with the method of Hadamard and Rybczynski. |
| [`holzer_sommerfeld_drag_coefficient`](#holzer_sommerfeld_drag_coefficient) | Gives the drag coefficient of a non-round particle, with the method of Holzer and Sommerfeld. |
| [`munroe_wall_factor`](#munroe_wall_factor) | Gives the wall factor for a sphere that settles in a tube, with the method of Munroe. |
| [`stokes_number`](#stokes_number) | Gives the Stokes number of a particle in a flow. |
| [`tran_cong_drag_coefficient`](#tran_cong_drag_coefficient) | Gives the drag coefficient of a bubble or a non-round particle, with the method of Tran-Cong. |
| [`hindered_settling_velocity`](#hindered_settling_velocity) | Tells you how fast a particle settles in a crowd, when you know how fast it settles alone. |
| [`expanded_bed_voidage`](#expanded_bed_voidage) | Tells you how open a bed of particles becomes when fluid flows up through it at a given speed. |
| [`ergun_pressure_gradient`](#ergun_pressure_gradient) | Tells you how much pressure you lose for each metre of a packed bed. |
| [`kta_pressure_gradient`](#kta_pressure_gradient) | Tells you the pressure loss for each metre of a packed bed, with the KTA rule. |
| [`kozeny_carman_pressure_gradient`](#kozeny_carman_pressure_gradient) | Tells you the pressure loss for each metre of a packed bed when the flow is slow. |
| [`ergun_superficial_velocity`](#ergun_superficial_velocity) | Tells you how fast the fluid can flow through a packed bed for a pressure loss that you allow. |
| [`stokes_relaxation_time`](#stokes_relaxation_time) | Tells you how long a particle needs to adjust to a new fluid speed. |
| [`stokes_transient_velocity`](#stokes_transient_velocity) | Tells you how fast a particle moves some time after it starts to fall or to slow down. |
| [`stokes_transient_distance`](#stokes_transient_distance) | Tells you how far a particle has moved some time after it starts to fall or to slow down. |
| [`stokes_terminal_velocity`](#stokes_terminal_velocity) | Tells you how fast a small particle falls in a thick fluid. |
| [`drag_coefficient`](#drag_coefficient) | Gives the drag coefficient with the law that you choose. |
| [`settling_velocity`](#settling_velocity) | Tells you how fast a particle falls at a steady speed, with the drag law that you choose. |
| [`terminal_reynolds_number`](#terminal_reynolds_number) | Finds the Reynolds number of a particle that falls at its steady speed. |
| [`terminal_velocity`](#terminal_velocity) | Tells you how fast a particle falls at a steady speed in a fluid, with the drag law that you give. |
| [`power_law_particle_reynolds_number`](#power_law_particle_reynolds_number) | Finds the Reynolds number of a particle in a power-law fluid. |
| [`power_law_drag_coefficient_amu`](#power_law_drag_coefficient_amu) | Gives the drag coefficient of a sphere in a power-law fluid, with the AMU fit. |
| [`power_law_drag_coefficient_kmy`](#power_law_drag_coefficient_kmy) | Gives the drag coefficient of a sphere in a power-law fluid, with the KMY fit. |
| [`power_law_terminal_velocity_amu`](#power_law_terminal_velocity_amu) | Tells you how fast a sphere falls in a power-law fluid, with the AMU drag fit. |
| [`power_law_terminal_velocity_kmy`](#power_law_terminal_velocity_kmy) | Tells you how fast a sphere falls in a power-law fluid, with the KMY drag fit. |
| [`gravity_yield_number`](#gravity_yield_number) | Compares the yield stress of a fluid with the weight of a particle in it. |
| [`eotvos_number`](#eotvos_number) | Compares the weight of a bubble or drop with its surface tension. |
| [`morton_number`](#morton_number) | Combines the fluid properties that set the shape of a bubble or drop. |
| [`mendelson_bubble_velocity`](#mendelson_bubble_velocity) | Tells you how fast a large bubble rises, with the wave rule of Mendelson. |
| [`davies_taylor_bubble_velocity`](#davies_taylor_bubble_velocity) | Tells you how fast a spherical-cap bubble rises, with the rule of Davies and Taylor. |
| [`bubble_drag_coefficient_tomiyama_clean`](#bubble_drag_coefficient_tomiyama_clean) | Gives the drag coefficient of a bubble in a clean fluid, with the model of Tomiyama. |
| [`bubble_drag_coefficient_tomiyama_contaminated`](#bubble_drag_coefficient_tomiyama_contaminated) | Gives the drag coefficient of a bubble in a fluid with some dirt, with the model of Tomiyama. |
| [`distorted_drag_coefficient_ishii_zuber`](#distorted_drag_coefficient_ishii_zuber) | Gives the drag coefficient of a bubble with a distorted shape, with the model of Ishii and Zuber. |
| [`grace_terminal_velocity`](#grace_terminal_velocity) | Tells you how fast a bubble or drop rises or falls, with the method of Grace. |
| [`random_bed_voidage_jeschar`](#random_bed_voidage_jeschar) | Tells you how open a random bed of equal spheres is in a tube, with the fit of Jeschar. |
| [`random_bed_voidage_dixon`](#random_bed_voidage_dixon) | Tells you how open a random bed of equal spheres is in a tube, with the fit of Dixon. |
| [`drag_law`](#drag_law) | Makes a drag function from a `DragLaw`. |

### `DragLaw`

`DragLaw` is an `IntEnum`. Each member is one drag law.
Use it with `drag_coefficient`, `settling_velocity` and `drag_law`.
The members `HAIDER_LEVENSPIEL_SHAPE` and `GANSER` use the sphericity of the particle. The other members ignore it.

| Member | Law |
| --- | --- |
| `STOKES` | Stokes |
| `OSEEN` | Oseen |
| `SCHILLER_NAUMANN` | Schiller Naumann |
| `CLIFT_GAUVIN` | Clift Gauvin |
| `HAIDER_LEVENSPIEL` | Haider Levenspiel |
| `MORRISON` | Morrison |
| `CHENG` | Cheng |
| `KHAN_RICHARDSON` | Khan Richardson |
| `SWAMEE_OJHA` | Swamee Ojha |
| `ROUSE` | Rouse |
| `HAIDER_LEVENSPIEL_SHAPE` | Haider Levenspiel Shape |
| `GANSER` | Ganser |

### `particle_reynolds_number`

**In plain words:** Tells you if the flow around a moving particle is smooth or turbulent. You need it before you pick a drag law.

- **Call:**

  ```python
  particle_reynolds_number(
      velocity: float,
      diameter: float,
      rho_fluid: float,
      mu: float
  ) -> float
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `velocity` | `float` | m/s | Speed of the particle against the fluid | It must be finite. |
  | `diameter` | `float` | m | Particle diameter | It must be more than 0. |
  | `rho_fluid` | `float` | kg/m^3 | Fluid density | It must be more than 0. |
  | `mu` | `float` | Pa s | Fluid viscosity | It must be more than 0. |

- **Result:** `float`. The Reynolds number `Re` (no unit).
- **Errors:**
  - An input is not finite, or a positive input is 0 or less (`InvalidInputError`, a `ValueError`).
  - The result is too large for the number type (`NoValueError`, a `ArithmeticError`).
- **Also:** `particle_reynolds_number_f32` has the same inputs. It rounds them to f32 and calculates in f32.
- **Example:**

  ```python
  import pyrmathfluidparticles as fp

  result = fp.particle_reynolds_number(
      velocity=0.01,
      diameter=0.0001,
      rho_fluid=1000.0,
      mu=0.001,
  )
  print(f"{result:.6g}")
  ```

  Output:

  ```text
  1
  ```

- **Method:** It multiplies density, speed and diameter, and divides by the viscosity.

### `packed_bed_reynolds_number`

**In plain words:** Tells you if the flow between the grains of a packed bed is smooth or turbulent. Use it for a bed of particles, not for one particle.

- **Call:**

  ```python
  packed_bed_reynolds_number(
      velocity: float,
      diameter: float,
      rho_fluid: float,
      mu: float,
      voidage: float
  ) -> float
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `velocity` | `float` | m/s | Speed of the fluid if the bed were empty | It must be finite. |
  | `diameter` | `float` | m | Grain diameter | It must be more than 0. |
  | `rho_fluid` | `float` | kg/m^3 | Fluid density | It must be more than 0. |
  | `mu` | `float` | Pa s | Fluid viscosity | It must be more than 0. |
  | `voidage` | `float` | none | The part of the bed volume that is empty | It must be more than 0 and less than 1. |

- **Result:** `float`. The bed Reynolds number `Re'` (no unit).
- **Errors:**
  - An input is not finite, or a positive input is 0 or less (`InvalidInputError`, a `ValueError`).
  - `voidage` is 0 or less, or 1 or more (`InvalidInputError`, a `ValueError`).
  - The result is too large for the number type (`NoValueError`, a `ArithmeticError`).
- **Also:** `packed_bed_reynolds_number_f32` has the same inputs. It rounds them to f32 and calculates in f32.
- **Example:**

  ```python
  import pyrmathfluidparticles as fp

  result = fp.packed_bed_reynolds_number(
      velocity=0.01,
      diameter=0.0001,
      rho_fluid=1000.0,
      mu=0.001,
      voidage=0.4,
  )
  print(f"{result:.6g}")
  ```

  Output:

  ```text
  1.66667
  ```

- **Method:** It takes the particle Reynolds number and divides it by one minus the voidage.

### `archimedes_number`

**In plain words:** Tells you how strongly gravity drives a particle through a fluid, compared with the drag of the fluid. You need it to find the terminal speed.

- **Call:**

  ```python
  archimedes_number(
      diameter: float,
      rho_particle: float,
      rho_fluid: float,
      mu: float,
      g: float
  ) -> float
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `diameter` | `float` | m | Particle diameter | It must be more than 0. |
  | `rho_particle` | `float` | kg/m^3 | Particle density | It must be more than 0. |
  | `rho_fluid` | `float` | kg/m^3 | Fluid density | It must be more than 0. |
  | `mu` | `float` | Pa s | Fluid viscosity | It must be more than 0. |
  | `g` | `float` | m/s^2 | Gravity | It must be more than 0. |

- **Result:** `float`. The Archimedes number `Ar` (no unit).
- **Errors:**
  - An input is not finite, or is 0 or less (`InvalidInputError`, a `ValueError`).
  - The result is too large for the number type (`NoValueError`, a `ArithmeticError`).
- **Also:** `archimedes_number_f32` has the same inputs. It rounds them to f32 and calculates in f32.
- **Example:**

  ```python
  import pyrmathfluidparticles as fp

  result = fp.archimedes_number(
      diameter=0.0001,
      rho_particle=2650.0,
      rho_fluid=1000.0,
      mu=0.001,
      g=9.81,
  )
  print(f"{result:.6g}")
  ```

  Output:

  ```text
  16.1865
  ```

- **Method:** It combines the density difference, gravity, diameter and viscosity in one number.

### `stokes_drag_coefficient`

**In plain words:** Gives the drag on a sphere when the flow is very slow and smooth. Use it for tiny particles in a thick fluid.

- **Call:**

  ```python
  stokes_drag_coefficient(
      re: float
  ) -> float
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `re` | `float` | none | The particle Reynolds number | It must be finite, more than 0, and at most 1. |

- **Result:** `float`. The drag coefficient `Cd` (no unit).
- **Errors:**
  - `re` is not finite, or is 0 or less (`InvalidInputError`, a `ValueError`).
  - `re` is above 1 (`OutOfRangeError`, a `ValueError`). The crate does not go outside the range of the method.
  - The result is too large for the number type (`NoValueError`, a `ArithmeticError`).
- **Also:** `stokes_drag_coefficient_f32` has the same inputs. It rounds them to f32 and calculates in f32.
- **Example:**

  ```python
  import pyrmathfluidparticles as fp

  result = fp.stokes_drag_coefficient(re=0.1)
  print(f"{result:.6g}")
  ```

  Output:

  ```text
  240
  ```

- **Method:** It divides 24 by the Reynolds number.

### `oseen_drag_coefficient`

**In plain words:** Gives the drag on a sphere for slow flow, a little more exact than the Stokes value.

- **Call:**

  ```python
  oseen_drag_coefficient(
      re: float
  ) -> float
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `re` | `float` | none | The particle Reynolds number | It must be finite, more than 0, and at most 5. |

- **Result:** `float`. The drag coefficient `Cd` (no unit).
- **Errors:**
  - `re` is not finite, or is 0 or less (`InvalidInputError`, a `ValueError`).
  - `re` is above 5 (`OutOfRangeError`, a `ValueError`). The crate does not go outside the range of the method.
  - The result is too large for the number type (`NoValueError`, a `ArithmeticError`).
- **Also:** `oseen_drag_coefficient_f32` has the same inputs. It rounds them to f32 and calculates in f32.
- **Example:**

  ```python
  import pyrmathfluidparticles as fp

  result = fp.oseen_drag_coefficient(re=0.1)
  print(f"{result:.6g}")
  ```

  Output:

  ```text
  244.5
  ```

- **Method:** It is the Stokes value with one correction term.

### `schiller_naumann_drag_coefficient`

**In plain words:** Gives the drag on a sphere for flow from slow up to fast but not yet chaotic. It is a good default for many sand and droplet jobs.

- **Call:**

  ```python
  schiller_naumann_drag_coefficient(
      re: float
  ) -> float
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `re` | `float` | none | The particle Reynolds number | It must be finite, more than 0, and at most 1000. |

- **Result:** `float`. The drag coefficient `Cd` (no unit).
- **Errors:**
  - `re` is not finite, or is 0 or less (`InvalidInputError`, a `ValueError`).
  - `re` is above 1000 (`OutOfRangeError`, a `ValueError`). The crate does not go outside the range of the method.
  - The result is too large for the number type (`NoValueError`, a `ArithmeticError`).
- **Also:** `schiller_naumann_drag_coefficient_f32` has the same inputs. It rounds them to f32 and calculates in f32.
- **Example:**

  ```python
  import pyrmathfluidparticles as fp

  result = fp.schiller_naumann_drag_coefficient(re=10.0)
  print(f"{result:.6g}")
  ```

  Output:

  ```text
  4.15107
  ```

- **Method:** It is the Stokes value with a correction for faster flow.

### `clift_gauvin_drag_coefficient`

**In plain words:** Gives the drag on a sphere over a very wide range of flow speed. Use it when the flow can be fast.

- **Call:**

  ```python
  clift_gauvin_drag_coefficient(
      re: float
  ) -> float
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `re` | `float` | none | The particle Reynolds number | It must be finite, more than 0, and at most 3e5. |

- **Result:** `float`. The drag coefficient `Cd` (no unit).
- **Errors:**
  - `re` is not finite, or is 0 or less (`InvalidInputError`, a `ValueError`).
  - `re` is above 3e5 (`OutOfRangeError`, a `ValueError`). The crate does not go outside the range of the method.
  - The result is too large for the number type (`NoValueError`, a `ArithmeticError`).
- **Also:** `clift_gauvin_drag_coefficient_f32` has the same inputs. It rounds them to f32 and calculates in f32.
- **Example:**

  ```python
  import pyrmathfluidparticles as fp

  result = fp.clift_gauvin_drag_coefficient(re=10.0)
  print(f"{result:.6g}")
  ```

  Output:

  ```text
  4.13474
  ```

- **Method:** It uses a published curve fit of measured data.

### `haider_levenspiel_drag_coefficient`

**In plain words:** Gives the drag on a sphere with the sphere form of the Haider and Levenspiel fit.

- **Call:**

  ```python
  haider_levenspiel_drag_coefficient(
      re: float
  ) -> float
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `re` | `float` | none | The particle Reynolds number | It must be finite, more than 0, and at most 2.6e5. |

- **Result:** `float`. The drag coefficient `Cd` (no unit).
- **Errors:**
  - `re` is not finite, or is 0 or less (`InvalidInputError`, a `ValueError`).
  - `re` is above 2.6e5 (`OutOfRangeError`, a `ValueError`). The crate does not go outside the range of the method.
  - The result is too large for the number type (`NoValueError`, a `ArithmeticError`).
- **Also:** `haider_levenspiel_drag_coefficient_f32` has the same inputs. It rounds them to f32 and calculates in f32.
- **Example:**

  ```python
  import pyrmathfluidparticles as fp

  result = fp.haider_levenspiel_drag_coefficient(re=10.0)
  print(f"{result:.6g}")
  ```

  Output:

  ```text
  4.31853
  ```

- **Method:** It uses a published curve fit of measured data.

### `morrison_drag_coefficient`

**In plain words:** Gives the drag on a sphere for the widest range of the sphere fits of this library.

- **Call:**

  ```python
  morrison_drag_coefficient(
      re: float
  ) -> float
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `re` | `float` | none | The particle Reynolds number | It must be finite, more than 0, and at most 1e6. |

- **Result:** `float`. The drag coefficient `Cd` (no unit).
- **Errors:**
  - `re` is not finite, or is 0 or less (`InvalidInputError`, a `ValueError`).
  - `re` is above 1e6 (`OutOfRangeError`, a `ValueError`). The crate does not go outside the range of the method.
  - The result is too large for the number type (`NoValueError`, a `ArithmeticError`).
- **Also:** `morrison_drag_coefficient_f32` has the same inputs. It rounds them to f32 and calculates in f32.
- **Example:**

  ```python
  import pyrmathfluidparticles as fp

  result = fp.morrison_drag_coefficient(re=10.0)
  print(f"{result:.6g}")
  ```

  Output:

  ```text
  3.96758
  ```

- **Method:** It uses a published curve fit of measured data.

### `cheng_drag_coefficient`

**In plain words:** Gives the drag on a sphere with a short formula by Cheng. Use it when you want a simple explicit formula.

- **Call:**

  ```python
  cheng_drag_coefficient(
      re: float
  ) -> float
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `re` | `float` | none | The particle Reynolds number | It must be finite, more than 0, and at most 2e5. |

- **Result:** `float`. The drag coefficient `Cd` (no unit).
- **Errors:**
  - `re` is not finite, or is 0 or less (`InvalidInputError`, a `ValueError`).
  - `re` is above 2e5 (`OutOfRangeError`, a `ValueError`). The crate does not go outside the range of the method.
  - The result is too large for the number type (`NoValueError`, a `ArithmeticError`).
- **Also:** `cheng_drag_coefficient_f32` has the same inputs. It rounds them to f32 and calculates in f32.
- **Example:**

  ```python
  import pyrmathfluidparticles as fp

  result = fp.cheng_drag_coefficient(re=10.0)
  print(f"{result:.6g}")
  ```

  Output:

  ```text
  4.25548
  ```

- **Method:** It adds two simple terms that follow the Reynolds number.

### `khan_richardson_drag_coefficient`

**In plain words:** Gives the drag on a sphere with a short formula by Khan and Richardson.

- **Call:**

  ```python
  khan_richardson_drag_coefficient(
      re: float
  ) -> float
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `re` | `float` | none | The particle Reynolds number | It must be finite, more than 0, and at most 1e5. |

- **Result:** `float`. The drag coefficient `Cd` (no unit).
- **Errors:**
  - `re` is not finite, or is 0 or less (`InvalidInputError`, a `ValueError`).
  - `re` is above 1e5 (`OutOfRangeError`, a `ValueError`). The crate does not go outside the range of the method.
  - The result is too large for the number type (`NoValueError`, a `ArithmeticError`).
- **Also:** `khan_richardson_drag_coefficient_f32` has the same inputs. It rounds them to f32 and calculates in f32.
- **Example:**

  ```python
  import pyrmathfluidparticles as fp

  result = fp.khan_richardson_drag_coefficient(re=10.0)
  print(f"{result:.6g}")
  ```

  Output:

  ```text
  4.16966
  ```

- **Method:** It uses a published explicit curve fit.

### `swamee_ojha_drag_coefficient`

**In plain words:** Gives the drag on a sphere with a short formula by Swamee and Ojha.

- **Call:**

  ```python
  swamee_ojha_drag_coefficient(
      re: float
  ) -> float
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `re` | `float` | none | The particle Reynolds number | It must be finite, more than 0, and at most 1.5e5. |

- **Result:** `float`. The drag coefficient `Cd` (no unit).
- **Errors:**
  - `re` is not finite, or is 0 or less (`InvalidInputError`, a `ValueError`).
  - `re` is above 1.5e5 (`OutOfRangeError`, a `ValueError`). The crate does not go outside the range of the method.
  - The result is too large for the number type (`NoValueError`, a `ArithmeticError`).
- **Also:** `swamee_ojha_drag_coefficient_f32` has the same inputs. It rounds them to f32 and calculates in f32.
- **Example:**

  ```python
  import pyrmathfluidparticles as fp

  result = fp.swamee_ojha_drag_coefficient(re=10.0)
  print(f"{result:.6g}")
  ```

  Output:

  ```text
  4.32097
  ```

- **Method:** It uses a published explicit curve fit.

### `rouse_drag_coefficient`

**In plain words:** Gives the drag on a sphere with the simple formula that Rouse proposed.

- **Call:**

  ```python
  rouse_drag_coefficient(
      re: float
  ) -> float
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `re` | `float` | none | The particle Reynolds number | It must be finite, more than 0, and at most 2e5. |

- **Result:** `float`. The drag coefficient `Cd` (no unit).
- **Errors:**
  - `re` is not finite, or is 0 or less (`InvalidInputError`, a `ValueError`).
  - `re` is above 2e5 (`OutOfRangeError`, a `ValueError`). The crate does not go outside the range of the method.
  - The result is too large for the number type (`NoValueError`, a `ArithmeticError`).
- **Also:** `rouse_drag_coefficient_f32` has the same inputs. It rounds them to f32 and calculates in f32.
- **Example:**

  ```python
  import pyrmathfluidparticles as fp

  result = fp.rouse_drag_coefficient(re=10.0)
  print(f"{result:.6g}")
  ```

  Output:

  ```text
  3.68868
  ```

- **Method:** It uses a published explicit curve fit.

### `haider_levenspiel_shape_drag_coefficient`

**In plain words:** Gives the drag on a grain that is not round, when you know its sphericity.

- **Call:**

  ```python
  haider_levenspiel_shape_drag_coefficient(
      re: float,
      sphericity: float
  ) -> float
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `re` | `float` | none | The particle Reynolds number | It must be finite, more than 0, and at most 2.6e5. |
  | `sphericity` | `float` | none | How close the particle is to a sphere | 1 is a sphere. It must be at least 0.026 and at most 1. |

- **Result:** `float`. The drag coefficient `Cd` (no unit).
- **Errors:**
  - `re` or `sphericity` is not finite, or is 0 or less, or `sphericity` is above 1 (`InvalidInputError`, a `ValueError`).
  - `re` is above 2.6e5 (`OutOfRangeError`, a `ValueError`).
  - `sphericity` is below 0.026 (`OutOfRangeError`, a `ValueError`).
  - The result is too large for the number type (`NoValueError`, a `ArithmeticError`).
- **Also:** `haider_levenspiel_shape_drag_coefficient_f32` has the same inputs. It rounds them to f32 and calculates in f32.
- **Example:**

  ```python
  import pyrmathfluidparticles as fp

  result = fp.haider_levenspiel_shape_drag_coefficient(re=10.0, sphericity=0.8)
  print(f"{result:.6g}")
  ```

  Output:

  ```text
  4.77352
  ```

- **Method:** It uses a published curve fit that has the sphericity as a parameter.

### `ganser_drag_coefficient`

**In plain words:** Gives the drag on a grain of about equal size in all directions (such as a cube or a rounded stone), when you know its sphericity.

- **Call:**

  ```python
  ganser_drag_coefficient(
      re: float,
      sphericity: float
  ) -> float
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `re` | `float` | none | The particle Reynolds number | It must be finite, more than 0, and at most 1e5. |
  | `sphericity` | `float` | none | How close the particle is to a sphere | 1 is a sphere. It must be at least 0.1 and at most 1. |

- **Result:** `float`. The drag coefficient `Cd` (no unit).
- **Errors:**
  - `re` or `sphericity` is not finite, or is 0 or less, or `sphericity` is above 1 (`InvalidInputError`, a `ValueError`).
  - `re` is above 1e5 (`OutOfRangeError`, a `ValueError`).
  - `sphericity` is below 0.1 (`OutOfRangeError`, a `ValueError`).
  - The result is too large for the number type (`NoValueError`, a `ArithmeticError`).
- **Also:** `ganser_drag_coefficient_f32` has the same inputs. It rounds them to f32 and calculates in f32.
- **Example:**

  ```python
  import pyrmathfluidparticles as fp

  result = fp.ganser_drag_coefficient(re=10.0, sphericity=0.8)
  print(f"{result:.6g}")
  ```

  Output:

  ```text
  5.16155
  ```

- **Method:** It uses a published curve fit for isometric particles.

### `ergun_minimum_fluidization_reynolds`

**In plain words:** Tells you at which flow the bed starts to float, when you know the grain shape and the bed voidage.

- **Call:**

  ```python
  ergun_minimum_fluidization_reynolds(
      ar: float,
      voidage: float,
      sphericity: float
  ) -> float
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `ar` | `float` | none | The Archimedes number | It must be finite and 0 or more. |
  | `voidage` | `float` | none | The empty part of the bed at that point | It must be more than 0 and less than 1. |
  | `sphericity` | `float` | none | How close the grain is to a sphere | It must be more than 0 and at most 1. |

- **Result:** `float`. The Reynolds number at minimum fluidization (no unit).
- **Errors:**
  - An input is not finite or is out of its limits (`InvalidInputError`, a `ValueError`).
- **Also:** `ergun_minimum_fluidization_reynolds_f32` has the same inputs. It rounds them to f32 and calculates in f32.
- **Example:**

  ```python
  import pyrmathfluidparticles as fp

  result = fp.ergun_minimum_fluidization_reynolds(
      ar=1000.0,
      voidage=0.4,
      sphericity=0.8,
  )
  print(f"{result:.6g}")
  ```

  Output:

  ```text
  0.451934
  ```

- **Method:** It solves the Ergun balance between the weight of the bed and the pressure drop.

### `wen_yu_minimum_fluidization_reynolds`

**In plain words:** Tells you at which flow the bed starts to float, with the fit of Wen and Yu. You only need the Archimedes number.

- **Call:**

  ```python
  wen_yu_minimum_fluidization_reynolds(
      ar: float
  ) -> float
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `ar` | `float` | none | The Archimedes number | It must be finite and 0 or more. |

- **Result:** `float`. The Reynolds number at minimum fluidization (no unit).
- **Errors:**
  - `ar` is not finite or is negative (`InvalidInputError`, a `ValueError`).
- **Also:** `wen_yu_minimum_fluidization_reynolds_f32` has the same inputs. It rounds them to f32 and calculates in f32.
- **Example:**

  ```python
  import pyrmathfluidparticles as fp

  result = fp.wen_yu_minimum_fluidization_reynolds(ar=1000.0)
  print(f"{result:.6g}")
  ```

  Output:

  ```text
  0.6
  ```

- **Method:** It uses a published curve fit.

### `chitester_minimum_fluidization_reynolds`

**In plain words:** Tells you at which flow the bed starts to float, with the fit of Chitester and others. You only need the Archimedes number.

- **Call:**

  ```python
  chitester_minimum_fluidization_reynolds(
      ar: float
  ) -> float
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `ar` | `float` | none | The Archimedes number | It must be finite and 0 or more. |

- **Result:** `float`. The Reynolds number at minimum fluidization (no unit).
- **Errors:**
  - `ar` is not finite or is negative (`InvalidInputError`, a `ValueError`).
- **Also:** `chitester_minimum_fluidization_reynolds_f32` has the same inputs. It rounds them to f32 and calculates in f32.
- **Example:**

  ```python
  import pyrmathfluidparticles as fp

  result = fp.chitester_minimum_fluidization_reynolds(ar=1000.0)
  print(f"{result:.6g}")
  ```

  Output:

  ```text
  0.848096
  ```

- **Method:** It uses a published curve fit.

### `grace_minimum_fluidization_reynolds`

**In plain words:** Tells you at which flow the bed starts to float, with the fit of Grace. You only need the Archimedes number.

- **Call:**

  ```python
  grace_minimum_fluidization_reynolds(
      ar: float
  ) -> float
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `ar` | `float` | none | The Archimedes number | It must be finite and 0 or more. |

- **Result:** `float`. The Reynolds number at minimum fluidization (no unit).
- **Errors:**
  - `ar` is not finite or is negative (`InvalidInputError`, a `ValueError`).
- **Also:** `grace_minimum_fluidization_reynolds_f32` has the same inputs. It rounds them to f32 and calculates in f32.
- **Example:**

  ```python
  import pyrmathfluidparticles as fp

  result = fp.grace_minimum_fluidization_reynolds(ar=1000.0)
  print(f"{result:.6g}")
  ```

  Output:

  ```text
  0.739936
  ```

- **Method:** It uses a published curve fit.

### `richardson_zaki_exponent`

**In plain words:** Gives the exponent that tells how strongly a crowd of particles slows the settling. It also counts the effect of the tube wall.

- **Call:**

  ```python
  richardson_zaki_exponent(
      re: float,
      wall_ratio: float
  ) -> float
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `re` | `float` | none | The particle Reynolds number | It must be finite and 0 or more. |
  | `wall_ratio` | `float` | none | Particle diameter divided by tube diameter | It must be 0 or more and less than 1. |

- **Result:** `float`. The exponent `n` (no unit).
- **Errors:**
  - `re` or `wall_ratio` is not finite or is out of its limits (`InvalidInputError`, a `ValueError`).
- **Also:** `richardson_zaki_exponent_f32` has the same inputs. It rounds them to f32 and calculates in f32.
- **Example:**

  ```python
  import pyrmathfluidparticles as fp

  result = fp.richardson_zaki_exponent(re=10.0, wall_ratio=0.01)
  print(f"{result:.6g}")
  ```

  Output:

  ```text
  3.67774
  ```

- **Method:** It uses the published Richardson and Zaki fit.

### `garside_al_dibouni_exponent`

**In plain words:** Gives the exponent for the slowdown of a crowd of particles, with the method of Garside and Al-Dibouni.

- **Call:**

  ```python
  garside_al_dibouni_exponent(
      re: float
  ) -> float
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `re` | `float` | none | The particle Reynolds number | It must be finite and 0 or more. |

- **Result:** `float`. The exponent `n` (no unit).
- **Errors:**
  - `re` is not finite or is negative (`InvalidInputError`, a `ValueError`).
- **Also:** `garside_al_dibouni_exponent_f32` has the same inputs. It rounds them to f32 and calculates in f32.
- **Example:**

  ```python
  import pyrmathfluidparticles as fp

  result = fp.garside_al_dibouni_exponent(re=10.0)
  print(f"{result:.6g}")
  ```

  Output:

  ```text
  4.03755
  ```

- **Method:** It uses the published Garside and Al-Dibouni fit.

### `rowe_exponent`

**In plain words:** Gives the exponent for the slowdown of a crowd of particles, with the method of Rowe.

- **Call:**

  ```python
  rowe_exponent(
      re: float
  ) -> float
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `re` | `float` | none | The particle Reynolds number | It must be finite and 0 or more. |

- **Result:** `float`. The exponent `n` (no unit).
- **Errors:**
  - `re` is not finite or is negative (`InvalidInputError`, a `ValueError`).
- **Also:** `rowe_exponent_f32` has the same inputs. It rounds them to f32 and calculates in f32.
- **Example:**

  ```python
  import pyrmathfluidparticles as fp

  result = fp.rowe_exponent(re=10.0)
  print(f"{result:.6g}")
  ```

  Output:

  ```text
  3.53087
  ```

- **Method:** It uses the published Rowe fit.

### `di_felice_wall_factor`

**In plain words:** Gives the wall factor for a sphere that settles in a tube, with the method of Di Felice.

- **Call:**

  ```python
  di_felice_wall_factor(
      re: float,
      wall_ratio: float
  ) -> float
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `re` | `float` | none | The particle Reynolds number | It must be finite and 0 or more. |
  | `wall_ratio` | `float` | none | The sphere diameter divided by the tube diameter | It must be finite, 0 or more, and less than 1. |

- **Result:** `float`. The wall factor (no unit): the settling velocity in the tube divided by the velocity in open fluid.
- **Errors:**
  - `re` is not finite or is negative, or `wall_ratio` is not finite, is negative or is 1 or more (`InvalidInputError`, a `ValueError`).
- **Also:** `di_felice_wall_factor_f32` has the same inputs. It rounds them to f32 and calculates in f32.
- **Example:**

  ```python
  import pyrmathfluidparticles as fp

  result = fp.di_felice_wall_factor(re=10.0, wall_ratio=0.1)
  print(f"{result:.6g}")
  ```

  Output:

  ```text
  0.861575
  ```

- **Method:** It uses the published Di Felice fit.

### `dimensionless_diameter`

**In plain words:** Gives the dimensionless diameter of a particle that settles in a fluid.

- **Call:**

  ```python
  dimensionless_diameter(
      diameter: float,
      rho_particle: float,
      rho_fluid: float,
      mu: float,
      g: float
  ) -> float
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `diameter` | `float` | m | The particle diameter | It must be finite and 0 or more. |
  | `rho_particle` | `float` | kg/m³ | The density of the particle | It must be finite and 0 or more. |
  | `rho_fluid` | `float` | kg/m³ | The density of the fluid | It must be finite and 0 or more. |
  | `mu` | `float` | Pa·s | The dynamic viscosity of the fluid | It must be finite and more than 0. |
  | `g` | `float` | m/s² | The gravity | It must be finite and more than 0. |

- **Result:** `float`. The dimensionless diameter `d*` (no unit).
- **Errors:**
  - An input is outside its limit (`InvalidInputError`, a `ValueError`). The density difference must not be 0.
- **Also:** `dimensionless_diameter_f32` has the same inputs. It rounds them to f32 and calculates in f32.
- **Example:**

  ```python
  import pyrmathfluidparticles as fp

  result = fp.dimensionless_diameter(diameter=0.001, rho_particle=2650.0, rho_fluid=1000.0, mu=0.001, g=9.81)
  print(f"{result:.6g}")
  ```

  Output:

  ```text
  25.2959
  ```

- **Method:** It uses d* = d (Δρ ρf g / μ²)^(1/3).

### `dimensionless_velocity`

**In plain words:** Gives the dimensionless velocity of a particle that settles in a fluid.

- **Call:**

  ```python
  dimensionless_velocity(
      velocity: float,
      rho_particle: float,
      rho_fluid: float,
      mu: float,
      g: float
  ) -> float
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `velocity` | `float` | m/s | The settling velocity | It must be finite. |
  | `rho_particle` | `float` | kg/m³ | The density of the particle | It must be finite and 0 or more. |
  | `rho_fluid` | `float` | kg/m³ | The density of the fluid | It must be finite and 0 or more. |
  | `mu` | `float` | Pa·s | The dynamic viscosity of the fluid | It must be finite and more than 0. |
  | `g` | `float` | m/s² | The gravity | It must be finite and more than 0. |

- **Result:** `float`. The dimensionless velocity `u*` (no unit).
- **Errors:**
  - An input is outside its limit (`InvalidInputError`, a `ValueError`). The density difference must not be 0.
- **Also:** `dimensionless_velocity_f32` has the same inputs. It rounds them to f32 and calculates in f32.
- **Example:**

  ```python
  import pyrmathfluidparticles as fp

  result = fp.dimensionless_velocity(velocity=0.1, rho_particle=2650.0, rho_fluid=1000.0, mu=0.001, g=9.81)
  print(f"{result:.6g}")
  ```

  Output:

  ```text
  3.9532
  ```

- **Method:** It uses u* = u (ρf² / (μ Δρ g))^(1/3).

### `ferguson_church_dimensionless_velocity`

**In plain words:** Gives the dimensionless settling velocity, with the method of Ferguson and Church.

- **Call:**

  ```python
  ferguson_church_dimensionless_velocity(
      d_star: float,
      c1: float,
      c2: float
  ) -> float
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `d_star` | `float` | none | The dimensionless diameter | It must be finite and 0 or more. |
  | `c1` | `float` | none | The first constant of the fit | It must be finite and more than 0. |
  | `c2` | `float` | none | The second constant of the fit | It must be finite and more than 0. |

- **Result:** `float`. The dimensionless velocity `u*` (no unit).
- **Errors:**
  - `d_star` is not finite or is negative, or a constant is not finite or is not more than 0 (`InvalidInputError`, a `ValueError`).
- **Also:** `ferguson_church_dimensionless_velocity_f32` has the same inputs. It rounds them to f32 and calculates in f32.
- **Example:**

  ```python
  import pyrmathfluidparticles as fp

  result = fp.ferguson_church_dimensionless_velocity(d_star=10.0, c1=18.0, c2=1.0)
  print(f"{result:.6g}")
  ```

  Output:

  ```text
  2.20332
  ```

- **Method:** It uses the published Ferguson and Church fit.

### `francis_wall_factor`

**In plain words:** Gives the wall factor for a sphere that settles in a tube, with the method of Francis.

- **Call:**

  ```python
  francis_wall_factor(
      wall_ratio: float
  ) -> float
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `wall_ratio` | `float` | none | The sphere diameter divided by the tube diameter | It must be finite, 0 or more, and less than 1. |

- **Result:** `float`. The wall factor (no unit).
- **Errors:**
  - `wall_ratio` is not finite, is negative or is 1 or more (`InvalidInputError`, a `ValueError`).
- **Also:** `francis_wall_factor_f32` has the same inputs. It rounds them to f32 and calculates in f32.
- **Example:**

  ```python
  import pyrmathfluidparticles as fp

  result = fp.francis_wall_factor(wall_ratio=0.1)
  print(f"{result:.6g}")
  ```

  Output:

  ```text
  0.797095
  ```

- **Method:** It uses the published Francis fit.

### `haberman_sayre_wall_factor`

**In plain words:** Gives the wall factor for a sphere that settles in a tube, with the method of Haberman and Sayre.

- **Call:**

  ```python
  haberman_sayre_wall_factor(
      wall_ratio: float
  ) -> float
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `wall_ratio` | `float` | none | The sphere diameter divided by the tube diameter | It must be finite, 0 or more, and less than 1. |

- **Result:** `float`. The wall factor (no unit).
- **Errors:**
  - `wall_ratio` is not finite, is negative or is 1 or more (`InvalidInputError`, a `ValueError`).
- **Also:** `haberman_sayre_wall_factor_f32` has the same inputs. It rounds them to f32 and calculates in f32.
- **Example:**

  ```python
  import pyrmathfluidparticles as fp

  result = fp.haberman_sayre_wall_factor(wall_ratio=0.1)
  print(f"{result:.6g}")
  ```

  Output:

  ```text
  0.791576
  ```

- **Method:** It uses the published Haberman and Sayre fit.

### `hadamard_rybczynski_drag_coefficient`

**In plain words:** Gives the drag coefficient of a fluid sphere (a drop or a bubble) at low flow, with the method of Hadamard and Rybczynski.

- **Call:**

  ```python
  hadamard_rybczynski_drag_coefficient(
      re: float,
      viscosity_ratio: float
  ) -> float
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `re` | `float` | none | The particle Reynolds number | It must be finite, more than 0 and 1 or less. |
  | `viscosity_ratio` | `float` | none | The viscosity of the sphere divided by the viscosity of the fluid | It must be finite and 0 or more. |

- **Result:** `float`. The drag coefficient `Cd` (no unit).
- **Errors:**
  - `re` or `viscosity_ratio` is not finite or is negative (`InvalidInputError`, a `ValueError`).
  - `re` is above 1 (`OutOfRangeError`, a `ValueError`). The crate does not go outside the range of the method.
- **Also:** `hadamard_rybczynski_drag_coefficient_f32` has the same inputs. It rounds them to f32 and calculates in f32.
- **Example:**

  ```python
  import pyrmathfluidparticles as fp

  result = fp.hadamard_rybczynski_drag_coefficient(re=0.1, viscosity_ratio=1.0)
  print(f"{result:.6g}")
  ```

  Output:

  ```text
  200
  ```

- **Method:** It uses the Hadamard and Rybczynski solution.

### `hadamard_rybczynski_factor`

**In plain words:** Gives the factor by which a fluid sphere is faster than a solid sphere at low flow, with the method of Hadamard and Rybczynski.

- **Call:**

  ```python
  hadamard_rybczynski_factor(
      viscosity_ratio: float
  ) -> float
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `viscosity_ratio` | `float` | none | The viscosity of the sphere divided by the viscosity of the fluid | It must be finite and 0 or more. |

- **Result:** `float`. The factor (no unit).
- **Errors:**
  - `viscosity_ratio` is not finite or is negative (`InvalidInputError`, a `ValueError`).
- **Also:** `hadamard_rybczynski_factor_f32` has the same inputs. It rounds them to f32 and calculates in f32.
- **Example:**

  ```python
  import pyrmathfluidparticles as fp

  result = fp.hadamard_rybczynski_factor(viscosity_ratio=1.0)
  print(f"{result:.6g}")
  ```

  Output:

  ```text
  0.833333
  ```

- **Method:** It uses the Hadamard and Rybczynski solution.

### `hadamard_rybczynski_terminal_velocity`

**In plain words:** Gives the settling velocity of a fluid sphere (a drop or a bubble) at low flow, with the method of Hadamard and Rybczynski.

- **Call:**

  ```python
  hadamard_rybczynski_terminal_velocity(
      diameter: float,
      rho_particle: float,
      rho_fluid: float,
      mu: float,
      mu_particle: float,
      g: float
  ) -> float
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `diameter` | `float` | m | The diameter of the sphere | It must be finite and more than 0. |
  | `rho_particle` | `float` | kg/m³ | The density of the sphere | It must be finite and more than 0. |
  | `rho_fluid` | `float` | kg/m³ | The density of the fluid | It must be finite and more than 0. |
  | `mu` | `float` | Pa·s | The dynamic viscosity of the fluid | It must be finite and more than 0. |
  | `mu_particle` | `float` | Pa·s | The dynamic viscosity of the sphere | It must be finite and 0 or more. |
  | `g` | `float` | m/s² | The gravity | It must be finite and more than 0. |

- **Result:** `float`. The settling velocity (m/s).
- **Errors:**
  - An input is outside its limit (`InvalidInputError`, a `ValueError`).
  - The particle Reynolds number of the result is above 1 (`OutOfRangeError`, a `ValueError`). The crate does not go outside the range of the method.
- **Also:** `hadamard_rybczynski_terminal_velocity_f32` has the same inputs. It rounds them to f32 and calculates in f32.
- **Example:**

  ```python
  import pyrmathfluidparticles as fp

  result = fp.hadamard_rybczynski_terminal_velocity(diameter=5e-05, rho_particle=1000.0, rho_fluid=1.2, mu=1.8e-05, mu_particle=0.001, g=9.81)
  print(f"{result:.6g}")
  ```

  Output:

  ```text
  0.0760519
  ```

- **Method:** It uses the Hadamard and Rybczynski solution.

### `holzer_sommerfeld_drag_coefficient`

**In plain words:** Gives the drag coefficient of a non-round particle, with the method of Holzer and Sommerfeld.

- **Call:**

  ```python
  holzer_sommerfeld_drag_coefficient(
      re: float,
      sphericity: float,
      crosswise_sphericity: float
  ) -> float
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `re` | `float` | none | The particle Reynolds number | It must be finite, more than 0 and 3e5 or less. |
  | `sphericity` | `float` | none | The sphericity of the particle | It must be more than 0 and 1 or less. |
  | `crosswise_sphericity` | `float` | none | The crosswise sphericity of the particle | It must be more than 0 and 1 or less. |

- **Result:** `float`. The drag coefficient `Cd` (no unit).
- **Errors:**
  - An input is not finite or is outside its limit (`InvalidInputError`, a `ValueError`).
  - `re` is above 3e5 (`OutOfRangeError`, a `ValueError`). The crate does not go outside the range of the method.
- **Also:** `holzer_sommerfeld_drag_coefficient_f32` has the same inputs. It rounds them to f32 and calculates in f32.
- **Example:**

  ```python
  import pyrmathfluidparticles as fp

  result = fp.holzer_sommerfeld_drag_coefficient(re=100.0, sphericity=0.8, crosswise_sphericity=0.7)
  print(f"{result:.6g}")
  ```

  Output:

  ```text
  1.6981
  ```

- **Method:** It uses the published Holzer and Sommerfeld fit.

### `munroe_wall_factor`

**In plain words:** Gives the wall factor for a sphere that settles in a tube, with the method of Munroe.

- **Call:**

  ```python
  munroe_wall_factor(
      wall_ratio: float
  ) -> float
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `wall_ratio` | `float` | none | The sphere diameter divided by the tube diameter | It must be finite, 0 or more, and less than 1. |

- **Result:** `float`. The wall factor (no unit).
- **Errors:**
  - `wall_ratio` is not finite, is negative or is 1 or more (`InvalidInputError`, a `ValueError`).
- **Also:** `munroe_wall_factor_f32` has the same inputs. It rounds them to f32 and calculates in f32.
- **Example:**

  ```python
  import pyrmathfluidparticles as fp

  result = fp.munroe_wall_factor(wall_ratio=0.1)
  print(f"{result:.6g}")
  ```

  Output:

  ```text
  0.968377
  ```

- **Method:** It uses the published Munroe fit.

### `stokes_number`

**In plain words:** Gives the Stokes number of a particle in a flow.

- **Call:**

  ```python
  stokes_number(
      velocity: float,
      diameter: float,
      rho_particle: float,
      mu: float,
      length: float
  ) -> float
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `velocity` | `float` | m/s | The velocity of the flow | It must be finite. |
  | `diameter` | `float` | m | The particle diameter | It must be finite and 0 or more. |
  | `rho_particle` | `float` | kg/m³ | The density of the particle | It must be finite and 0 or more. |
  | `mu` | `float` | Pa·s | The dynamic viscosity of the fluid | It must be finite and more than 0. |
  | `length` | `float` | m | The length of the flow | It must be finite and more than 0. |

- **Result:** `float`. The Stokes number (no unit).
- **Errors:**
  - An input is outside its limit (`InvalidInputError`, a `ValueError`).
- **Also:** `stokes_number_f32` has the same inputs. It rounds them to f32 and calculates in f32.
- **Example:**

  ```python
  import pyrmathfluidparticles as fp

  result = fp.stokes_number(velocity=1.0, diameter=1e-05, rho_particle=1000.0, mu=1.8e-05, length=0.01)
  print(f"{result:.6g}")
  ```

  Output:

  ```text
  0.0308642
  ```

- **Method:** It uses St = ρp d² u / (18 μ L).

### `tran_cong_drag_coefficient`

**In plain words:** Gives the drag coefficient of a bubble or a non-round particle, with the method of Tran-Cong.

- **Call:**

  ```python
  tran_cong_drag_coefficient(
      re: float,
      diameter_ratio: float,
      circularity: float
  ) -> float
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `re` | `float` | none | The particle Reynolds number | It must be finite, more than 0 and 1500 or less. |
  | `diameter_ratio` | `float` | none | The ratio of the diameters of the particle | It must be finite and more than 0. |
  | `circularity` | `float` | none | The circularity of the particle | It must be more than 0 and 1 or less. |

- **Result:** `float`. The drag coefficient `Cd` (no unit).
- **Errors:**
  - An input is not finite or is outside its limit (`InvalidInputError`, a `ValueError`).
  - `re` is above 1500 (`OutOfRangeError`, a `ValueError`). The crate does not go outside the range of the method.
- **Also:** `tran_cong_drag_coefficient_f32` has the same inputs. It rounds them to f32 and calculates in f32.
- **Example:**

  ```python
  import pyrmathfluidparticles as fp

  result = fp.tran_cong_drag_coefficient(re=100.0, diameter_ratio=1.0, circularity=0.9)
  print(f"{result:.6g}")
  ```

  Output:

  ```text
  1.13997
  ```

- **Method:** It uses the published Tran-Cong fit.

### `hindered_settling_velocity`

**In plain words:** Tells you how fast a particle settles in a crowd, when you know how fast it settles alone.

- **Call:**

  ```python
  hindered_settling_velocity(
      v_terminal: float,
      voidage: float,
      n: float
  ) -> float
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `v_terminal` | `float` | m/s | The speed of one particle alone | It must be finite. |
  | `voidage` | `float` | none | The part of the volume that is fluid | It must be more than 0 and at most 1. |
  | `n` | `float` | none | The exponent from one of the exponent functions | It must be 0 or more. |

- **Result:** `float`. The hindered speed, in m/s.
- **Errors:**
  - An input is not finite or is out of its limits (`InvalidInputError`, a `ValueError`).
- **Also:** `hindered_settling_velocity_f32` has the same inputs. It rounds them to f32 and calculates in f32.
- **Example:**

  ```python
  import pyrmathfluidparticles as fp

  result = fp.hindered_settling_velocity(
      v_terminal=0.05,
      voidage=0.4,
      n=4.0,
  )
  print(f"{result:.6g}")
  ```

  Output:

  ```text
  0.00128
  ```

- **Method:** It multiplies the single-particle speed by the voidage to the power `n`.

### `expanded_bed_voidage`

**In plain words:** Tells you how open a bed of particles becomes when fluid flows up through it at a given speed.

- **Call:**

  ```python
  expanded_bed_voidage(
      velocity: float,
      v_terminal: float,
      n: float
  ) -> float
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `velocity` | `float` | m/s | The upward fluid speed | It must be finite and 0 or more. |
  | `v_terminal` | `float` | m/s | The speed of one particle alone | It must be more than 0. |
  | `n` | `float` | none | The exponent | It must be more than 0. |

- **Result:** `float`. The voidage (no unit).
- **Errors:**
  - An input is not finite or is out of its limits (`InvalidInputError`, a `ValueError`).
  - `velocity` is above `v_terminal` (`NoValueError`, a `ArithmeticError`).
- **Also:** `expanded_bed_voidage_f32` has the same inputs. It rounds them to f32 and calculates in f32.
- **Example:**

  ```python
  import pyrmathfluidparticles as fp

  result = fp.expanded_bed_voidage(
      velocity=0.01,
      v_terminal=0.05,
      n=4.0,
  )
  print(f"{result:.6g}")
  ```

  Output:

  ```text
  0.66874
  ```

- **Method:** It reverses the hindered settling formula: the voidage is the speed ratio to the power 1 over `n`.

### `ergun_pressure_gradient`

**In plain words:** Tells you how much pressure you lose for each metre of a packed bed. Use it to size a pump or a column.

- **Call:**

  ```python
  ergun_pressure_gradient(
      diameter: float,
      voidage: float,
      velocity: float,
      rho_fluid: float,
      mu: float
  ) -> float
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `diameter` | `float` | m | Grain diameter | It must be more than 0. |
  | `voidage` | `float` | none | The part of the bed volume that is empty | It must be more than 0 and less than 1. |
  | `velocity` | `float` | m/s | Speed of the fluid if the bed were empty | It must be 0 or more. |
  | `rho_fluid` | `float` | kg/m^3 | Fluid density | It must be more than 0. |
  | `mu` | `float` | Pa s | Fluid viscosity | It must be more than 0. |

- **Result:** `float`. The pressure drop for each metre of bed, in Pa/m.
- **Errors:**
  - An input is not finite or is out of its limits (`InvalidInputError`, a `ValueError`).
- **Also:** `ergun_pressure_gradient_f32` has the same inputs. It rounds them to f32 and calculates in f32.
- **Example:**

  ```python
  import pyrmathfluidparticles as fp

  result = fp.ergun_pressure_gradient(
      diameter=0.0001,
      voidage=0.4,
      velocity=0.01,
      rho_fluid=1000.0,
      mu=0.001,
  )
  print(f"{result:.6g}")
  ```

  Output:

  ```text
  860156
  ```

- **Method:** It adds a viscous term and an inertial term (the Ergun equation).

### `kta_pressure_gradient`

**In plain words:** Tells you the pressure loss for each metre of a packed bed, with the KTA rule. Use it for beds with a voidage in a narrow band.

- **Call:**

  ```python
  kta_pressure_gradient(
      diameter: float,
      voidage: float,
      velocity: float,
      rho_fluid: float,
      mu: float
  ) -> float
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `diameter` | `float` | m | Grain diameter | It must be more than 0. |
  | `voidage` | `float` | none | The part of the bed volume that is empty | It must be more than 0 and less than 1. |
  | `velocity` | `float` | m/s | Speed of the fluid if the bed were empty | It must be 0 or more. |
  | `rho_fluid` | `float` | kg/m^3 | Fluid density | It must be more than 0. |
  | `mu` | `float` | Pa s | Fluid viscosity | It must be more than 0. |

- **Result:** `float`. The pressure drop for each metre of bed, in Pa/m.
- **Errors:**
  - An input is not finite or is out of its limits (`InvalidInputError`, a `ValueError`).
  - `voidage` is below 0.36 or above 0.42 (`OutOfRangeError`, a `ValueError`).
  - The bed Reynolds number is outside 1 to 1e5 (`OutOfRange`, named `velocity`). Use an input inside the range of the method.
- **Also:** `kta_pressure_gradient_f32` has the same inputs. It rounds them to f32 and calculates in f32.
- **Example:**

  ```python
  import pyrmathfluidparticles as fp

  result = fp.kta_pressure_gradient(
      diameter=0.0001,
      voidage=0.4,
      velocity=0.01,
      rho_fluid=1000.0,
      mu=0.001,
  )
  print(f"{result:.6g}")
  ```

  Output:

  ```text
  926724
  ```

- **Method:** It uses the KTA correlation.

### `kozeny_carman_pressure_gradient`

**In plain words:** Tells you the pressure loss for each metre of a packed bed when the flow is slow.

- **Call:**

  ```python
  kozeny_carman_pressure_gradient(
      diameter: float,
      voidage: float,
      velocity: float,
      rho_fluid: float,
      mu: float
  ) -> float
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `diameter` | `float` | m | Grain diameter | It must be more than 0. |
  | `voidage` | `float` | none | The part of the bed volume that is empty | It must be more than 0 and less than 1. |
  | `velocity` | `float` | m/s | Speed of the fluid if the bed were empty | It must be 0 or more. |
  | `rho_fluid` | `float` | kg/m^3 | Fluid density | It must be more than 0. |
  | `mu` | `float` | Pa s | Fluid viscosity | It must be more than 0. |

- **Result:** `float`. The pressure drop for each metre of bed, in Pa/m.
- **Errors:**
  - An input is not finite or is out of its limits (`InvalidInputError`, a `ValueError`).
  - The bed Reynolds number is above 10 (`OutOfRange`, named `velocity`). Use an input inside the range of the method.
- **Also:** `kozeny_carman_pressure_gradient_f32` has the same inputs. It rounds them to f32 and calculates in f32.
- **Example:**

  ```python
  import pyrmathfluidparticles as fp

  result = fp.kozeny_carman_pressure_gradient(
      diameter=0.0001,
      voidage=0.4,
      velocity=0.01,
      rho_fluid=1000.0,
      mu=0.001,
  )
  print(f"{result:.6g}")
  ```

  Output:

  ```text
  1.0125e+06
  ```

- **Method:** It uses the Kozeny-Carman equation, which holds for slow flow.

### `ergun_superficial_velocity`

**In plain words:** Tells you how fast the fluid can flow through a packed bed for a pressure loss that you allow.

- **Call:**

  ```python
  ergun_superficial_velocity(
      diameter: float,
      voidage: float,
      gradient: float,
      rho_fluid: float,
      mu: float
  ) -> float
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `diameter` | `float` | m | Grain diameter | It must be more than 0. |
  | `voidage` | `float` | none | The part of the bed volume that is empty | It must be more than 0 and less than 1. |
  | `gradient` | `float` | Pa/m | The allowed pressure drop for each metre | It must be 0 or more. |
  | `rho_fluid` | `float` | kg/m^3 | Fluid density | It must be more than 0. |
  | `mu` | `float` | Pa s | Fluid viscosity | It must be more than 0. |

- **Result:** `float`. The speed of the fluid if the bed were empty, in m/s.
- **Errors:**
  - An input is not finite or is out of its limits (`InvalidInputError`, a `ValueError`).
- **Also:** `ergun_superficial_velocity_f32` has the same inputs. It rounds them to f32 and calculates in f32.
- **Example:**

  ```python
  import pyrmathfluidparticles as fp

  result = fp.ergun_superficial_velocity(
      diameter=0.0001,
      voidage=0.4,
      gradient=1000.0,
      rho_fluid=1000.0,
      mu=0.001,
  )
  print(f"{result:.6g}")
  ```

  Output:

  ```text
  1.18516e-05
  ```

- **Method:** It solves the Ergun equation for the speed.

### `stokes_relaxation_time`

**In plain words:** Tells you how long a particle needs to adjust to a new fluid speed. A short time means that it follows the fluid fast.

- **Call:**

  ```python
  stokes_relaxation_time(
      diameter: float,
      rho_particle: float,
      mu: float
  ) -> float
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `diameter` | `float` | m | Particle diameter | It must be more than 0. |
  | `rho_particle` | `float` | kg/m^3 | Particle density | It must be more than 0. |
  | `mu` | `float` | Pa s | Fluid viscosity | It must be more than 0. |

- **Result:** `float`. The relaxation time `tau`, in s.
- **Errors:**
  - An input is not finite, or is 0 or less (`InvalidInputError`, a `ValueError`).
- **Also:** `stokes_relaxation_time_f32` has the same inputs. It rounds them to f32 and calculates in f32.
- **Example:**

  ```python
  import pyrmathfluidparticles as fp

  result = fp.stokes_relaxation_time(
      diameter=0.0001,
      rho_particle=2650.0,
      mu=0.001,
  )
  print(f"{result:.6g}")
  ```

  Output:

  ```text
  0.00147222
  ```

- **Method:** It uses the Stokes formula: density times diameter squared, divided by 18 times the viscosity.

### `stokes_transient_velocity`

**In plain words:** Tells you how fast a particle moves some time after it starts to fall or to slow down.

- **Call:**

  ```python
  stokes_transient_velocity(
      time: float,
      tau: float,
      v0: float,
      v_terminal: float
  ) -> float
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `time` | `float` | s | Time since the start | It must be 0 or more. |
  | `tau` | `float` | s | The relaxation time | It must be more than 0. |
  | `v0` | `float` | m/s | The speed at the start | It must be finite. |
  | `v_terminal` | `float` | m/s | The steady speed | It must be finite. |

- **Result:** `float`. The speed at `time`, in m/s.
- **Errors:**
  - An input is not finite, `time` is negative, or `tau` is 0 or less (`InvalidInputError`, a `ValueError`).
- **Also:** `stokes_transient_velocity_f32` has the same inputs. It rounds them to f32 and calculates in f32.
- **Example:**

  ```python
  import pyrmathfluidparticles as fp

  result = fp.stokes_transient_velocity(
      time=0.01,
      tau=0.005,
      v0=0.0,
      v_terminal=0.05,
  )
  print(f"{result:.6g}")
  ```

  Output:

  ```text
  0.0432332
  ```

- **Method:** The speed moves from `v0` to `v_terminal` with an exponential decay.

### `stokes_transient_distance`

**In plain words:** Tells you how far a particle has moved some time after it starts to fall or to slow down.

- **Call:**

  ```python
  stokes_transient_distance(
      time: float,
      tau: float,
      v0: float,
      v_terminal: float
  ) -> float
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `time` | `float` | s | Time since the start | It must be 0 or more. |
  | `tau` | `float` | s | The relaxation time | It must be more than 0. |
  | `v0` | `float` | m/s | The speed at the start | It must be finite. |
  | `v_terminal` | `float` | m/s | The steady speed | It must be finite. |

- **Result:** `float`. The distance moved, in m.
- **Errors:**
  - An input is not finite, `time` is negative, or `tau` is 0 or less (`InvalidInputError`, a `ValueError`).
- **Also:** `stokes_transient_distance_f32` has the same inputs. It rounds them to f32 and calculates in f32.
- **Example:**

  ```python
  import pyrmathfluidparticles as fp

  result = fp.stokes_transient_distance(
      time=0.01,
      tau=0.005,
      v0=0.0,
      v_terminal=0.05,
  )
  print(f"{result:.6g}")
  ```

  Output:

  ```text
  0.000283834
  ```

- **Method:** It adds up the speed over time in closed form.

### `stokes_terminal_velocity`

**In plain words:** Tells you how fast a small particle falls in a thick fluid. It is the quick closed formula for slow flow.

- **Call:**

  ```python
  stokes_terminal_velocity(
      diameter: float,
      rho_particle: float,
      rho_fluid: float,
      mu: float,
      g: float
  ) -> float
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `diameter` | `float` | m | Particle diameter | It must be more than 0. |
  | `rho_particle` | `float` | kg/m^3 | Particle density | It must be more than 0. |
  | `rho_fluid` | `float` | kg/m^3 | Fluid density | It must be more than 0. |
  | `mu` | `float` | Pa s | Fluid viscosity | It must be more than 0. |
  | `g` | `float` | m/s^2 | Gravity | It must be more than 0. |

- **Result:** `float`. The steady speed, in m/s.
- **Errors:**
  - An input is not finite, or is 0 or less (`InvalidInputError`, a `ValueError`).
  - The particle Reynolds number of the answer is above 1 (`OutOfRange`, named `diameter`). Use an input inside the range of the method.
- **Also:** `stokes_terminal_velocity_f32` has the same inputs. It rounds them to f32 and calculates in f32.
- **Example:**

  ```python
  import pyrmathfluidparticles as fp

  result = fp.stokes_terminal_velocity(
      diameter=0.0001,
      rho_particle=2650.0,
      rho_fluid=1000.0,
      mu=0.001,
      g=9.81,
  )
  print(f"{result:.6g}")
  ```

  Output:

  ```text
  0.0089925
  ```

- **Method:** It uses the Stokes formula: gravity times diameter squared times the density difference, divided by 18 times the viscosity.

### `drag_coefficient`

**In plain words:** Gives the drag coefficient with the law that you choose. Use it when the law is a setting of your program.

- **Call:**

  ```python
  drag_coefficient(
      law: DragLaw | int,
      sphericity: float,
      re: float
  ) -> float
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `law` | `DragLaw \| int` | none | The drag law (`DragLaw` or its integer code). | any member of `DragLaw` |
  | `sphericity` | `float` | none | Particle shape number. Only the laws `HAIDER_LEVENSPIEL_SHAPE` and `GANSER` use it. | It must be at least 0.1 and at most 1. |
  | `re` | `float` | the range of the law | The particle Reynolds number (no unit). It must be more than 0 and | - |

- **Result:** `float`. The drag coefficient `Cd` (no unit).
- **Errors:**
  - An input is not valid for the law (`InvalidInputError`, a `ValueError`).
  - An input is outside the range of the law (`OutOfRangeError`, a `ValueError`).
- **Also:** `drag_coefficient_f32` has the same inputs. It rounds them to f32 and calculates in f32.
- **Example:**

  ```python
  import pyrmathfluidparticles as fp

  result = fp.drag_coefficient(
      law=fp.DragLaw.SCHILLER_NAUMANN,
      sphericity=0.8,
      re=10.0,
  )
  print(f"{result:.6g}")
  ```

  Output:

  ```text
  4.15107
  ```

- **Method:** It calls the function of the law that you choose.

### `settling_velocity`

**In plain words:** Tells you how fast a particle falls at a steady speed, with the drag law that you choose.

- **Call:**

  ```python
  settling_velocity(
      law: DragLaw | int,
      sphericity: float,
      diameter: float,
      rho_particle: float,
      rho_fluid: float,
      mu: float,
      g: float
  ) -> float
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `law` | `DragLaw \| int` | none | The drag law (`DragLaw` or its integer code). | any member of `DragLaw` |
  | `sphericity` | `float` | none | Particle shape number. Only the laws `HAIDER_LEVENSPIEL_SHAPE` and `GANSER` use it. | It must be at least 0.1 and at most 1. |
  | `diameter` | `float` | m | Particle diameter | It must be more than 0. |
  | `rho_particle` | `float` | kg/m^3 | Particle density | It must be more than 0. |
  | `rho_fluid` | `float` | kg/m^3 | Fluid density | It must be more than 0. |
  | `mu` | `float` | Pa s | Fluid viscosity | It must be more than 0. |
  | `g` | `float` | m/s^2 | Gravity | It must be more than 0. |

- **Result:** `float`. The steady speed, in m/s.
- **Errors:**
  - An input is not valid (`InvalidInputError`, a `ValueError`).
  - The answer is outside the range of the law (`OutOfRangeError`, a `ValueError`).
- **Also:** `settling_velocity_f32` has the same inputs. It rounds them to f32 and calculates in f32.
- **Example:**

  ```python
  import pyrmathfluidparticles as fp

  result = fp.settling_velocity(
      law=fp.DragLaw.SCHILLER_NAUMANN,
      sphericity=0.8,
      diameter=0.0001,
      rho_particle=2650.0,
      rho_fluid=1000.0,
      mu=0.001,
      g=9.81,
  )
  print(f"{result:.6g}")
  ```

  Output:

  ```text
  0.00796964
  ```

- **Method:** It runs the terminal velocity solver with the drag function of the law.

### `terminal_reynolds_number`

**In plain words:** Finds the Reynolds number of a particle that falls at its steady speed. Use it when you pick the drag law yourself.

- **Call:**

  ```python
  terminal_reynolds_number(
      drag: Callable[[float], float],
      ar: float,
      re_max: float
  ) -> float
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `drag` | `Callable[[float], float]` | none | Your drag function. It takes `Re` and gives `Cd`. Make it with `drag_law`, or write your own. | an exception that it raises is raised again by the call |
  | `ar` | `float` | none | The Archimedes number | It must be finite and 0 or more. |
  | `re_max` | `float` | none | The largest Reynolds number that your drag law accepts | It must be finite and more than 0. |

- **Result:** `float`. The Reynolds number at the steady speed (no unit).
- **Errors:**
  - `ar` or `re_max` is not valid (`InvalidInputError`, a `ValueError`).
  - The answer is above `re_max` (`OutOfRangeError`, a `ValueError`).
  - Your drag function gives an error. The function passes that error on.
- **Also:** `terminal_reynolds_number_f32` has the same inputs. It rounds them to f32 and calculates in f32.
- **Example:**

  ```python
  import pyrmathfluidparticles as fp

  result = fp.terminal_reynolds_number(
      drag=fp.drag_law(fp.DragLaw.SCHILLER_NAUMANN),
      ar=1000.0,
      re_max=1000.0,
  )
  print(f"{result:.6g}")
  ```

  Output:

  ```text
  23.8775
  ```

- **Method:** It solves the balance of gravity and drag by bracketing and bisection.

### `terminal_velocity`

**In plain words:** Tells you how fast a particle falls at a steady speed in a fluid, with the drag law that you give. Use it for sand in water, dust in air and similar jobs.

- **Call:**

  ```python
  terminal_velocity(
      drag: Callable[[float], float],
      diameter: float,
      rho_particle: float,
      rho_fluid: float,
      mu: float,
      g: float,
      re_max: float
  ) -> float
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `drag` | `Callable[[float], float]` | none | Your drag function. It takes `Re` and gives `Cd`. Make it with `drag_law`, or write your own. | an exception that it raises is raised again by the call |
  | `diameter` | `float` | m | Particle diameter | It must be more than 0. |
  | `rho_particle` | `float` | kg/m^3 | Particle density | It must be more than 0. |
  | `rho_fluid` | `float` | kg/m^3 | Fluid density | It must be more than 0. |
  | `mu` | `float` | Pa s | Fluid viscosity | It must be more than 0. |
  | `g` | `float` | m/s^2 | Gravity | It must be more than 0. |
  | `re_max` | `float` | none | The largest Reynolds number that your drag law accepts | It must be more than 0. |

- **Result:** `float`. The steady speed, in m/s.
- **Errors:**
  - An input is not finite, or is 0 or less (`InvalidInputError`, a `ValueError`).
  - The answer is above `re_max` (`OutOfRangeError`, a `ValueError`).
  - Your drag function gives an error. The function passes that error on.
- **Also:** `terminal_velocity_f32` has the same inputs. It rounds them to f32 and calculates in f32.
- **Example:**

  ```python
  import pyrmathfluidparticles as fp

  result = fp.terminal_velocity(
      drag=fp.drag_law(fp.DragLaw.SCHILLER_NAUMANN),
      diameter=0.0001,
      rho_particle=2650.0,
      rho_fluid=1000.0,
      mu=0.001,
      g=9.81,
      re_max=1000.0,
  )
  print(f"{result:.6g}")
  ```

  Output:

  ```text
  0.00796964
  ```

- **Method:** It finds the Reynolds number from the force balance, then turns it into a speed.

### `power_law_particle_reynolds_number`

**In plain words:** Finds the Reynolds number of a particle in a power-law fluid.

- **Call:**

  ```python
  power_law_particle_reynolds_number(
      velocity: float,
      diameter: float,
      rho_fluid: float,
      consistency: float,
      flow_index: float
  ) -> float
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `velocity` | `float` | m/s | Speed of the particle against the fluid | It must be finite. |
  | `diameter` | `float` | m | Particle or bubble diameter | It must be more than 0. |
  | `rho_fluid` | `float` | kg/m^3 | Fluid density | It must be more than 0. |
  | `consistency` | `float` | Pa s^n | Consistency of the power-law fluid | It must be more than 0. |
  | `flow_index` | `float` | none | Flow index `n` of the power-law fluid | It must be from 0.1 to 1. |

- **Result:** `float`. The result is a Reynolds number (no unit).
- **Errors:**
  - An input is not finite, or it is outside its limits (`InvalidInputError`, a `ValueError`).
  - A limit of the method is broken (`OutOfRangeError`, a `ValueError`).
  - The result is too large for the number type (`NoValueError`, a `ArithmeticError`).
- **Also:** `power_law_particle_reynolds_number_f32` has the same inputs. It rounds them to f32 and calculates in f32.
- **Example:**

  ```python
  import pyrmathfluidparticles as fp

  result = fp.power_law_particle_reynolds_number(
      velocity=0.01,
      diameter=0.001,
      rho_fluid=1000.0,
      consistency=0.5,
      flow_index=0.8,
  )
  print(f"{result:.6g}")
  ```

  Output:

  ```text
  0.0316979
  ```

- **Method:** It uses the density, the speed to the power of 2 minus the flow index, and the consistency.

### `power_law_drag_coefficient_amu`

**In plain words:** Gives the drag coefficient of a sphere in a power-law fluid, with the AMU fit. It works for `Re` of 1 or less.

- **Call:**

  ```python
  power_law_drag_coefficient_amu(
      re: float,
      flow_index: float
  ) -> float
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `re` | `float` | none | Reynolds number | It must be more than 0. For the power-law drag it must be 1 or less. |
  | `flow_index` | `float` | none | Flow index `n` of the power-law fluid | It must be from 0.1 to 1. |

- **Result:** `float`. The drag coefficient (no unit).
- **Errors:**
  - An input is not finite, or it is outside its limits (`InvalidInputError`, a `ValueError`).
  - A limit of the method is broken (`OutOfRangeError`, a `ValueError`).
  - The result is too large for the number type (`NoValueError`, a `ArithmeticError`).
- **Also:** `power_law_drag_coefficient_amu_f32` has the same inputs. It rounds them to f32 and calculates in f32.
- **Example:**

  ```python
  import pyrmathfluidparticles as fp

  result = fp.power_law_drag_coefficient_amu(
      re=0.5,
      flow_index=0.8,
  )
  print(f"{result:.6g}")
  ```

  Output:

  ```text
  55.8359
  ```

- **Method:** It evaluates the fit of the paper from the inputs.

### `power_law_drag_coefficient_kmy`

**In plain words:** Gives the drag coefficient of a sphere in a power-law fluid, with the KMY fit. It works for `Re` of 1 or less.

- **Call:**

  ```python
  power_law_drag_coefficient_kmy(
      re: float,
      flow_index: float
  ) -> float
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `re` | `float` | none | Reynolds number | It must be more than 0. For the power-law drag it must be 1 or less. |
  | `flow_index` | `float` | none | Flow index `n` of the power-law fluid | It must be from 0.1 to 1. |

- **Result:** `float`. The drag coefficient (no unit).
- **Errors:**
  - An input is not finite, or it is outside its limits (`InvalidInputError`, a `ValueError`).
  - A limit of the method is broken (`OutOfRangeError`, a `ValueError`).
  - The result is too large for the number type (`NoValueError`, a `ArithmeticError`).
- **Also:** `power_law_drag_coefficient_kmy_f32` has the same inputs. It rounds them to f32 and calculates in f32.
- **Example:**

  ```python
  import pyrmathfluidparticles as fp

  result = fp.power_law_drag_coefficient_kmy(
      re=0.5,
      flow_index=0.8,
  )
  print(f"{result:.6g}")
  ```

  Output:

  ```text
  65.9156
  ```

- **Method:** It evaluates the fit of the paper from the inputs.

### `power_law_terminal_velocity_amu`

**In plain words:** Tells you how fast a sphere falls in a power-law fluid, with the AMU drag fit.

- **Call:**

  ```python
  power_law_terminal_velocity_amu(
      diameter: float,
      rho_particle: float,
      rho_fluid: float,
      consistency: float,
      flow_index: float,
      g: float
  ) -> float
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `diameter` | `float` | m | Particle or bubble diameter | It must be more than 0. |
  | `rho_particle` | `float` | kg/m^3 | Density of the particle, drop or bubble | It must be more than 0. |
  | `rho_fluid` | `float` | kg/m^3 | Fluid density | It must be more than 0. |
  | `consistency` | `float` | Pa s^n | Consistency of the power-law fluid | It must be more than 0. |
  | `flow_index` | `float` | none | Flow index `n` of the power-law fluid | It must be from 0.1 to 1. |
  | `g` | `float` | m/s^2 | Gravity | It must be more than 0. |

- **Result:** `float`. The steady speed in m/s.
- **Errors:**
  - An input is not finite, or it is outside its limits (`InvalidInputError`, a `ValueError`).
  - A limit of the method is broken (`OutOfRangeError`, a `ValueError`).
  - The result is too large for the number type (`NoValueError`, a `ArithmeticError`).
- **Also:** `power_law_terminal_velocity_amu_f32` has the same inputs. It rounds them to f32 and calculates in f32.
- **Example:**

  ```python
  import pyrmathfluidparticles as fp

  result = fp.power_law_terminal_velocity_amu(
      diameter=0.001,
      rho_particle=2500.0,
      rho_fluid=1000.0,
      consistency=1.0,
      flow_index=0.8,
      g=9.81,
  )
  print(f"{result:.6g}")
  ```

  Output:

  ```text
  0.000643456
  ```

- **Method:** It solves the balance of gravity and drag.

### `power_law_terminal_velocity_kmy`

**In plain words:** Tells you how fast a sphere falls in a power-law fluid, with the KMY drag fit.

- **Call:**

  ```python
  power_law_terminal_velocity_kmy(
      diameter: float,
      rho_particle: float,
      rho_fluid: float,
      consistency: float,
      flow_index: float,
      g: float
  ) -> float
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `diameter` | `float` | m | Particle or bubble diameter | It must be more than 0. |
  | `rho_particle` | `float` | kg/m^3 | Density of the particle, drop or bubble | It must be more than 0. |
  | `rho_fluid` | `float` | kg/m^3 | Fluid density | It must be more than 0. |
  | `consistency` | `float` | Pa s^n | Consistency of the power-law fluid | It must be more than 0. |
  | `flow_index` | `float` | none | Flow index `n` of the power-law fluid | It must be from 0.1 to 1. |
  | `g` | `float` | m/s^2 | Gravity | It must be more than 0. |

- **Result:** `float`. The steady speed in m/s.
- **Errors:**
  - An input is not finite, or it is outside its limits (`InvalidInputError`, a `ValueError`).
  - A limit of the method is broken (`OutOfRangeError`, a `ValueError`).
  - The result is too large for the number type (`NoValueError`, a `ArithmeticError`).
- **Also:** `power_law_terminal_velocity_kmy_f32` has the same inputs. It rounds them to f32 and calculates in f32.
- **Example:**

  ```python
  import pyrmathfluidparticles as fp

  result = fp.power_law_terminal_velocity_kmy(
      diameter=0.001,
      rho_particle=2500.0,
      rho_fluid=1000.0,
      consistency=1.0,
      flow_index=0.8,
      g=9.81,
  )
  print(f"{result:.6g}")
  ```

  Output:

  ```text
  0.000522909
  ```

- **Method:** It solves the balance of gravity and drag.

### `gravity_yield_number`

**In plain words:** Compares the yield stress of a fluid with the weight of a particle in it.

- **Call:**

  ```python
  gravity_yield_number(
      yield_stress: float,
      diameter: float,
      rho_particle: float,
      rho_fluid: float,
      g: float
  ) -> float
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `yield_stress` | `float` | Pa | Yield stress of the fluid | It must be finite and 0 or more. |
  | `diameter` | `float` | m | Particle or bubble diameter | It must be more than 0. |
  | `rho_particle` | `float` | kg/m^3 | Density of the particle, drop or bubble | It must be more than 0. |
  | `rho_fluid` | `float` | kg/m^3 | Fluid density | It must be more than 0. |
  | `g` | `float` | m/s^2 | Gravity | It must be more than 0. |

- **Result:** `float`. The yield number (no unit).
- **Errors:**
  - An input is not finite, or it is outside its limits (`InvalidInputError`, a `ValueError`).
  - A limit of the method is broken (`OutOfRangeError`, a `ValueError`).
  - The result is too large for the number type (`NoValueError`, a `ArithmeticError`).
- **Also:** `gravity_yield_number_f32` has the same inputs. It rounds them to f32 and calculates in f32.
- **Example:**

  ```python
  import pyrmathfluidparticles as fp

  result = fp.gravity_yield_number(
      yield_stress=10.0,
      diameter=0.002,
      rho_particle=2500.0,
      rho_fluid=1000.0,
      g=9.81,
  )
  print(f"{result:.6g}")
  ```

  Output:

  ```text
  0.339789
  ```

- **Method:** It divides the yield stress by the net weight per area of the particle.

### `eotvos_number`

**In plain words:** Compares the weight of a bubble or drop with its surface tension.

- **Call:**

  ```python
  eotvos_number(
      diameter: float,
      rho_particle: float,
      rho_fluid: float,
      surface_tension: float,
      g: float
  ) -> float
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `diameter` | `float` | m | Particle or bubble diameter | It must be more than 0. |
  | `rho_particle` | `float` | kg/m^3 | Density of the particle, drop or bubble | It must be more than 0. |
  | `rho_fluid` | `float` | kg/m^3 | Fluid density | It must be more than 0. |
  | `surface_tension` | `float` | N/m | Surface tension | It must be more than 0. |
  | `g` | `float` | m/s^2 | Gravity | It must be more than 0. |

- **Result:** `float`. The Eotvos number (no unit).
- **Errors:**
  - An input is not finite, or it is outside its limits (`InvalidInputError`, a `ValueError`).
  - A limit of the method is broken (`OutOfRangeError`, a `ValueError`).
  - The result is too large for the number type (`NoValueError`, a `ArithmeticError`).
- **Also:** `eotvos_number_f32` has the same inputs. It rounds them to f32 and calculates in f32.
- **Example:**

  ```python
  import pyrmathfluidparticles as fp

  result = fp.eotvos_number(
      diameter=0.005,
      rho_particle=1.2,
      rho_fluid=1000.0,
      surface_tension=0.072,
      g=9.81,
  )
  print(f"{result:.6g}")
  ```

  Output:

  ```text
  3.40216
  ```

- **Method:** It multiplies the density difference, gravity and the square of the diameter, and divides by the surface tension.

### `morton_number`

**In plain words:** Combines the fluid properties that set the shape of a bubble or drop.

- **Call:**

  ```python
  morton_number(
      rho_particle: float,
      rho_fluid: float,
      mu: float,
      surface_tension: float,
      g: float
  ) -> float
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `rho_particle` | `float` | kg/m^3 | Density of the particle, drop or bubble | It must be more than 0. |
  | `rho_fluid` | `float` | kg/m^3 | Fluid density | It must be more than 0. |
  | `mu` | `float` | Pa s | Fluid viscosity | It must be more than 0. |
  | `surface_tension` | `float` | N/m | Surface tension | It must be more than 0. |
  | `g` | `float` | m/s^2 | Gravity | It must be more than 0. |

- **Result:** `float`. The Morton number (no unit).
- **Errors:**
  - An input is not finite, or it is outside its limits (`InvalidInputError`, a `ValueError`).
  - A limit of the method is broken (`OutOfRangeError`, a `ValueError`).
  - The result is too large for the number type (`NoValueError`, a `ArithmeticError`).
- **Also:** `morton_number_f32` has the same inputs. It rounds them to f32 and calculates in f32.
- **Example:**

  ```python
  import pyrmathfluidparticles as fp

  result = fp.morton_number(
      rho_particle=1.2,
      rho_fluid=1000.0,
      mu=0.001,
      surface_tension=0.072,
      g=9.81,
  )
  print(f"{result:.6g}")
  ```

  Output:

  ```text
  2.62513e-11
  ```

- **Method:** It combines gravity, viscosity, density difference and surface tension in one number.

### `mendelson_bubble_velocity`

**In plain words:** Tells you how fast a large bubble rises, with the wave rule of Mendelson.

- **Call:**

  ```python
  mendelson_bubble_velocity(
      diameter: float,
      rho_fluid: float,
      surface_tension: float,
      g: float
  ) -> float
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `diameter` | `float` | m | Particle or bubble diameter | It must be more than 0. |
  | `rho_fluid` | `float` | kg/m^3 | Fluid density | It must be more than 0. |
  | `surface_tension` | `float` | N/m | Surface tension | It must be more than 0. |
  | `g` | `float` | m/s^2 | Gravity | It must be more than 0. |

- **Result:** `float`. The rise speed in m/s.
- **Errors:**
  - An input is not finite, or it is outside its limits (`InvalidInputError`, a `ValueError`).
  - A limit of the method is broken (`OutOfRangeError`, a `ValueError`).
  - The result is too large for the number type (`NoValueError`, a `ArithmeticError`).
- **Also:** `mendelson_bubble_velocity_f32` has the same inputs. It rounds them to f32 and calculates in f32.
- **Example:**

  ```python
  import pyrmathfluidparticles as fp

  result = fp.mendelson_bubble_velocity(
      diameter=0.02,
      rho_fluid=1000.0,
      surface_tension=0.072,
      g=9.81,
  )
  print(f"{result:.6g}")
  ```

  Output:

  ```text
  0.3245
  ```

- **Method:** It adds a surface-tension wave term and a gravity wave term.

### `davies_taylor_bubble_velocity`

**In plain words:** Tells you how fast a spherical-cap bubble rises, with the rule of Davies and Taylor.

- **Call:**

  ```python
  davies_taylor_bubble_velocity(
      curvature_radius: float,
      g: float
  ) -> float
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `curvature_radius` | `float` | m | Radius of curvature of the nose of the bubble | It must be more than 0. |
  | `g` | `float` | m/s^2 | Gravity | It must be more than 0. |

- **Result:** `float`. The rise speed in m/s.
- **Errors:**
  - An input is not finite, or it is outside its limits (`InvalidInputError`, a `ValueError`).
  - A limit of the method is broken (`OutOfRangeError`, a `ValueError`).
  - The result is too large for the number type (`NoValueError`, a `ArithmeticError`).
- **Also:** `davies_taylor_bubble_velocity_f32` has the same inputs. It rounds them to f32 and calculates in f32.
- **Example:**

  ```python
  import pyrmathfluidparticles as fp

  result = fp.davies_taylor_bubble_velocity(
      curvature_radius=0.01,
      g=9.81,
  )
  print(f"{result:.6g}")
  ```

  Output:

  ```text
  0.208806
  ```

- **Method:** It multiplies a constant by the square root of gravity times the radius of curvature.

### `bubble_drag_coefficient_tomiyama_clean`

**In plain words:** Gives the drag coefficient of a bubble in a clean fluid, with the model of Tomiyama.

- **Call:**

  ```python
  bubble_drag_coefficient_tomiyama_clean(
      re: float,
      eotvos: float
  ) -> float
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `re` | `float` | none | Reynolds number | It must be more than 0. For the power-law drag it must be 1 or less. |
  | `eotvos` | `float` | none | Eotvos number | It must be finite and 0 or more. |

- **Result:** `float`. The drag coefficient (no unit).
- **Errors:**
  - An input is not finite, or it is outside its limits (`InvalidInputError`, a `ValueError`).
  - A limit of the method is broken (`OutOfRangeError`, a `ValueError`).
  - The result is too large for the number type (`NoValueError`, a `ArithmeticError`).
- **Also:** `bubble_drag_coefficient_tomiyama_clean_f32` has the same inputs. It rounds them to f32 and calculates in f32.
- **Example:**

  ```python
  import pyrmathfluidparticles as fp

  result = fp.bubble_drag_coefficient_tomiyama_clean(
      re=100.0,
      eotvos=1.0,
  )
  print(f"{result:.6g}")
  ```

  Output:

  ```text
  0.533333
  ```

- **Method:** It evaluates the fit of the paper from the inputs.

### `bubble_drag_coefficient_tomiyama_contaminated`

**In plain words:** Gives the drag coefficient of a bubble in a fluid with some dirt, with the model of Tomiyama.

- **Call:**

  ```python
  bubble_drag_coefficient_tomiyama_contaminated(
      re: float,
      eotvos: float
  ) -> float
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `re` | `float` | none | Reynolds number | It must be more than 0. For the power-law drag it must be 1 or less. |
  | `eotvos` | `float` | none | Eotvos number | It must be finite and 0 or more. |

- **Result:** `float`. The drag coefficient (no unit).
- **Errors:**
  - An input is not finite, or it is outside its limits (`InvalidInputError`, a `ValueError`).
  - A limit of the method is broken (`OutOfRangeError`, a `ValueError`).
  - The result is too large for the number type (`NoValueError`, a `ArithmeticError`).
- **Also:** `bubble_drag_coefficient_tomiyama_contaminated_f32` has the same inputs. It rounds them to f32 and calculates in f32.
- **Example:**

  ```python
  import pyrmathfluidparticles as fp

  result = fp.bubble_drag_coefficient_tomiyama_contaminated(
      re=100.0,
      eotvos=1.0,
  )
  print(f"{result:.6g}")
  ```

  Output:

  ```text
  1.09173
  ```

- **Method:** It evaluates the fit of the paper from the inputs.

### `distorted_drag_coefficient_ishii_zuber`

**In plain words:** Gives the drag coefficient of a bubble with a distorted shape, with the model of Ishii and Zuber.

- **Call:**

  ```python
  distorted_drag_coefficient_ishii_zuber(
      eotvos: float
  ) -> float
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `eotvos` | `float` | none | Eotvos number | It must be finite and 0 or more. |

- **Result:** `float`. The drag coefficient (no unit).
- **Errors:**
  - An input is not finite, or it is outside its limits (`InvalidInputError`, a `ValueError`).
  - A limit of the method is broken (`OutOfRangeError`, a `ValueError`).
  - The result is too large for the number type (`NoValueError`, a `ArithmeticError`).
- **Also:** `distorted_drag_coefficient_ishii_zuber_f32` has the same inputs. It rounds them to f32 and calculates in f32.
- **Example:**

  ```python
  import pyrmathfluidparticles as fp

  result = fp.distorted_drag_coefficient_ishii_zuber(
      eotvos=2.0,
  )
  print(f"{result:.6g}")
  ```

  Output:

  ```text
  0.942809
  ```

- **Method:** It evaluates the model from the Eotvos number.

### `grace_terminal_velocity`

**In plain words:** Tells you how fast a bubble or drop rises or falls, with the method of Grace.

- **Call:**

  ```python
  grace_terminal_velocity(
      diameter: float,
      rho_particle: float,
      rho_fluid: float,
      mu: float,
      surface_tension: float,
      g: float
  ) -> float
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `diameter` | `float` | m | Particle or bubble diameter | It must be more than 0. |
  | `rho_particle` | `float` | kg/m^3 | Density of the particle, drop or bubble | It must be more than 0. |
  | `rho_fluid` | `float` | kg/m^3 | Fluid density | It must be more than 0. |
  | `mu` | `float` | Pa s | Fluid viscosity | It must be more than 0. |
  | `surface_tension` | `float` | N/m | Surface tension | It must be more than 0. |
  | `g` | `float` | m/s^2 | Gravity | It must be more than 0. |

- **Result:** `float`. The steady speed in m/s.
- **Errors:**
  - An input is not finite, or it is outside its limits (`InvalidInputError`, a `ValueError`).
  - A limit of the method is broken (`OutOfRangeError`, a `ValueError`).
  - The result is too large for the number type (`NoValueError`, a `ArithmeticError`).
- **Also:** `grace_terminal_velocity_f32` has the same inputs. It rounds them to f32 and calculates in f32.
- **Example:**

  ```python
  import pyrmathfluidparticles as fp

  result = fp.grace_terminal_velocity(
      diameter=0.005,
      rho_particle=1.2,
      rho_fluid=1000.0,
      mu=0.001,
      surface_tension=0.072,
      g=9.81,
  )
  print(f"{result:.6g}")
  ```

  Output:

  ```text
  0.24107
  ```

- **Method:** It finds the Reynolds number from the Eotvos and Morton numbers with the fit of Grace.

### `random_bed_voidage_jeschar`

**In plain words:** Tells you how open a random bed of equal spheres is in a tube, with the fit of Jeschar.

- **Call:**

  ```python
  random_bed_voidage_jeschar(
      diameter_ratio: float
  ) -> float
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `diameter_ratio` | `float` | none | Particle diameter divided by tube diameter, `d/D` | It must be more than 0 and 0.5 or less. |

- **Result:** `float`. The voidage, a fraction from 0 to 1 (no unit).
- **Errors:**
  - An input is not finite, or it is outside its limits (`InvalidInputError`, a `ValueError`).
  - A limit of the method is broken (`OutOfRangeError`, a `ValueError`).
  - The result is too large for the number type (`NoValueError`, a `ArithmeticError`).
- **Also:** `random_bed_voidage_jeschar_f32` has the same inputs. It rounds them to f32 and calculates in f32.
- **Example:**

  ```python
  import pyrmathfluidparticles as fp

  result = fp.random_bed_voidage_jeschar(
      diameter_ratio=0.1,
  )
  print(f"{result:.6g}")
  ```

  Output:

  ```text
  0.409
  ```

- **Method:** It evaluates the fit from the ratio of the particle to the tube diameter.

### `random_bed_voidage_dixon`

**In plain words:** Tells you how open a random bed of equal spheres is in a tube, with the fit of Dixon.

- **Call:**

  ```python
  random_bed_voidage_dixon(
      diameter_ratio: float
  ) -> float
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `diameter_ratio` | `float` | none | Particle diameter divided by tube diameter, `d/D` | It must be more than 0 and 0.5 or less. |

- **Result:** `float`. The voidage, a fraction from 0 to 1 (no unit).
- **Errors:**
  - An input is not finite, or it is outside its limits (`InvalidInputError`, a `ValueError`).
  - A limit of the method is broken (`OutOfRangeError`, a `ValueError`).
  - The result is too large for the number type (`NoValueError`, a `ArithmeticError`).
- **Also:** `random_bed_voidage_dixon_f32` has the same inputs. It rounds them to f32 and calculates in f32.
- **Example:**

  ```python
  import pyrmathfluidparticles as fp

  result = fp.random_bed_voidage_dixon(
      diameter_ratio=0.1,
  )
  print(f"{result:.6g}")
  ```

  Output:

  ```text
  0.40912
  ```

- **Method:** It evaluates the fit from the ratio of the particle to the tube diameter.

### `drag_law`

**In plain words:** Makes a drag function from a `DragLaw`. The new function takes a Reynolds number and gives a drag coefficient. Give it to `terminal_velocity` or `terminal_reynolds_number`.

- **Call:**

  ```python
  drag_law(
      law: DragLaw | int,
      sphericity: float = ...
  ) -> Callable[[float], float]
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `law` | `DragLaw \| int` | none | The drag law (`DragLaw` or its integer code). | any member of `DragLaw` |
  | `sphericity` | `float` | none | Particle shape number. Only the laws `HAIDER_LEVENSPIEL_SHAPE` and `GANSER` use it. | It must be at least 0.1 and at most 1. |

- **Result:** `Callable[[float], float]`. A function of one input, the Reynolds number `Re`. It gives the drag coefficient `Cd` (no unit).
- **Errors:**
  - An unknown law code raises `ValueError`. Use a member of `DragLaw`.
  - The new function raises the errors of the law when you call it, for example `OutOfRangeError`. Use a Reynolds number inside the range of the law.
- **Also:** `drag_law_f32` has the same inputs. It rounds them to f32 and calculates in f32.
- **Example:**

  ```python
  import pyrmathfluidparticles as fp

  drag = fp.drag_law(fp.DragLaw.SCHILLER_NAUMANN)
  print(f"{drag(10.0):.6g}")
  ```

  Output:

  ```text
  4.15107
  ```

- **Method:** It picks the drag function of the law that you name.

## Measured inputs

See also the guide [Numbers with an uncertainty](https://github.com/ricemath/ricemath-fluid-particles/blob/main/docs/guide/numbers-with-an-uncertainty.md).

The plain call above does not change. The same function also takes measured numbers. A measured
number is an object with the attributes `nominal` and `std_dev`; the package imports no library
for it. The second call below has the same function name and the same argument order as the first.

```python
import pyrmathfluidparticles as fp


class Measured:
    def __init__(self, nominal, std_dev):
        self.nominal, self.std_dev = nominal, std_dev

    def __sub__(self, other):
        return Measured(self.nominal - float(getattr(other, "nominal", other)), self.std_dev)

    def __rmul__(self, k):
        return Measured(k * self.nominal, abs(k) * self.std_dev)

    def __radd__(self, k):
        return Measured(k + self.nominal, self.std_dev)


plain = fp.stokes_drag_coefficient(0.5)
measured = fp.stokes_drag_coefficient(Measured(0.5, 0.01))
print(plain, measured.nominal, measured.std_dev)
```

- `std_dev` is one standard deviation, in the unit of the input. For a temperature difference use
  the difference unit, for example kelvin.
- A `std_dev` of zero, and a plain number, mean the input is exact.
- The result is the plain value plus the slope times the centered input. Your own operators build it.
- If the interval of two standard deviations reaches the limit of a correlation, you get the result
  and a `NearLimitWarning`. A negative, infinite or NaN `std_dev` raises `BadStdDevError`, and a
  bad correlation raises `BadCorrelationError`.
- If the output has no single-valued uncertainty, the call raises `UnavailableError`.
- An input at an error point of the C function raises the usual error with the input name.

## Errors

All native errors are subclasses of `FluidParticlesError`:

- `InvalidInputError` (also a `ValueError`): an input is outside its domain.
- `OutOfRangeError` (also a `ValueError`): an input is outside the range of the correlation.
- `NoValueError` (also an `ArithmeticError`): no finite result exists.
- `NoConvergenceError` (also an `ArithmeticError`): the solver did not converge.

Each of these errors has these attributes:

- `status`: the number code of the error.
- `kind`: the kind of the error.
- `status_name`: the name of the error code.
- `position`: the position of the input that caused the error.
- `name`: the name of the input that caused the error.
- `reason`: a short text that says what is wrong.

`LibraryNotFoundError` (an `OSError`) tells you that the compiled library cannot be loaded.
The [Python document](https://github.com/ricemath/ricemath-fluid-particles/blob/main/docs/python.md) says how to fix this.

```python
import pyrmathfluidparticles as fp

try:
    fp.stokes_drag_coefficient(2.0)
except fp.FluidParticlesError as error:
    print(type(error).__name__, isinstance(error, ValueError))
    print(error.status, error.kind, error.status_name)
    print(error.position, error.name)
    print(error.reason)
```

Output:

```text
OutOfRangeError True
258 2 out_of_range
0 re
above the upper end of the stated range of the correlation
```

You can also catch the built-in base class:

```python
import pyrmathfluidparticles as fp

try:
    fp.particle_reynolds_number(0.01, -1.0, 1000.0, 1e-3)
except ValueError as error:
    print(type(error).__name__, error.name)
    print(error.reason)
```

Output:

```text
InvalidInputError diameter
must be at least 0
```

## Number types

One name serves each kind of number. The name looks at the types of the values that you give it.

- All values are `float`: the plain form, in f64. The result is a `float`.
- An `int` or a `fractions.Fraction` (no `float`): the ratio form. It has no rounding of the input.
  A formula that only adds, subtracts, multiplies and divides gives an exact `fractions.Fraction`.
  The other functions round each input once to `float` and give a `float`.
- A `float` beside an `int` or a `Fraction`: the plain form. An `int` above 2^53 is an error
  (`OverflowError`), because a `float` cannot hold it. In the ratio form the same limit holds for a
  function that rounds (2^53 + 1 is an error) and a value of more than 64 bits is an error.
- All values are `numpy.float32`: the f32 form. The package does not import numpy.
  The `_f32` names are still there for plain floats.
- A `bool` is refused with `TypeError`.

```python
import pyrmathfluidparticles as fp
from fractions import Fraction

print(repr(fp.stokes_drag_coefficient(0.25)))
print(repr(fp.stokes_drag_coefficient(Fraction(1, 4))))
print(fp.schiller_naumann_drag_coefficient(100))
```

```text
96.0
Fraction(96, 1)
1.091731091094873
```

The f32 form works the same way with `numpy.float32` values (`fp.stokes_drag_coefficient(np.float32(0.5))`
gives `48.0`, calculated in f32).

These functions have no ratio or integer form in Python, because the C library has none: an
argument is a law code, a list or a callback (`capi/README.md`, `docs/c-api.md`).

- `drag_coefficient`, `settling_velocity` and `basset_history_force`: not in the C library.
- `terminal_reynolds_number`, `terminal_velocity` and `particle_trajectory_step`: a callback.
- The `_batch` functions and `batch_kernel`: a list in, a list out.
- These 13 functions have no plain Python name yet, so they have no other form here either:
  `almedeij_drag_coefficient`, `babu_minimum_fluidization_reynolds`, `bed_height_at_voidage`,
  `ceylan_drag_coefficient`, `engelund_hansen_drag_coefficient`, `fluidized_bed_pressure_drop`,
  `graf_drag_coefficient`, `mikhailov_freire_drag_coefficient`,
  `richardson_minimum_fluidization_reynolds`, `saxena_vogel_minimum_fluidization_reynolds`,
  `thonglimp_minimum_fluidization_reynolds`, `wen_yu_voidage_inertial` and
  `wen_yu_voidage_viscous`.

## Accuracy

The library was compared with 4684 reference cases.
1351 of them are error cases, where the correct answer is an error.
The comparison covers 43 functions in f64 and in f32.
The largest difference is 39.34 in units of `eps * scale` (`khan_richardson_drag_coefficient`, f64).
Some coefficients come from commonly quoted forms and are not yet checked against their papers.
The [validation report](https://github.com/ricemath/ricemath-fluid-particles/blob/main/docs/validation-report.json) has the full result.

## Release notes

### 0.1.2 (2026-12-14)

- New pages. Each function has a section in plain words with its inputs, its result, its errors and an example.
- No change to the functions or their results.

### 0.1.1 (2026-12-13)

- `pyrmathfluidparticles` 0.1.1 is on PyPI (2026-12-13).
- It has no runtime dependency and uses only the Python standard library.
- Every test value gives the same bits as the Rust core.

### 0.1.0 (2026-12-08)

- First release of the Rust library on crates.io. The Python package starts with 0.1.1.
- It has 36 functions. Each works in f64 and in f32.
- A function outside the range of its method raises an error. The library never extrapolates.

The full list is in the [CHANGELOG](https://github.com/ricemath/ricemath-fluid-particles/blob/main/CHANGELOG.md).

## Help

Ask a question or report a problem on the [issues page](https://github.com/ricemath/ricemath-fluid-particles/issues).

The batch functions and `batch_kernel` are in the Rust library only.
Not in this language: stokes_drag_coefficient_batch, oseen_drag_coefficient_batch, rouse_drag_coefficient_batch, batch_kernel

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-fluid-particles/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-fluid-particles/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
