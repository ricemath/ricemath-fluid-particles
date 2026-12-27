# ricemath-fluid-particles, for Excel

**Languages:** [Rust](https://github.com/ricemath/ricemath-fluid-particles/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fluid-particles/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fluid-particles/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-fluid-particles/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-fluid-particles/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-fluid-particles/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-fluid-particles/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-fluid-particles/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-fluid-particles/blob/main/docs/ada.md) | [COBOL](https://github.com/ricemath/ricemath-fluid-particles/blob/main/cobol/README.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-fluid-particles/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-fluid-particles/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-fluid-particles/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-fluid-particles/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-fluid-particles/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-fluid-particles/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-fluid-particles/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-fluid-particles/blob/main/docs/pages/under-construction.md#vb)

This library calculates how small particles move through a fluid. A fluid is a gas or a liquid. For example, you can ask how fast a grain of sand sinks in a river. You can also ask how much pressure you lose when water flows through a tube that is full of gravel. Engineers, scientists and students use it to size filters, settling tanks and fluidized beds. You give it sizes, densities and fluid properties in SI units (metres, kilograms, seconds). It gives you a number back, or an error that says what is wrong with your input. It never guesses outside the range where a published method is valid.

In Excel, you use the library as worksheet functions. You type a formula such as `=FLUIDPARTICLES.STOKES_DRAG_COEFFICIENT(0.5)` in a cell. The cell shows the result, or an Excel error that says what is wrong with the inputs.

## Install

Nothing is published for Excel. There is no package registry and no AppSource entry. You build the add-in from a checkout of this repository. Two add-ins exist. They have the same function names, `FLUIDPARTICLES.<NAME>`. Choose one:

- **Office add-in (Office.js):** works in Excel on the web, on Mac and on Windows. It needs a small local web server (HTTPS, `localhost:3000`). It runs the library as a WebAssembly module (a compact program that runs inside the add-in). It has all 65 functions of this page. Steps are below.
- **XLL add-in:** works in 64-bit Excel for Windows only. It needs no web server. An XLL is a native Excel add-in file that Excel loads directly. It is not signed. The install steps are in [the XLL page](https://github.com/ricemath/ricemath-fluid-particles/blob/main/docs/excel-xll.md).

Load only one of the two add-ins at a time. If you load both, the function names clash.

Supported: Excel with custom functions and a shared runtime (Office add-in) or 64-bit Excel for Windows (XLL). Numbers are always double precision (`f64`). There is no import line: after the add-in loads, the functions are in the cell formula list.

### Build and sideload the Office add-in

Do these steps by hand on your computer. Use Node 22, TypeScript and the Rust wasm target. The build does not install
packages or targets, sideload or publish the add-in.

1. Build and stage the module from the repository root:

   ```sh
   cargo build --offline --locked -j 2 --release --target wasm32-unknown-unknown -p ricemath-fluid-particles-wasm
   mkdir -p target/wasm
   cp target/wasm32-unknown-unknown/release/ricemath_fluid_particles_wasm.wasm target/wasm/ricemath_fluid_particles_wasm.wasm
   node excel/tools/addin.mjs build target/excel/dist
   ```

2. Serve the complete `target/excel/dist` tree over HTTPS on `localhost:3000`.
   Manifest URLs are local placeholders. You supply a trusted certificate
   and Office access with `CustomFunctionsRuntime` and `SharedRuntime` support.
   Keep resource paths relative to the server root: `excel/src/functions.html`,
   `excel/src/register.js`, `excel/src/ricemath_fluid_particles_wasm.wasm`,
   `excel/generated/functions.json` and `wasm/js/fluid-particles.js`.
3. In Excel, select **Insert > Add-ins > Upload My Add-in**, upload
   `target/excel/dist/manifest.xml`, wait for initialization and enter a formula.
   The upload UI depends on the host and tenant.
4. With a separately installed validator, run the online check that you can run
   `office-addin-manifest validate target/excel/dist/manifest.xml`.
   The offline build uses only the local manifest check of the repository.

## Quick start

Type each formula in a cell. Use a dot as the decimal mark and a comma between arguments. Your Excel may use other separators.

**A result.** The drag coefficient of a sphere at a particle Reynolds number of 0.5:

```text
=FLUIDPARTICLES.STOKES_DRAG_COEFFICIENT(0.5)
```

The cell shows `48`. Excel shows fewer digits than the page; widen the column to see more.

**An error.** A Reynolds number of 0 is not allowed:

```text
=FLUIDPARTICLES.STOKES_DRAG_COEFFICIENT(0)
```

The cell shows `#NUM!`. Hover over the cell to read `re: must be greater than 0`. A Reynolds number of 2 is above the range of the method. The cell shows `#VALUE!`.

The program below runs these formulas and four more without Excel. A test runs it and compares its output with this block:

<!-- expected output of excel/examples/example.ts -->
```text
Formula | Value or error (hover message)
=FLUIDPARTICLES.STOKES_DRAG_COEFFICIENT(0.5) | 48.0000000000
=FLUIDPARTICLES.ARCHIMEDES_NUMBER(0.0001,2650,1000,0.001,9.81) | 16.1865000000
=FLUIDPARTICLES.ROWE_EXPONENT(10) | 3.53087490513
=FLUIDPARTICLES.ERGUN_PRESSURE_GRADIENT(0.001,0.4,0.01,1000,0.001) | 10078.1250000
=FLUIDPARTICLES.WEN_YU_MINIMUM_FLUIDIZATION_REYNOLDS(1000) | 0.600000000000
=FLUIDPARTICLES.STOKES_DRAG_COEFFICIENT(0) | #NUM!: re: must be greater than 0
=FLUIDPARTICLES.STOKES_DRAG_COEFFICIENT(2) | #VALUE!: re: above the upper end of the stated range of the correlation
```

## Functions

Type `=FLUIDPARTICLES.<NAME>(...)` with the arguments in the order given in each section. Each argument is one number: a number typed in the formula, or a reference to one cell (for example `A1`). A range of cells is not an argument. A cell that is empty counts as 0, and text is an error. All inputs must be finite. Units are SI: metres, kilograms, seconds, pascals. Use the same unit system in one call. Reynolds and Archimedes numbers, drag coefficients, voidages, sphericities and exponents have no unit. Terminal solves give the size of the velocity. Transient and hindered velocities can have a sign.

Words to know: the particle Reynolds number tells how the fluid flows around a particle. The Archimedes number compares gravity and viscous forces. The voidage is the share of the bed volume that is fluid. The sphericity tells how round a particle is: 1 is a sphere.

The `law` argument chooses a drag law. Codes 0 to 9 ignore the sphericity: use 1. Codes 10 and 11 use the sphericity limits of their own method. Other codes give `#NUM!`.

| Code | Law | Upper Re |
|---|---|---|
| 0 | Stokes | 1 |
| 1 | Oseen | 5 |
| 2 | Schiller-Naumann | 1000 |
| 3 | Clift-Gauvin | 300000 |
| 4 | Haider-Levenspiel sphere | 260000 |
| 5 | Morrison | 1000000 |
| 6 | Cheng | 200000 |
| 7 | Khan-Richardson | 100000 |
| 8 | Swamee-Ojha | 150000 |
| 9 | Rouse | 200000 |
| 10 | Haider-Levenspiel shape | 260000 |
| 11 | Ganser | 100000 |

Index of the functions:

- [`STOKES_DRAG_COEFFICIENT`](#stokes_drag_coefficient)
- [`OSEEN_DRAG_COEFFICIENT`](#oseen_drag_coefficient)
- [`SCHILLER_NAUMANN_DRAG_COEFFICIENT`](#schiller_naumann_drag_coefficient)
- [`CLIFT_GAUVIN_DRAG_COEFFICIENT`](#clift_gauvin_drag_coefficient)
- [`HAIDER_LEVENSPIEL_DRAG_COEFFICIENT`](#haider_levenspiel_drag_coefficient)
- [`MORRISON_DRAG_COEFFICIENT`](#morrison_drag_coefficient)
- [`ALMEDEIJ_DRAG_COEFFICIENT`](#almedeij_drag_coefficient)
- [`CEYLAN_DRAG_COEFFICIENT`](#ceylan_drag_coefficient)
- [`CHENG_DRAG_COEFFICIENT`](#cheng_drag_coefficient)
- [`KHAN_RICHARDSON_DRAG_COEFFICIENT`](#khan_richardson_drag_coefficient)
- [`SWAMEE_OJHA_DRAG_COEFFICIENT`](#swamee_ojha_drag_coefficient)
- [`ROUSE_DRAG_COEFFICIENT`](#rouse_drag_coefficient)
- [`ENGELUND_HANSEN_DRAG_COEFFICIENT`](#engelund_hansen_drag_coefficient)
- [`GRAF_DRAG_COEFFICIENT`](#graf_drag_coefficient)
- [`MIKHAILOV_FREIRE_DRAG_COEFFICIENT`](#mikhailov_freire_drag_coefficient)
- [`WEN_YU_VOIDAGE_INERTIAL`](#wen_yu_voidage_inertial)
- [`WEN_YU_VOIDAGE_VISCOUS`](#wen_yu_voidage_viscous)
- [`FLUIDIZED_BED_PRESSURE_DROP`](#fluidized_bed_pressure_drop)
- [`BED_HEIGHT_AT_VOIDAGE`](#bed_height_at_voidage)
- [`ERGUN_MINIMUM_FLUIDIZATION_REYNOLDS`](#ergun_minimum_fluidization_reynolds)
- [`WEN_YU_MINIMUM_FLUIDIZATION_REYNOLDS`](#wen_yu_minimum_fluidization_reynolds)
- [`CHITESTER_MINIMUM_FLUIDIZATION_REYNOLDS`](#chitester_minimum_fluidization_reynolds)
- [`GRACE_MINIMUM_FLUIDIZATION_REYNOLDS`](#grace_minimum_fluidization_reynolds)
- [`RICHARDSON_MINIMUM_FLUIDIZATION_REYNOLDS`](#richardson_minimum_fluidization_reynolds)
- [`SAXENA_VOGEL_MINIMUM_FLUIDIZATION_REYNOLDS`](#saxena_vogel_minimum_fluidization_reynolds)
- [`BABU_MINIMUM_FLUIDIZATION_REYNOLDS`](#babu_minimum_fluidization_reynolds)
- [`THONGLIMP_MINIMUM_FLUIDIZATION_REYNOLDS`](#thonglimp_minimum_fluidization_reynolds)
- [`RICHARDSON_ZAKI_EXPONENT`](#richardson_zaki_exponent)
- [`GARSIDE_AL_DIBOUNI_EXPONENT`](#garside_al_dibouni_exponent)
- [`ROWE_EXPONENT`](#rowe_exponent)
- [`HINDERED_SETTLING_VELOCITY`](#hindered_settling_velocity)
- [`EXPANDED_BED_VOIDAGE`](#expanded_bed_voidage)
- [`PARTICLE_REYNOLDS_NUMBER`](#particle_reynolds_number)
- [`PACKED_BED_REYNOLDS_NUMBER`](#packed_bed_reynolds_number)
- [`ARCHIMEDES_NUMBER`](#archimedes_number)
- [`ERGUN_PRESSURE_GRADIENT`](#ergun_pressure_gradient)
- [`KTA_PRESSURE_GRADIENT`](#kta_pressure_gradient)
- [`KOZENY_CARMAN_PRESSURE_GRADIENT`](#kozeny_carman_pressure_gradient)
- [`ERGUN_SUPERFICIAL_VELOCITY`](#ergun_superficial_velocity)
- [`STOKES_TERMINAL_VELOCITY`](#stokes_terminal_velocity)
- [`HAIDER_LEVENSPIEL_SHAPE_DRAG_COEFFICIENT`](#haider_levenspiel_shape_drag_coefficient)
- [`GANSER_DRAG_COEFFICIENT`](#ganser_drag_coefficient)
- [`DRAG_COEFFICIENT`](#drag_coefficient)
- [`SETTLING_VELOCITY`](#settling_velocity)
- [`TERMINAL_REYNOLDS_NUMBER`](#terminal_reynolds_number)
- [`TERMINAL_VELOCITY`](#terminal_velocity)
- [`STOKES_RELAXATION_TIME`](#stokes_relaxation_time)
- [`STOKES_TRANSIENT_VELOCITY`](#stokes_transient_velocity)
- [`STOKES_TRANSIENT_DISTANCE`](#stokes_transient_distance)
- [`POWER_LAW_PARTICLE_REYNOLDS_NUMBER`](#power_law_particle_reynolds_number)
- [`POWER_LAW_DRAG_COEFFICIENT_AMU`](#power_law_drag_coefficient_amu)
- [`POWER_LAW_DRAG_COEFFICIENT_KMY`](#power_law_drag_coefficient_kmy)
- [`POWER_LAW_TERMINAL_VELOCITY_AMU`](#power_law_terminal_velocity_amu)
- [`POWER_LAW_TERMINAL_VELOCITY_KMY`](#power_law_terminal_velocity_kmy)
- [`GRAVITY_YIELD_NUMBER`](#gravity_yield_number)
- [`EOTVOS_NUMBER`](#eotvos_number)
- [`MORTON_NUMBER`](#morton_number)
- [`MENDELSON_BUBBLE_VELOCITY`](#mendelson_bubble_velocity)
- [`DAVIES_TAYLOR_BUBBLE_VELOCITY`](#davies_taylor_bubble_velocity)
- [`BUBBLE_DRAG_COEFFICIENT_TOMIYAMA_CLEAN`](#bubble_drag_coefficient_tomiyama_clean)
- [`BUBBLE_DRAG_COEFFICIENT_TOMIYAMA_CONTAMINATED`](#bubble_drag_coefficient_tomiyama_contaminated)
- [`DISTORTED_DRAG_COEFFICIENT_ISHII_ZUBER`](#distorted_drag_coefficient_ishii_zuber)
- [`GRACE_TERMINAL_VELOCITY`](#grace_terminal_velocity)
- [`RANDOM_BED_VOIDAGE_JESCHAR`](#random_bed_voidage_jeschar)
- [`RANDOM_BED_VOIDAGE_DIXON`](#random_bed_voidage_dixon)
- [`DI_FELICE_WALL_FACTOR`](#di_felice_wall_factor)
- [`DIMENSIONLESS_DIAMETER`](#dimensionless_diameter)
- [`DIMENSIONLESS_VELOCITY`](#dimensionless_velocity)
- [`FERGUSON_CHURCH_DIMENSIONLESS_VELOCITY`](#ferguson_church_dimensionless_velocity)
- [`FRANCIS_WALL_FACTOR`](#francis_wall_factor)
- [`HABERMAN_SAYRE_WALL_FACTOR`](#haberman_sayre_wall_factor)
- [`HADAMARD_RYBCZYNSKI_DRAG_COEFFICIENT`](#hadamard_rybczynski_drag_coefficient)
- [`HADAMARD_RYBCZYNSKI_FACTOR`](#hadamard_rybczynski_factor)
- [`HADAMARD_RYBCZYNSKI_TERMINAL_VELOCITY`](#hadamard_rybczynski_terminal_velocity)
- [`HOLZER_SOMMERFELD_DRAG_COEFFICIENT`](#holzer_sommerfeld_drag_coefficient)
- [`MUNROE_WALL_FACTOR`](#munroe_wall_factor)
- [`STOKES_NUMBER`](#stokes_number)
- [`TRAN_CONG_DRAG_COEFFICIENT`](#tran_cong_drag_coefficient)

### `STOKES_DRAG_COEFFICIENT`

- **In plain words:** Gives the drag on a sphere when the flow is very slow and smooth. Use it for tiny particles in a thick fluid.

- **Call:** `=FLUIDPARTICLES.STOKES_DRAG_COEFFICIENT(re)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | number (one cell or value) | dimensionless | Particle Reynolds number | 0 < re <= 1 |

- **Result:** one number: Drag coefficient (dimensionless). It is not a struct: it is one cell value.
- **Errors:**
  - `re` is not finite, or is 0 or less (cell shows `#NUM!`).
  - `re` is above 1 (cell shows `#VALUE!`). The crate does not go outside the range of the method.
  - The result is too large for the number type (cell shows `#NUM!`).
  - To correct it, change the input that the cause names so that it is inside its limits.
- **Example:**

  ```text
  =FLUIDPARTICLES.STOKES_DRAG_COEFFICIENT(0.5) | 48.0000000000
  ```

- **Method:** It divides 24 by the Reynolds number.

### `OSEEN_DRAG_COEFFICIENT`

- **In plain words:** Gives the drag on a sphere for slow flow, a little more exact than the Stokes value.

- **Call:** `=FLUIDPARTICLES.OSEEN_DRAG_COEFFICIENT(re)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | number (one cell or value) | dimensionless | Particle Reynolds number | 0 < re <= 5 |

- **Result:** one number: Drag coefficient (dimensionless). It is not a struct: it is one cell value.
- **Errors:**
  - `re` is not finite, or is 0 or less (cell shows `#NUM!`).
  - `re` is above 5 (cell shows `#VALUE!`). The crate does not go outside the range of the method.
  - The result is too large for the number type (cell shows `#NUM!`).
  - To correct it, change the input that the cause names so that it is inside its limits.
- **Example:**

  ```text
  =FLUIDPARTICLES.OSEEN_DRAG_COEFFICIENT(0.5) | 52.5000000000
  ```

- **Method:** It is the Stokes value with one correction term.

### `SCHILLER_NAUMANN_DRAG_COEFFICIENT`

- **In plain words:** Gives the drag on a sphere for flow from slow up to fast but not yet chaotic. It is a good default for many sand and droplet jobs.

- **Call:** `=FLUIDPARTICLES.SCHILLER_NAUMANN_DRAG_COEFFICIENT(re)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | number (one cell or value) | dimensionless | Particle Reynolds number | 0 < re <= 1000 |

- **Result:** one number: Drag coefficient (dimensionless). It is not a struct: it is one cell value.
- **Errors:**
  - `re` is not finite, or is 0 or less (cell shows `#NUM!`).
  - `re` is above 1000 (cell shows `#VALUE!`). The crate does not go outside the range of the method.
  - The result is too large for the number type (cell shows `#NUM!`).
  - To correct it, change the input that the cause names so that it is inside its limits.
- **Example:**

  ```text
  =FLUIDPARTICLES.SCHILLER_NAUMANN_DRAG_COEFFICIENT(0.5) | 52.4722378144
  ```

- **Method:** It is the Stokes value with a correction for faster flow.

### `CLIFT_GAUVIN_DRAG_COEFFICIENT`

- **In plain words:** Gives the drag on a sphere over a very wide range of flow speed. Use it when the flow can be fast.

- **Call:** `=FLUIDPARTICLES.CLIFT_GAUVIN_DRAG_COEFFICIENT(re)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | number (one cell or value) | dimensionless | Particle Reynolds number | 0 < re <= 300000 |

- **Result:** one number: Drag coefficient (dimensionless). It is not a struct: it is one cell value.
- **Errors:**
  - `re` is not finite, or is 0 or less (cell shows `#NUM!`).
  - `re` is above 3e5 (cell shows `#VALUE!`). The crate does not go outside the range of the method.
  - The result is too large for the number type (cell shows `#NUM!`).
  - To correct it, change the input that the cause names so that it is inside its limits.
- **Example:**

  ```text
  =FLUIDPARTICLES.CLIFT_GAUVIN_DRAG_COEFFICIENT(0.5) | 52.5634321505
  ```

- **Method:** It uses a published curve fit of measured data.

### `HAIDER_LEVENSPIEL_DRAG_COEFFICIENT`

- **In plain words:** Gives the drag on a sphere with the sphere form of the Haider and Levenspiel fit.

- **Call:** `=FLUIDPARTICLES.HAIDER_LEVENSPIEL_DRAG_COEFFICIENT(re)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | number (one cell or value) | dimensionless | Particle Reynolds number | finite, 0 < re <= 260000 |

- **Result:** one number: Drag coefficient (dimensionless). It is not a struct: it is one cell value.
- **Errors:**
  - `re` is not finite, or is 0 or less (cell shows `#NUM!`).
  - `re` is above 2.6e5 (cell shows `#VALUE!`). The crate does not go outside the range of the method.
  - The result is too large for the number type (cell shows `#NUM!`).
  - To correct it, change the input that the cause names so that it is inside its limits.
- **Example:**

  ```text
  =FLUIDPARTICLES.HAIDER_LEVENSPIEL_DRAG_COEFFICIENT(0.5) | 53.5402087698
  ```

- **Method:** It uses a published curve fit of measured data.

### `MORRISON_DRAG_COEFFICIENT`

- **In plain words:** Gives the drag on a sphere for the widest range of the sphere fits of this library.

- **Call:** `=FLUIDPARTICLES.MORRISON_DRAG_COEFFICIENT(re)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | number (one cell or value) | dimensionless | Particle Reynolds number | finite, 0 < re <= 1000000 |

- **Result:** one number: Drag coefficient (dimensionless). It is not a struct: it is one cell value.
- **Errors:**
  - `re` is not finite, or is 0 or less (cell shows `#NUM!`).
  - `re` is above 1e6 (cell shows `#VALUE!`). The crate does not go outside the range of the method.
  - The result is too large for the number type (cell shows `#NUM!`).
  - To correct it, change the input that the cause names so that it is inside its limits.
- **Example:**

  ```text
  =FLUIDPARTICLES.MORRISON_DRAG_COEFFICIENT(0.5) | 48.4388382540
  ```

- **Method:** It uses a published curve fit of measured data.

### `ALMEDEIJ_DRAG_COEFFICIENT`

- **In plain words:** Drag coefficient of a sphere using the almedeij correlation.

- **Call:** `=FLUIDPARTICLES.ALMEDEIJ_DRAG_COEFFICIENT(re)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | number (one cell or value) | dimensionless | Particle Reynolds number | finite, 0 < re <= 1000000 |

- **Result:** one number: Drag coefficient (dimensionless). It is not a struct: it is one cell value.
- **Errors:**
  - An input is not finite, or is outside its limits in the Inputs table (cell shows `#NUM!` for an invalid input, `#VALUE!` for a value outside the range of the method).
  - To correct it, change the input that the cause names so that it is inside its limits.
- **Example:**

  ```text
  =FLUIDPARTICLES.ALMEDEIJ_DRAG_COEFFICIENT(0.5) | 48.1266947855
  ```

- **Method:** Drag coefficient of a sphere using the almedeij correlation.

### `CEYLAN_DRAG_COEFFICIENT`

- **In plain words:** Drag coefficient of a sphere using the ceylan correlation.

- **Call:** `=FLUIDPARTICLES.CEYLAN_DRAG_COEFFICIENT(re)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | number (one cell or value) | dimensionless | Particle Reynolds number | finite, 0.1 <= re <= 1000000 |

- **Result:** one number: Drag coefficient (dimensionless). It is not a struct: it is one cell value.
- **Errors:**
  - An input is not finite, or is outside its limits in the Inputs table (cell shows `#NUM!` for an invalid input, `#VALUE!` for a value outside the range of the method).
  - To correct it, change the input that the cause names so that it is inside its limits.
- **Example:**

  ```text
  =FLUIDPARTICLES.CEYLAN_DRAG_COEFFICIENT(0.5) | 49.5755685745
  ```

- **Method:** Drag coefficient of a sphere using the ceylan correlation.

### `CHENG_DRAG_COEFFICIENT`

- **In plain words:** Gives the drag on a sphere with a short formula by Cheng. Use it when you want a simple explicit formula.

- **Call:** `=FLUIDPARTICLES.CHENG_DRAG_COEFFICIENT(re)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | number (one cell or value) | dimensionless | Particle Reynolds number | finite, 0 < re <= 200000 |

- **Result:** one number: Drag coefficient (dimensionless). It is not a struct: it is one cell value.
- **Errors:**
  - `re` is not finite, or is 0 or less (cell shows `#NUM!`).
  - `re` is above 2e5 (cell shows `#VALUE!`). The crate does not go outside the range of the method.
  - The result is too large for the number type (cell shows `#NUM!`).
  - To correct it, change the input that the cause names so that it is inside its limits.
- **Example:**

  ```text
  =FLUIDPARTICLES.CHENG_DRAG_COEFFICIENT(0.5) | 50.7003947535
  ```

- **Method:** It adds two simple terms that follow the Reynolds number.

### `KHAN_RICHARDSON_DRAG_COEFFICIENT`

- **In plain words:** Gives the drag on a sphere with a short formula by Khan and Richardson.

- **Call:** `=FLUIDPARTICLES.KHAN_RICHARDSON_DRAG_COEFFICIENT(re)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | number (one cell or value) | dimensionless | Particle Reynolds number | finite, 0 < re <= 100000 |

- **Result:** one number: Drag coefficient (dimensionless). It is not a struct: it is one cell value.
- **Errors:**
  - `re` is not finite, or is 0 or less (cell shows `#NUM!`).
  - `re` is above 1e5 (cell shows `#VALUE!`). The crate does not go outside the range of the method.
  - The result is too large for the number type (cell shows `#NUM!`).
  - To correct it, change the input that the cause names so that it is inside its limits.
- **Example:**

  ```text
  =FLUIDPARTICLES.KHAN_RICHARDSON_DRAG_COEFFICIENT(0.5) | 51.3267944794
  ```

- **Method:** It uses a published explicit curve fit.

### `SWAMEE_OJHA_DRAG_COEFFICIENT`

- **In plain words:** Gives the drag on a sphere with a short formula by Swamee and Ojha.

- **Call:** `=FLUIDPARTICLES.SWAMEE_OJHA_DRAG_COEFFICIENT(re)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | number (one cell or value) | dimensionless | Particle Reynolds number | finite, 0 < re <= 150000 |

- **Result:** one number: Drag coefficient (dimensionless). It is not a struct: it is one cell value.
- **Errors:**
  - `re` is not finite, or is 0 or less (cell shows `#NUM!`).
  - `re` is above 1.5e5 (cell shows `#VALUE!`). The crate does not go outside the range of the method.
  - The result is too large for the number type (cell shows `#NUM!`).
  - To correct it, change the input that the cause names so that it is inside its limits.
- **Example:**

  ```text
  =FLUIDPARTICLES.SWAMEE_OJHA_DRAG_COEFFICIENT(0.5) | 51.2896932055
  ```

- **Method:** It uses a published explicit curve fit.

### `ROUSE_DRAG_COEFFICIENT`

- **In plain words:** Gives the drag on a sphere with the simple formula that Rouse proposed.

- **Call:** `=FLUIDPARTICLES.ROUSE_DRAG_COEFFICIENT(re)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | number (one cell or value) | dimensionless | Particle Reynolds number | finite, 0 < re <= 200000 |

- **Result:** one number: Drag coefficient (dimensionless). It is not a struct: it is one cell value.
- **Errors:**
  - `re` is not finite, or is 0 or less (cell shows `#NUM!`).
  - `re` is above 2e5 (cell shows `#VALUE!`). The crate does not go outside the range of the method.
  - The result is too large for the number type (cell shows `#NUM!`).
  - To correct it, change the input that the cause names so that it is inside its limits.
- **Example:**

  ```text
  =FLUIDPARTICLES.ROUSE_DRAG_COEFFICIENT(0.5) | 52.5826406871
  ```

- **Method:** It uses a published explicit curve fit.

### `ENGELUND_HANSEN_DRAG_COEFFICIENT`

- **In plain words:** Drag coefficient of a sphere using the engelund-hansen correlation.

- **Call:** `=FLUIDPARTICLES.ENGELUND_HANSEN_DRAG_COEFFICIENT(re)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | number (one cell or value) | dimensionless | Particle Reynolds number | finite, 0 < re <= 200000 |

- **Result:** one number: Drag coefficient (dimensionless). It is not a struct: it is one cell value.
- **Errors:**
  - An input is not finite, or is outside its limits in the Inputs table (cell shows `#NUM!` for an invalid input, `#VALUE!` for a value outside the range of the method).
  - To correct it, change the input that the cause names so that it is inside its limits.
- **Example:**

  ```text
  =FLUIDPARTICLES.ENGELUND_HANSEN_DRAG_COEFFICIENT(0.5) | 49.5000000000
  ```

- **Method:** Drag coefficient of a sphere using the engelund-hansen correlation.

### `GRAF_DRAG_COEFFICIENT`

- **In plain words:** Drag coefficient of a sphere using the graf correlation.

- **Call:** `=FLUIDPARTICLES.GRAF_DRAG_COEFFICIENT(re)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | number (one cell or value) | dimensionless | Particle Reynolds number | finite, 0 < re <= 200000 |

- **Result:** one number: Drag coefficient (dimensionless). It is not a struct: it is one cell value.
- **Errors:**
  - An input is not finite, or is outside its limits in the Inputs table (cell shows `#NUM!` for an invalid input, `#VALUE!` for a value outside the range of the method).
  - To correct it, change the input that the cause names so that it is inside its limits.
- **Example:**

  ```text
  =FLUIDPARTICLES.GRAF_DRAG_COEFFICIENT(0.5) | 52.5262409947
  ```

- **Method:** Drag coefficient of a sphere using the graf correlation.

### `MIKHAILOV_FREIRE_DRAG_COEFFICIENT`

- **In plain words:** Drag coefficient of a sphere using the mikhailov-freire correlation.

- **Call:** `=FLUIDPARTICLES.MIKHAILOV_FREIRE_DRAG_COEFFICIENT(re)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | number (one cell or value) | dimensionless | Particle Reynolds number | finite, 0 < re <= 118300 |

- **Result:** one number: Drag coefficient (dimensionless). It is not a struct: it is one cell value.
- **Errors:**
  - An input is not finite, or is outside its limits in the Inputs table (cell shows `#NUM!` for an invalid input, `#VALUE!` for a value outside the range of the method).
  - To correct it, change the input that the cause names so that it is inside its limits.
- **Example:**

  ```text
  =FLUIDPARTICLES.MIKHAILOV_FREIRE_DRAG_COEFFICIENT(0.5) | 51.7034002476
  ```

- **Method:** Drag coefficient of a sphere using the mikhailov-freire correlation.

### `WEN_YU_VOIDAGE_INERTIAL`

- **In plain words:** Wen-Yu inertial-limit minimum-fluidization voidage.

- **Call:** `=FLUIDPARTICLES.WEN_YU_VOIDAGE_INERTIAL(sphericity)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sphericity` | number (one cell or value) | dimensionless | Particle sphericity | finite, 0 < sphericity <= 1 |

- **Result:** one number: Voidage (dimensionless). It is not a struct: it is one cell value.
- **Errors:**
  - An input is not finite, or is outside its limits in the Inputs table (cell shows `#NUM!` for an invalid input, `#VALUE!` for a value outside the range of the method).
  - To correct it, change the input that the cause names so that it is inside its limits.
- **Example:**

  ```text
  =FLUIDPARTICLES.WEN_YU_VOIDAGE_INERTIAL(0.8) | 0.446892166032
  ```

- **Method:** Wen-Yu inertial-limit minimum-fluidization voidage.

### `WEN_YU_VOIDAGE_VISCOUS`

- **In plain words:** Wen-Yu viscous-limit minimum-fluidization voidage.

- **Call:** `=FLUIDPARTICLES.WEN_YU_VOIDAGE_VISCOUS(sphericity)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sphericity` | number (one cell or value) | dimensionless | Particle sphericity | finite, 0 < sphericity <= 1 |

- **Result:** one number: Voidage (dimensionless). It is not a struct: it is one cell value.
- **Errors:**
  - An input is not finite, or is outside its limits in the Inputs table (cell shows `#NUM!` for an invalid input, `#VALUE!` for a value outside the range of the method).
  - To correct it, change the input that the cause names so that it is inside its limits.
- **Example:**

  ```text
  =FLUIDPARTICLES.WEN_YU_VOIDAGE_VISCOUS(0.8) | 0.431949386583
  ```

- **Method:** Wen-Yu viscous-limit minimum-fluidization voidage.

### `FLUIDIZED_BED_PRESSURE_DROP`

- **In plain words:** Pressure drop across a fluidized bed.

- **Call:** `=FLUIDPARTICLES.FLUIDIZED_BED_PRESSURE_DROP(height, voidage, rho_particle, rho_fluid, g)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `height` | number (one cell or value) | m | Bed height | finite, height > 0 |
  | `voidage` | number (one cell or value) | dimensionless | Fluid volume fraction | finite, 0 < voidage < 1 |
  | `rho_particle` | number (one cell or value) | kg/m^3 | Particle density | finite, rho_particle > rho_fluid |
  | `rho_fluid` | number (one cell or value) | kg/m^3 | Fluid density | finite, rho_fluid > 0 |
  | `g` | number (one cell or value) | m/s^2 | Acceleration | finite, g > 0 |

- **Result:** one number: Pressure drop (Pa). It is not a struct: it is one cell value.
- **Errors:**
  - An input is not finite, or is outside its limits in the Inputs table (cell shows `#NUM!` for an invalid input, `#VALUE!` for a value outside the range of the method).
  - To correct it, change the input that the cause names so that it is inside its limits.
- **Example:**

  ```text
  =FLUIDPARTICLES.FLUIDIZED_BED_PRESSURE_DROP(0.5,0.4,2650,1000,9.81) | 4855.95000000
  ```

- **Method:** Pressure drop across a fluidized bed.

### `BED_HEIGHT_AT_VOIDAGE`

- **In plain words:** Bed height after expansion to a different voidage.

- **Call:** `=FLUIDPARTICLES.BED_HEIGHT_AT_VOIDAGE(height0, voidage0, voidage)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `height0` | number (one cell or value) | m | Initial bed height | finite, height0 > 0 |
  | `voidage0` | number (one cell or value) | dimensionless | Initial fluid volume fraction | finite, 0 < voidage0 < 1 |
  | `voidage` | number (one cell or value) | dimensionless | Fluid volume fraction | finite, 0 < voidage < 1 |

- **Result:** one number: Bed height (m). It is not a struct: it is one cell value.
- **Errors:**
  - An input is not finite, or is outside its limits in the Inputs table (cell shows `#NUM!` for an invalid input, `#VALUE!` for a value outside the range of the method).
  - To correct it, change the input that the cause names so that it is inside its limits.
- **Example:**

  ```text
  =FLUIDPARTICLES.BED_HEIGHT_AT_VOIDAGE(1,0.4,0.5) | 1.20000000000
  ```

- **Method:** Bed height after expansion to a different voidage.

### `ERGUN_MINIMUM_FLUIDIZATION_REYNOLDS`

- **In plain words:** Tells you at which flow the bed starts to float, when you know the grain shape and the bed voidage.

- **Call:** `=FLUIDPARTICLES.ERGUN_MINIMUM_FLUIDIZATION_REYNOLDS(ar, voidage, sphericity)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ar` | number (one cell or value) | dimensionless | Archimedes number | finite, ar >= 0 |
  | `voidage` | number (one cell or value) | dimensionless | Fluid volume fraction | finite, 0 < voidage < 1 |
  | `sphericity` | number (one cell or value) | dimensionless | Particle sphericity | finite, 0 < sphericity <= 1 |

- **Result:** one number: Reynolds number (dimensionless). It is not a struct: it is one cell value.
- **Errors:**
  - An input is not finite or is out of its limits (cell shows `#NUM!`).
  - To correct it, change the input that the cause names so that it is inside its limits.
- **Example:**

  ```text
  =FLUIDPARTICLES.ERGUN_MINIMUM_FLUIDIZATION_REYNOLDS(1000,0.4,0.8) | 0.451933977248
  ```

- **Method:** It solves the Ergun balance between the weight of the bed and the pressure drop.

### `WEN_YU_MINIMUM_FLUIDIZATION_REYNOLDS`

- **In plain words:** Tells you at which flow the bed starts to float, with the fit of Wen and Yu. You only need the Archimedes number.

- **Call:** `=FLUIDPARTICLES.WEN_YU_MINIMUM_FLUIDIZATION_REYNOLDS(ar)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ar` | number (one cell or value) | dimensionless | Archimedes number | finite, ar >= 0 |

- **Result:** one number: Reynolds number (dimensionless). It is not a struct: it is one cell value.
- **Errors:**
  - `ar` is not finite or is negative (cell shows `#NUM!`).
  - To correct it, change the input that the cause names so that it is inside its limits.
- **Example:**

  ```text
  =FLUIDPARTICLES.WEN_YU_MINIMUM_FLUIDIZATION_REYNOLDS(1000) | 0.600000000000
  ```

- **Method:** It uses a published curve fit.

### `CHITESTER_MINIMUM_FLUIDIZATION_REYNOLDS`

- **In plain words:** Tells you at which flow the bed starts to float, with the fit of Chitester and others. You only need the Archimedes number.

- **Call:** `=FLUIDPARTICLES.CHITESTER_MINIMUM_FLUIDIZATION_REYNOLDS(ar)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ar` | number (one cell or value) | dimensionless | Archimedes number | finite, ar >= 0 |

- **Result:** one number: Reynolds number (dimensionless). It is not a struct: it is one cell value.
- **Errors:**
  - `ar` is not finite or is negative (cell shows `#NUM!`).
  - To correct it, change the input that the cause names so that it is inside its limits.
- **Example:**

  ```text
  =FLUIDPARTICLES.CHITESTER_MINIMUM_FLUIDIZATION_REYNOLDS(1000) | 0.848096385385
  ```

- **Method:** It uses a published curve fit.

### `GRACE_MINIMUM_FLUIDIZATION_REYNOLDS`

- **In plain words:** Tells you at which flow the bed starts to float, with the fit of Grace. You only need the Archimedes number.

- **Call:** `=FLUIDPARTICLES.GRACE_MINIMUM_FLUIDIZATION_REYNOLDS(ar)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ar` | number (one cell or value) | dimensionless | Archimedes number | finite, ar >= 0 |

- **Result:** one number: Reynolds number (dimensionless). It is not a struct: it is one cell value.
- **Errors:**
  - `ar` is not finite or is negative (cell shows `#NUM!`).
  - To correct it, change the input that the cause names so that it is inside its limits.
- **Example:**

  ```text
  =FLUIDPARTICLES.GRACE_MINIMUM_FLUIDIZATION_REYNOLDS(1000) | 0.739935576161
  ```

- **Method:** It uses a published curve fit.

### `RICHARDSON_MINIMUM_FLUIDIZATION_REYNOLDS`

- **In plain words:** Minimum-fluidization Reynolds number using the richardson fit.

- **Call:** `=FLUIDPARTICLES.RICHARDSON_MINIMUM_FLUIDIZATION_REYNOLDS(ar)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ar` | number (one cell or value) | dimensionless | Archimedes number | finite, ar >= 0 |

- **Result:** one number: Reynolds number (dimensionless). It is not a struct: it is one cell value.
- **Errors:**
  - An input is not finite, or is outside its limits in the Inputs table (cell shows `#NUM!` for an invalid input, `#VALUE!` for a value outside the range of the method).
  - To correct it, change the input that the cause names so that it is inside its limits.
- **Example:**

  ```text
  =FLUIDPARTICLES.RICHARDSON_MINIMUM_FLUIDIZATION_REYNOLDS(1000) | 0.700568175704
  ```

- **Method:** Minimum-fluidization Reynolds number using the richardson fit.

### `SAXENA_VOGEL_MINIMUM_FLUIDIZATION_REYNOLDS`

- **In plain words:** Minimum-fluidization Reynolds number using the saxena-vogel fit.

- **Call:** `=FLUIDPARTICLES.SAXENA_VOGEL_MINIMUM_FLUIDIZATION_REYNOLDS(ar)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ar` | number (one cell or value) | dimensionless | Archimedes number | finite, ar >= 0 |

- **Result:** one number: Reynolds number (dimensionless). It is not a struct: it is one cell value.
- **Errors:**
  - An input is not finite, or is outside its limits in the Inputs table (cell shows `#NUM!` for an invalid input, `#VALUE!` for a value outside the range of the method).
  - To correct it, change the input that the cause names so that it is inside its limits.
- **Example:**

  ```text
  =FLUIDPARTICLES.SAXENA_VOGEL_MINIMUM_FLUIDIZATION_REYNOLDS(1000) | 1.10519281718
  ```

- **Method:** Minimum-fluidization Reynolds number using the saxena-vogel fit.

### `BABU_MINIMUM_FLUIDIZATION_REYNOLDS`

- **In plain words:** Minimum-fluidization Reynolds number using the babu fit.

- **Call:** `=FLUIDPARTICLES.BABU_MINIMUM_FLUIDIZATION_REYNOLDS(ar)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ar` | number (one cell or value) | dimensionless | Archimedes number | finite, ar >= 0 |

- **Result:** one number: Reynolds number (dimensionless). It is not a struct: it is one cell value.
- **Errors:**
  - An input is not finite, or is outside its limits in the Inputs table (cell shows `#NUM!` for an invalid input, `#VALUE!` for a value outside the range of the method).
  - To correct it, change the input that the cause names so that it is inside its limits.
- **Example:**

  ```text
  =FLUIDPARTICLES.BABU_MINIMUM_FLUIDIZATION_REYNOLDS(1000) | 1.25778187627
  ```

- **Method:** Minimum-fluidization Reynolds number using the babu fit.

### `THONGLIMP_MINIMUM_FLUIDIZATION_REYNOLDS`

- **In plain words:** Minimum-fluidization Reynolds number using the thonglimp fit.

- **Call:** `=FLUIDPARTICLES.THONGLIMP_MINIMUM_FLUIDIZATION_REYNOLDS(ar)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ar` | number (one cell or value) | dimensionless | Archimedes number | finite, ar >= 0 |

- **Result:** one number: Reynolds number (dimensionless). It is not a struct: it is one cell value.
- **Errors:**
  - An input is not finite, or is outside its limits in the Inputs table (cell shows `#NUM!` for an invalid input, `#VALUE!` for a value outside the range of the method).
  - To correct it, change the input that the cause names so that it is inside its limits.
- **Example:**

  ```text
  =FLUIDPARTICLES.THONGLIMP_MINIMUM_FLUIDIZATION_REYNOLDS(1000) | 0.665461409997
  ```

- **Method:** Minimum-fluidization Reynolds number using the thonglimp fit.

### `RICHARDSON_ZAKI_EXPONENT`

- **In plain words:** Gives the exponent that tells how strongly a crowd of particles slows the settling. It also counts the effect of the tube wall.

- **Call:** `=FLUIDPARTICLES.RICHARDSON_ZAKI_EXPONENT(re, wall_ratio)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | number (one cell or value) | dimensionless | Terminal Reynolds number | finite, re >= 0 |
  | `wall_ratio` | number (one cell or value) | dimensionless | Particle/vessel diameter ratio | finite, 0 <= wall_ratio < 1 |

- **Result:** one number: Exponent (dimensionless). It is not a struct: it is one cell value.
- **Errors:**
  - `re` or `wall_ratio` is not finite or is out of its limits (cell shows `#NUM!`).
  - To correct it, change the input that the cause names so that it is inside its limits.
- **Example:**

  ```text
  =FLUIDPARTICLES.RICHARDSON_ZAKI_EXPONENT(10,0.01) | 3.67773972677
  ```

- **Method:** It uses the published Richardson and Zaki fit.

### `GARSIDE_AL_DIBOUNI_EXPONENT`

- **In plain words:** Gives the exponent for the slowdown of a crowd of particles, with the method of Garside and Al-Dibouni.

- **Call:** `=FLUIDPARTICLES.GARSIDE_AL_DIBOUNI_EXPONENT(re)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | number (one cell or value) | dimensionless | Terminal Reynolds number | finite, re >= 0 |

- **Result:** one number: Exponent (dimensionless). It is not a struct: it is one cell value.
- **Errors:**
  - `re` is not finite or is negative (cell shows `#NUM!`).
  - To correct it, change the input that the cause names so that it is inside its limits.
- **Example:**

  ```text
  =FLUIDPARTICLES.GARSIDE_AL_DIBOUNI_EXPONENT(10) | 4.03754792103
  ```

- **Method:** It uses the published Garside and Al-Dibouni fit.

### `ROWE_EXPONENT`

- **In plain words:** Gives the exponent for the slowdown of a crowd of particles, with the method of Rowe.

- **Call:** `=FLUIDPARTICLES.ROWE_EXPONENT(re)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | number (one cell or value) | dimensionless | Terminal Reynolds number | finite, re >= 0 |

- **Result:** one number: Exponent (dimensionless). It is not a struct: it is one cell value.
- **Errors:**
  - `re` is not finite or is negative (cell shows `#NUM!`).
  - To correct it, change the input that the cause names so that it is inside its limits.
- **Example:**

  ```text
  =FLUIDPARTICLES.ROWE_EXPONENT(10) | 3.53087490513
  ```

- **Method:** It uses the published Rowe fit.

### `HINDERED_SETTLING_VELOCITY`

- **In plain words:** Tells you how fast a particle settles in a crowd, when you know how fast it settles alone.

- **Call:** `=FLUIDPARTICLES.HINDERED_SETTLING_VELOCITY(v_terminal, voidage, n)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `v_terminal` | number (one cell or value) | m/s | Signed terminal velocity | finite |
  | `voidage` | number (one cell or value) | dimensionless | Fluid volume fraction | finite, 0 < voidage <= 1 |
  | `n` | number (one cell or value) | dimensionless | Exponent | finite, n >= 0 |

- **Result:** one number: Velocity (m/s). It is not a struct: it is one cell value.
- **Errors:**
  - An input is not finite or is out of its limits (cell shows `#NUM!`).
  - To correct it, change the input that the cause names so that it is inside its limits.
- **Example:**

  ```text
  =FLUIDPARTICLES.HINDERED_SETTLING_VELOCITY(0.01,0.6,2.4) | 0.00293469519458
  ```

- **Method:** It multiplies the single-particle speed by the voidage to the power `n`.

### `EXPANDED_BED_VOIDAGE`

- **In plain words:** Tells you how open a bed of particles becomes when fluid flows up through it at a given speed.

- **Call:** `=FLUIDPARTICLES.EXPANDED_BED_VOIDAGE(velocity, v_terminal, n)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `velocity` | number (one cell or value) | m/s | Superficial velocity | finite, 0 <= velocity <= v_terminal |
  | `v_terminal` | number (one cell or value) | m/s | Terminal velocity | finite, v_terminal > 0 |
  | `n` | number (one cell or value) | dimensionless | Exponent | finite, n > 0 |

- **Result:** one number: Voidage (dimensionless). It is not a struct: it is one cell value.
- **Errors:**
  - An input is not finite or is out of its limits (cell shows `#NUM!`).
  - `velocity` is above `v_terminal` (cell shows `#NUM!`).
  - To correct it, change the input that the cause names so that it is inside its limits.
- **Example:**

  ```text
  =FLUIDPARTICLES.EXPANDED_BED_VOIDAGE(0.005,0.01,2.4) | 0.749153538438
  ```

- **Method:** It reverses the hindered settling formula: the voidage is the speed ratio to the power 1 over `n`.

### `PARTICLE_REYNOLDS_NUMBER`

- **In plain words:** Tells you if the flow around a moving particle is smooth or turbulent. You need it before you pick a drag law.

- **Call:** `=FLUIDPARTICLES.PARTICLE_REYNOLDS_NUMBER(velocity, diameter, rho_fluid, mu)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `velocity` | number (one cell or value) | m/s | Relative velocity | finite |
  | `diameter` | number (one cell or value) | m | Particle diameter | finite, > 0 |
  | `rho_fluid` | number (one cell or value) | kg/m^3 | Fluid density | finite, > 0 |
  | `mu` | number (one cell or value) | Pa s | Dynamic viscosity | finite, > 0 |

- **Result:** one number: Reynolds number (dimensionless). It is not a struct: it is one cell value.
- **Errors:**
  - An input is not finite, or a positive input is 0 or less (cell shows `#NUM!`).
  - The result is too large for the number type (cell shows `#NUM!`).
  - To correct it, change the input that the cause names so that it is inside its limits.
- **Example:**

  ```text
  =FLUIDPARTICLES.PARTICLE_REYNOLDS_NUMBER(0.1,0.0001,1000,0.001) | 10.0000000000
  ```

- **Method:** It multiplies density, speed and diameter, and divides by the viscosity.

### `PACKED_BED_REYNOLDS_NUMBER`

- **In plain words:** Tells you if the flow between the grains of a packed bed is smooth or turbulent. Use it for a bed of particles, not for one particle.

- **Call:** `=FLUIDPARTICLES.PACKED_BED_REYNOLDS_NUMBER(velocity, diameter, rho_fluid, mu, voidage)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `velocity` | number (one cell or value) | m/s | Superficial velocity | finite |
  | `diameter` | number (one cell or value) | m | Particle diameter | finite, > 0 |
  | `rho_fluid` | number (one cell or value) | kg/m^3 | Fluid density | finite, > 0 |
  | `mu` | number (one cell or value) | Pa s | Dynamic viscosity | finite, > 0 |
  | `voidage` | number (one cell or value) | dimensionless | Bed voidage | 0 < voidage < 1 |

- **Result:** one number: Reynolds number (dimensionless). It is not a struct: it is one cell value.
- **Errors:**
  - An input is not finite, or a positive input is 0 or less (cell shows `#NUM!`).
  - `voidage` is 0 or less, or 1 or more (cell shows `#NUM!`).
  - The result is too large for the number type (cell shows `#NUM!`).
  - To correct it, change the input that the cause names so that it is inside its limits.
- **Example:**

  ```text
  =FLUIDPARTICLES.PACKED_BED_REYNOLDS_NUMBER(0.01,0.0001,1000,0.001,0.4) | 1.66666666667
  ```

- **Method:** It takes the particle Reynolds number and divides it by one minus the voidage.

### `ARCHIMEDES_NUMBER`

- **In plain words:** Tells you how strongly gravity drives a particle through a fluid, compared with the drag of the fluid. You need it to find the terminal speed.

- **Call:** `=FLUIDPARTICLES.ARCHIMEDES_NUMBER(diameter, rho_particle, rho_fluid, mu, g)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `diameter` | number (one cell or value) | m | Particle diameter | finite, > 0 |
  | `rho_particle` | number (one cell or value) | kg/m^3 | Particle density | finite, > 0 |
  | `rho_fluid` | number (one cell or value) | kg/m^3 | Fluid density | finite, > 0 |
  | `mu` | number (one cell or value) | Pa s | Dynamic viscosity | finite, > 0 |
  | `g` | number (one cell or value) | m/s^2 | Gravity | finite, > 0 |

- **Result:** one number: Archimedes number (dimensionless). It is not a struct: it is one cell value.
- **Errors:**
  - An input is not finite, or is 0 or less (cell shows `#NUM!`).
  - The result is too large for the number type (cell shows `#NUM!`).
  - To correct it, change the input that the cause names so that it is inside its limits.
- **Example:**

  ```text
  =FLUIDPARTICLES.ARCHIMEDES_NUMBER(0.0001,2650,1000,0.001,9.81) | 16.1865000000
  ```

- **Method:** It combines the density difference, gravity, diameter and viscosity in one number.

### `ERGUN_PRESSURE_GRADIENT`

- **In plain words:** Tells you how much pressure you lose for each metre of a packed bed. Use it to size a pump or a column.

- **Call:** `=FLUIDPARTICLES.ERGUN_PRESSURE_GRADIENT(diameter, voidage, velocity, rho_fluid, mu)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `diameter` | number (one cell or value) | m | Particle diameter | finite, > 0 |
  | `voidage` | number (one cell or value) | dimensionless | Bed voidage | 0 < voidage < 1 |
  | `velocity` | number (one cell or value) | m/s | Superficial velocity | finite |
  | `rho_fluid` | number (one cell or value) | kg/m^3 | Fluid density | finite, > 0 |
  | `mu` | number (one cell or value) | Pa s | Dynamic viscosity | finite, > 0 |

- **Result:** one number: Pressure gradient (Pa/m). It is not a struct: it is one cell value.
- **Errors:**
  - An input is not finite or is out of its limits (cell shows `#NUM!`).
  - To correct it, change the input that the cause names so that it is inside its limits.
- **Example:**

  ```text
  =FLUIDPARTICLES.ERGUN_PRESSURE_GRADIENT(0.0001,0.4,0.01,1000,0.001) | 860156.250000
  ```

- **Method:** It adds a viscous term and an inertial term (the Ergun equation).

### `KTA_PRESSURE_GRADIENT`

- **In plain words:** Tells you the pressure loss for each metre of a packed bed, with the KTA rule. Use it for beds with a voidage in a narrow band.

- **Call:** `=FLUIDPARTICLES.KTA_PRESSURE_GRADIENT(diameter, voidage, velocity, rho_fluid, mu)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `diameter` | number (one cell or value) | m | Particle diameter | finite, > 0 |
  | `voidage` | number (one cell or value) | dimensionless | Bed voidage | 0 < voidage < 1 |
  | `velocity` | number (one cell or value) | m/s | Superficial velocity | finite |
  | `rho_fluid` | number (one cell or value) | kg/m^3 | Fluid density | finite, > 0 |
  | `mu` | number (one cell or value) | Pa s | Dynamic viscosity | finite, > 0 |

- **Result:** one number: Pressure gradient (Pa/m). It is not a struct: it is one cell value.
- **Errors:**
  - An input is not finite or is out of its limits (cell shows `#NUM!`).
  - `voidage` is below 0.36 or above 0.42 (cell shows `#VALUE!`).
  - The bed Reynolds number is outside 1 to 1e5 (`OutOfRange`, named `velocity`).
  - To correct it, change the input that the cause names so that it is inside its limits.
- **Example:**

  ```text
  =FLUIDPARTICLES.KTA_PRESSURE_GRADIENT(0.0001,0.4,0.01,1000,0.001) | 926724.381089
  ```

- **Method:** It uses the KTA correlation.

### `KOZENY_CARMAN_PRESSURE_GRADIENT`

- **In plain words:** Tells you the pressure loss for each metre of a packed bed when the flow is slow.

- **Call:** `=FLUIDPARTICLES.KOZENY_CARMAN_PRESSURE_GRADIENT(diameter, voidage, velocity, rho_fluid, mu)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `diameter` | number (one cell or value) | m | Particle diameter | finite, > 0 |
  | `voidage` | number (one cell or value) | dimensionless | Bed voidage | 0 < voidage < 1 |
  | `velocity` | number (one cell or value) | m/s | Superficial velocity | finite |
  | `rho_fluid` | number (one cell or value) | kg/m^3 | Fluid density | finite, > 0 |
  | `mu` | number (one cell or value) | Pa s | Dynamic viscosity | finite, > 0 |

- **Result:** one number: Pressure gradient (Pa/m). It is not a struct: it is one cell value.
- **Errors:**
  - An input is not finite or is out of its limits (cell shows `#NUM!`).
  - The bed Reynolds number is above 10 (`OutOfRange`, named `velocity`).
  - To correct it, change the input that the cause names so that it is inside its limits.
- **Example:**

  ```text
  =FLUIDPARTICLES.KOZENY_CARMAN_PRESSURE_GRADIENT(0.0001,0.4,0.001,1000,0.001) | 101250.000000
  ```

- **Method:** It uses the Kozeny-Carman equation, which holds for slow flow.

### `ERGUN_SUPERFICIAL_VELOCITY`

- **In plain words:** Tells you how fast the fluid can flow through a packed bed for a pressure loss that you allow.

- **Call:** `=FLUIDPARTICLES.ERGUN_SUPERFICIAL_VELOCITY(diameter, voidage, gradient, rho_fluid, mu)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `diameter` | number (one cell or value) | m | Particle diameter | finite, > 0 |
  | `voidage` | number (one cell or value) | dimensionless | Bed voidage | 0 < voidage < 1 |
  | `gradient` | number (one cell or value) | Pa/m | Pressure gradient | finite |
  | `rho_fluid` | number (one cell or value) | kg/m^3 | Fluid density | finite, > 0 |
  | `mu` | number (one cell or value) | Pa s | Dynamic viscosity | finite, > 0 |

- **Result:** one number: Velocity (m/s). It is not a struct: it is one cell value.
- **Errors:**
  - An input is not finite or is out of its limits (cell shows `#NUM!`).
  - To correct it, change the input that the cause names so that it is inside its limits.
- **Example:**

  ```text
  =FLUIDPARTICLES.ERGUN_SUPERFICIAL_VELOCITY(0.0001,0.4,5000,1000,0.001) | 0.0000592524326050
  ```

- **Method:** It solves the Ergun equation for the speed.

### `STOKES_TERMINAL_VELOCITY`

- **In plain words:** Tells you how fast a small particle falls in a thick fluid. It is the quick closed formula for slow flow.

- **Call:** `=FLUIDPARTICLES.STOKES_TERMINAL_VELOCITY(diameter, rho_particle, rho_fluid, mu, g)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `diameter` | number (one cell or value) | m | Particle diameter | finite, > 0 |
  | `rho_particle` | number (one cell or value) | kg/m^3 | Particle density | finite, > 0 |
  | `rho_fluid` | number (one cell or value) | kg/m^3 | Fluid density | finite, > 0 |
  | `mu` | number (one cell or value) | Pa s | Dynamic viscosity | finite, > 0 |
  | `g` | number (one cell or value) | m/s^2 | Gravity | finite, > 0 |

- **Result:** one number: Velocity (m/s). It is not a struct: it is one cell value.
- **Errors:**
  - An input is not finite, or is 0 or less (cell shows `#NUM!`).
  - The particle Reynolds number of the answer is above 1 (`OutOfRange`, named `diameter`).
  - To correct it, change the input that the cause names so that it is inside its limits.
- **Example:**

  ```text
  =FLUIDPARTICLES.STOKES_TERMINAL_VELOCITY(0.0001,2650,1000,0.001,9.81) | 0.00899250000000
  ```

- **Method:** It uses the Stokes formula: gravity times diameter squared times the density difference, divided by 18 times the viscosity.

### `HAIDER_LEVENSPIEL_SHAPE_DRAG_COEFFICIENT`

- **In plain words:** Gives the drag on a grain that is not round, when you know its sphericity.

- **Call:** `=FLUIDPARTICLES.HAIDER_LEVENSPIEL_SHAPE_DRAG_COEFFICIENT(re, sphericity)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | number (one cell or value) | dimensionless | Particle Reynolds number | finite, > 0 |
  | `sphericity` | number (one cell or value) | dimensionless | Sphericity | 0 < sphericity <= 1 |

- **Result:** one number: Drag coefficient (dimensionless). It is not a struct: it is one cell value.
- **Errors:**
  - `re` or `sphericity` is not finite, or is 0 or less, or `sphericity` is above 1 (cell shows `#NUM!`).
  - `re` is above 2.6e5 (cell shows `#VALUE!`).
  - `sphericity` is below 0.026 (cell shows `#VALUE!`).
  - The result is too large for the number type (cell shows `#NUM!`).
  - To correct it, change the input that the cause names so that it is inside its limits.
- **Example:**

  ```text
  =FLUIDPARTICLES.HAIDER_LEVENSPIEL_SHAPE_DRAG_COEFFICIENT(100,0.8) | 1.30169709094
  ```

- **Method:** It uses a published curve fit that has the sphericity as a parameter.

### `GANSER_DRAG_COEFFICIENT`

- **In plain words:** Gives the drag on a grain of about equal size in all directions (such as a cube or a rounded stone), when you know its sphericity.

- **Call:** `=FLUIDPARTICLES.GANSER_DRAG_COEFFICIENT(re, sphericity)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | number (one cell or value) | dimensionless | Particle Reynolds number | finite, > 0 |
  | `sphericity` | number (one cell or value) | dimensionless | Sphericity | 0 < sphericity <= 1 |

- **Result:** one number: Drag coefficient (dimensionless). It is not a struct: it is one cell value.
- **Errors:**
  - `re` or `sphericity` is not finite, or is 0 or less, or `sphericity` is above 1 (cell shows `#NUM!`).
  - `re` is above 1e5 (cell shows `#VALUE!`).
  - `sphericity` is below 0.1 (cell shows `#VALUE!`).
  - The result is too large for the number type (cell shows `#NUM!`).
  - To correct it, change the input that the cause names so that it is inside its limits.
- **Example:**

  ```text
  =FLUIDPARTICLES.GANSER_DRAG_COEFFICIENT(100,0.8) | 1.52040323055
  ```

- **Method:** It uses a published curve fit for isometric particles.

### `DRAG_COEFFICIENT`

- **In plain words:** Gives the drag coefficient with the law that you choose. Use it when the law is a setting of your program.

- **Call:** `=FLUIDPARTICLES.DRAG_COEFFICIENT(law, sphericity, re)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `law` | number (one cell or value) | number of the LAW table | Drag law code | - |
  | `sphericity` | number (one cell or value) | dimensionless | Sphericity | 0 < sphericity <= 1 |
  | `re` | number (one cell or value) | dimensionless | Particle Reynolds number | finite, > 0 |

- **Result:** one number: Drag coefficient (dimensionless). It is not a struct: it is one cell value.
- **Errors:**
  - An input is not valid for the law (cell shows `#NUM!`).
  - An input is outside the range of the law (cell shows `#VALUE!`).
  - `law` is not a code of the table (cell shows `#NUM!`).
  - To correct it, change the input that the cause names so that it is inside its limits.
- **Example:**

  ```text
  =FLUIDPARTICLES.DRAG_COEFFICIENT(2,1,100) | 1.09173109109
  ```

- **Method:** It calls the function of the law that you choose.

### `SETTLING_VELOCITY`

- **In plain words:** Tells you how fast a particle falls at a steady speed, with the drag law that you choose.

- **Call:** `=FLUIDPARTICLES.SETTLING_VELOCITY(law, sphericity, diameter, rho_particle, rho_fluid, mu, g)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `law` | number (one cell or value) | number of the LAW table | Drag law code | - |
  | `sphericity` | number (one cell or value) | dimensionless | Sphericity | 0 < sphericity <= 1 |
  | `diameter` | number (one cell or value) | m | Particle diameter | finite, > 0 |
  | `rho_particle` | number (one cell or value) | kg/m^3 | Particle density | finite, > 0 |
  | `rho_fluid` | number (one cell or value) | kg/m^3 | Fluid density | finite, > 0 |
  | `mu` | number (one cell or value) | Pa s | Dynamic viscosity | finite, > 0 |
  | `g` | number (one cell or value) | m/s^2 | Gravity | finite, > 0 |

- **Result:** one number: Velocity (m/s). It is not a struct: it is one cell value.
- **Errors:**
  - An input is not valid (cell shows `#NUM!`).
  - The answer is outside the range of the law (cell shows `#VALUE!`).
  - `law` is not a code of the table (cell shows `#NUM!`).
  - To correct it, change the input that the cause names so that it is inside its limits.
- **Example:**

  ```text
  =FLUIDPARTICLES.SETTLING_VELOCITY(2,1,0.0001,2650,1000,0.001,9.81) | 0.00796963582293
  ```

- **Method:** It runs the terminal velocity solver with the drag function of the law.

---

### `TERMINAL_REYNOLDS_NUMBER`

- **In plain words:** Finds the Reynolds number of a particle that falls at its steady speed. Use it when you pick the drag law yourself.

- **Call:** `=FLUIDPARTICLES.TERMINAL_REYNOLDS_NUMBER(law, sphericity, ar, re_max)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `law` | number (one cell or value) | number of the LAW table | Drag law code | - |
  | `sphericity` | number (one cell or value) | dimensionless | Sphericity | 0 < sphericity <= 1 |
  | `ar` | number (one cell or value) | dimensionless | Archimedes number | finite, > 0 |
  | `re_max` | number (one cell or value) | dimensionless | Upper search bound of the Reynolds number | finite, > 0 |

- **Result:** one number: Reynolds number (dimensionless). It is not a struct: it is one cell value.
- **Errors:**
  - `ar` or `re_max` is not valid (cell shows `#NUM!`).
  - The answer is above `re_max` (cell shows `#VALUE!`).
  - `law` is not a code of the table (cell shows `#NUM!`).
  - The drag law gives an error: the cell shows the same error as the drag function of that law.
  - To correct it, change the input that the cause names so that it is inside its limits.
- **Example:**

  ```text
  =FLUIDPARTICLES.TERMINAL_REYNOLDS_NUMBER(2,1,1000,1000) | 23.8775013697
  ```

- **Method:** It solves the balance of gravity and drag by bracketing and bisection.

### `TERMINAL_VELOCITY`

- **In plain words:** Tells you how fast a particle falls at a steady speed in a fluid, with the drag law that you give. Use it for sand in water, dust in air and similar jobs.

- **Call:** `=FLUIDPARTICLES.TERMINAL_VELOCITY(law, sphericity, diameter, rho_particle, rho_fluid, mu, g, re_max)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `law` | number (one cell or value) | number of the LAW table | Drag law code | - |
  | `sphericity` | number (one cell or value) | dimensionless | Sphericity | 0 < sphericity <= 1 |
  | `diameter` | number (one cell or value) | m | Particle diameter | finite, > 0 |
  | `rho_particle` | number (one cell or value) | kg/m^3 | Particle density | finite, > 0 |
  | `rho_fluid` | number (one cell or value) | kg/m^3 | Fluid density | finite, > 0 |
  | `mu` | number (one cell or value) | Pa s | Dynamic viscosity | finite, > 0 |
  | `g` | number (one cell or value) | m/s^2 | Gravity | finite, > 0 |
  | `re_max` | number (one cell or value) | dimensionless | Upper search bound of the Reynolds number | finite, > 0 |

- **Result:** one number: Velocity (m/s). It is not a struct: it is one cell value.
- **Errors:**
  - An input is not finite, or is 0 or less (cell shows `#NUM!`).
  - The answer is above `re_max` (cell shows `#VALUE!`).
  - `law` is not a code of the table (cell shows `#NUM!`).
  - The drag law gives an error: the cell shows the same error as the drag function of that law.
  - To correct it, change the input that the cause names so that it is inside its limits.
- **Example:**

  ```text
  =FLUIDPARTICLES.TERMINAL_VELOCITY(2,1,0.0001,2650,1000,0.001,9.81,100000) | 0.00796963582293
  ```

- **Method:** It finds the Reynolds number from the force balance, then turns it into a speed.

### `STOKES_RELAXATION_TIME`

- **In plain words:** Tells you how long a particle needs to adjust to a new fluid speed. A short time means that it follows the fluid fast.

- **Call:** `=FLUIDPARTICLES.STOKES_RELAXATION_TIME(diameter, rho_particle, mu)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `diameter` | number (one cell or value) | m | Particle diameter | finite, > 0 |
  | `rho_particle` | number (one cell or value) | kg/m^3 | Particle density | finite, > 0 |
  | `mu` | number (one cell or value) | Pa s | Dynamic viscosity | finite, > 0 |

- **Result:** one number: Time (s). It is not a struct: it is one cell value.
- **Errors:**
  - An input is not finite, or is 0 or less (cell shows `#NUM!`).
  - To correct it, change the input that the cause names so that it is inside its limits.
- **Example:**

  ```text
  =FLUIDPARTICLES.STOKES_RELAXATION_TIME(0.0001,2650,0.001) | 0.00147222222222
  ```

- **Method:** It uses the Stokes formula: density times diameter squared, divided by 18 times the viscosity.

### `STOKES_TRANSIENT_VELOCITY`

- **In plain words:** Tells you how fast a particle moves some time after it starts to fall or to slow down.

- **Call:** `=FLUIDPARTICLES.STOKES_TRANSIENT_VELOCITY(time, tau, v0, v_terminal)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `time` | number (one cell or value) | s | Time | finite, >= 0 |
  | `tau` | number (one cell or value) | s | Relaxation time | finite, > 0 |
  | `v0` | number (one cell or value) | m/s | Initial velocity | finite |
  | `v_terminal` | number (one cell or value) | m/s | Terminal velocity | finite |

- **Result:** one number: Velocity (m/s). It is not a struct: it is one cell value.
- **Errors:**
  - An input is not finite, `time` is negative, or `tau` is 0 or less (cell shows `#NUM!`).
  - To correct it, change the input that the cause names so that it is inside its limits.
- **Example:**

  ```text
  =FLUIDPARTICLES.STOKES_TRANSIENT_VELOCITY(0.01,0.0056,0,0.01) | 0.00832322751248
  ```

- **Method:** The speed moves from `v0` to `v_terminal` with an exponential decay.

### `STOKES_TRANSIENT_DISTANCE`

- **In plain words:** Tells you how far a particle has moved some time after it starts to fall or to slow down.

- **Call:** `=FLUIDPARTICLES.STOKES_TRANSIENT_DISTANCE(time, tau, v0, v_terminal)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `time` | number (one cell or value) | s | Time | finite, >= 0 |
  | `tau` | number (one cell or value) | s | Relaxation time | finite, > 0 |
  | `v0` | number (one cell or value) | m/s | Initial velocity | finite |
  | `v_terminal` | number (one cell or value) | m/s | Terminal velocity | finite |

- **Result:** one number: Distance (m). It is not a struct: it is one cell value.
- **Errors:**
  - An input is not finite, `time` is negative, or `tau` is 0 or less (cell shows `#NUM!`).
  - To correct it, change the input that the cause names so that it is inside its limits.
- **Example:**

  ```text
  =FLUIDPARTICLES.STOKES_TRANSIENT_DISTANCE(0.01,0.0056,0,0.01) | 0.0000533899259301
  ```

- **Method:** It adds up the speed over time in closed form.

### `POWER_LAW_PARTICLE_REYNOLDS_NUMBER`

- **In plain words:** Tells how a power-law fluid, such as a paint or a slurry, flows around a particle.

- **Call:** `=FLUIDPARTICLES.POWER_LAW_PARTICLE_REYNOLDS_NUMBER(velocity, diameter, rho_fluid, consistency, flow_index)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `velocity` | number (one cell or value) | m/s | Relative velocity | finite |
  | `diameter` | number (one cell or value) | m | Particle diameter | finite, > 0 |
  | `rho_fluid` | number (one cell or value) | kg/m^3 | Fluid density | finite, > 0 |
  | `consistency` | number (one cell or value) | Pa s^n | Consistency index of the power law | finite, > 0 |
  | `flow_index` | number (one cell or value) | dimensionless | Flow behaviour index | finite, > 0 |

- **Result:** one number: Reynolds number (dimensionless). It is not a struct: it is one cell value.
- **Errors:**
  - An input is not finite or is not valid (cell shows `#NUM!`).
  - An input is outside the range of the method (cell shows `#VALUE!`).
  - The result is too large for the number type (cell shows `#NUM!`).
  - To correct it, change the input that the cause names so that it is inside its limits.
- **Example:**

  ```text
  =FLUIDPARTICLES.POWER_LAW_PARTICLE_REYNOLDS_NUMBER(0.01,0.002,1000,0.5,0.6) | 0.0761461575486
  ```

- **Method:** It uses the size of the velocity in the power-law form of the Reynolds number.

### `POWER_LAW_DRAG_COEFFICIENT_AMU`

- **In plain words:** Gives the drag on a sphere that moves very slowly through a power-law fluid.

- **Call:** `=FLUIDPARTICLES.POWER_LAW_DRAG_COEFFICIENT_AMU(re, flow_index)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | number (one cell or value) | dimensionless | Particle Reynolds number of a power-law fluid | 0 < re <= 1 |
  | `flow_index` | number (one cell or value) | dimensionless | Flow behaviour index | 0.1 <= flow_index <= 1 |

- **Result:** one number: Drag coefficient (dimensionless). It is not a struct: it is one cell value.
- **Errors:**
  - An input is not finite or is not valid (cell shows `#NUM!`).
  - An input is outside the range of the method (cell shows `#VALUE!`).
  - The result is too large for the number type (cell shows `#NUM!`).
  - To correct it, change the input that the cause names so that it is inside its limits.
- **Example:**

  ```text
  =FLUIDPARTICLES.POWER_LAW_DRAG_COEFFICIENT_AMU(0.5,0.5) | 78.5257494395
  ```

- **Method:** It multiplies the Stokes value by a correction factor for the flow index.

### `POWER_LAW_DRAG_COEFFICIENT_KMY`

- **In plain words:** Gives the same drag with a second published correction, so you can compare.

- **Call:** `=FLUIDPARTICLES.POWER_LAW_DRAG_COEFFICIENT_KMY(re, flow_index)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | number (one cell or value) | dimensionless | Particle Reynolds number of a power-law fluid | 0 < re <= 1 |
  | `flow_index` | number (one cell or value) | dimensionless | Flow behaviour index | 0.1 <= flow_index <= 1 |

- **Result:** one number: Drag coefficient (dimensionless). It is not a struct: it is one cell value.
- **Errors:**
  - An input is not finite or is not valid (cell shows `#NUM!`).
  - An input is outside the range of the method (cell shows `#VALUE!`).
  - The result is too large for the number type (cell shows `#NUM!`).
  - To correct it, change the input that the cause names so that it is inside its limits.
- **Example:**

  ```text
  =FLUIDPARTICLES.POWER_LAW_DRAG_COEFFICIENT_KMY(0.5,0.5) | 92.6516105119
  ```

- **Method:** It multiplies the Stokes value by a second correction factor for the flow index.

### `POWER_LAW_TERMINAL_VELOCITY_AMU`

- **In plain words:** Tells how fast a small particle sinks in a power-law fluid.

- **Call:** `=FLUIDPARTICLES.POWER_LAW_TERMINAL_VELOCITY_AMU(diameter, rho_particle, rho_fluid, consistency, flow_index, g)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `diameter` | number (one cell or value) | m | Particle diameter | finite, > 0 |
  | `rho_particle` | number (one cell or value) | kg/m^3 | Particle density | finite, >= rho_fluid |
  | `rho_fluid` | number (one cell or value) | kg/m^3 | Fluid density | finite, > 0 |
  | `consistency` | number (one cell or value) | Pa s^n | Consistency index of the power law | finite, > 0 |
  | `flow_index` | number (one cell or value) | dimensionless | Flow behaviour index | 0.1 <= flow_index <= 1 |
  | `g` | number (one cell or value) | m/s^2 | Gravity | finite, > 0 |

- **Result:** one number: Velocity (m/s). It is not a struct: it is one cell value.
- **Errors:**
  - An input is not finite or is not valid (cell shows `#NUM!`).
  - An input is outside the range of the method (cell shows `#VALUE!`).
  - The result is too large for the number type (cell shows `#NUM!`).
  - To correct it, change the input that the cause names so that it is inside its limits.
- **Example:**

  ```text
  =FLUIDPARTICLES.POWER_LAW_TERMINAL_VELOCITY_AMU(0.001,2500,1000,1,0.5,9.81) | 0.000249708782706
  ```

- **Method:** It solves the balance of weight and drag in closed form. The Reynolds number must be 1 or less.

### `POWER_LAW_TERMINAL_VELOCITY_KMY`

- **In plain words:** Tells how fast a small particle sinks, with the second correction factor.

- **Call:** `=FLUIDPARTICLES.POWER_LAW_TERMINAL_VELOCITY_KMY(diameter, rho_particle, rho_fluid, consistency, flow_index, g)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `diameter` | number (one cell or value) | m | Particle diameter | finite, > 0 |
  | `rho_particle` | number (one cell or value) | kg/m^3 | Particle density | finite, >= rho_fluid |
  | `rho_fluid` | number (one cell or value) | kg/m^3 | Fluid density | finite, > 0 |
  | `consistency` | number (one cell or value) | Pa s^n | Consistency index of the power law | finite, > 0 |
  | `flow_index` | number (one cell or value) | dimensionless | Flow behaviour index | 0.1 <= flow_index <= 1 |
  | `g` | number (one cell or value) | m/s^2 | Gravity | finite, > 0 |

- **Result:** one number: Velocity (m/s). It is not a struct: it is one cell value.
- **Errors:**
  - An input is not finite or is not valid (cell shows `#NUM!`).
  - An input is outside the range of the method (cell shows `#VALUE!`).
  - The result is too large for the number type (cell shows `#NUM!`).
  - To correct it, change the input that the cause names so that it is inside its limits.
- **Example:**

  ```text
  =FLUIDPARTICLES.POWER_LAW_TERMINAL_VELOCITY_KMY(0.001,2500,1000,1,0.5,9.81) | 0.000179370926655
  ```

- **Method:** It solves the balance of weight and drag in closed form. The Reynolds number must be 1 or less.

### `GRAVITY_YIELD_NUMBER`

- **In plain words:** Compares the yield stress of a fluid with the weight of a particle in it.

- **Call:** `=FLUIDPARTICLES.GRAVITY_YIELD_NUMBER(yield_stress, diameter, rho_particle, rho_fluid, g)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `yield_stress` | number (one cell or value) | Pa | Yield stress | finite, >= 0 |
  | `diameter` | number (one cell or value) | m | Particle diameter | finite, > 0 |
  | `rho_particle` | number (one cell or value) | kg/m^3 | Particle density | finite, > 0, not equal to rho_fluid |
  | `rho_fluid` | number (one cell or value) | kg/m^3 | Fluid density | finite, > 0 |
  | `g` | number (one cell or value) | m/s^2 | Gravity | finite, > 0 |

- **Result:** one number: Yield number (dimensionless). It is not a struct: it is one cell value.
- **Errors:**
  - An input is not finite or is not valid (cell shows `#NUM!`).
  - An input is outside the range of the method (cell shows `#VALUE!`).
  - The result is too large for the number type (cell shows `#NUM!`).
  - To correct it, change the input that the cause names so that it is inside its limits.
- **Example:**

  ```text
  =FLUIDPARTICLES.GRAVITY_YIELD_NUMBER(5,0.01,2500,1000,9.81) | 0.0339789330615
  ```

- **Method:** It divides the yield stress by gravity, diameter and the density difference.

### `EOTVOS_NUMBER`

- **In plain words:** Compares gravity with surface tension for a bubble or a drop.

- **Call:** `=FLUIDPARTICLES.EOTVOS_NUMBER(diameter, rho_particle, rho_fluid, surface_tension, g)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `diameter` | number (one cell or value) | m | Particle diameter | finite, > 0 |
  | `rho_particle` | number (one cell or value) | kg/m^3 | Particle density | finite, > 0 |
  | `rho_fluid` | number (one cell or value) | kg/m^3 | Fluid density | finite, > 0 |
  | `surface_tension` | number (one cell or value) | N/m | Surface tension | finite, > 0 |
  | `g` | number (one cell or value) | m/s^2 | Gravity | finite, > 0 |

- **Result:** one number: Eotvos number (dimensionless). It is not a struct: it is one cell value.
- **Errors:**
  - An input is not finite or is not valid (cell shows `#NUM!`).
  - An input is outside the range of the method (cell shows `#VALUE!`).
  - The result is too large for the number type (cell shows `#NUM!`).
  - To correct it, change the input that the cause names so that it is inside its limits.
- **Example:**

  ```text
  =FLUIDPARTICLES.EOTVOS_NUMBER(0.004,1.2,998,0.072,9.81) | 2.17302400000
  ```

- **Method:** It uses the size of the density difference.

### `MORTON_NUMBER`

- **In plain words:** Describes the fluids around a bubble or a drop with one number.

- **Call:** `=FLUIDPARTICLES.MORTON_NUMBER(rho_particle, rho_fluid, mu, surface_tension, g)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `rho_particle` | number (one cell or value) | kg/m^3 | Particle density | finite, > 0 |
  | `rho_fluid` | number (one cell or value) | kg/m^3 | Fluid density | finite, > 0 |
  | `mu` | number (one cell or value) | Pa s | Dynamic viscosity | finite, > 0 |
  | `surface_tension` | number (one cell or value) | N/m | Surface tension | finite, > 0 |
  | `g` | number (one cell or value) | m/s^2 | Gravity | finite, > 0 |

- **Result:** one number: Morton number (dimensionless). It is not a struct: it is one cell value.
- **Errors:**
  - An input is not finite or is not valid (cell shows `#NUM!`).
  - An input is outside the range of the method (cell shows `#VALUE!`).
  - The result is too large for the number type (cell shows `#NUM!`).
  - To correct it, change the input that the cause names so that it is inside its limits.
- **Example:**

  ```text
  =FLUIDPARTICLES.MORTON_NUMBER(1.2,998,0.001,0.072,9.81) | 2.63037982494e-11
  ```

- **Method:** It uses the size of the density difference.

### `MENDELSON_BUBBLE_VELOCITY`

- **In plain words:** Estimates how fast a bubble rises.

- **Call:** `=FLUIDPARTICLES.MENDELSON_BUBBLE_VELOCITY(diameter, rho_fluid, surface_tension, g)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `diameter` | number (one cell or value) | m | Particle diameter | finite, > 0 |
  | `rho_fluid` | number (one cell or value) | kg/m^3 | Fluid density | finite, > 0 |
  | `surface_tension` | number (one cell or value) | N/m | Surface tension | finite, > 0 |
  | `g` | number (one cell or value) | m/s^2 | Gravity | finite, > 0 |

- **Result:** one number: Velocity (m/s). It is not a struct: it is one cell value.
- **Errors:**
  - An input is not finite or is not valid (cell shows `#NUM!`).
  - An input is outside the range of the method (cell shows `#VALUE!`).
  - The result is too large for the number type (cell shows `#NUM!`).
  - To correct it, change the input that the cause names so that it is inside its limits.
- **Example:**

  ```text
  =FLUIDPARTICLES.MENDELSON_BUBBLE_VELOCITY(0.002,998,0.072,9.81) | 0.286276594533
  ```

- **Method:** It treats the bubble like a wave on a liquid surface.

### `DAVIES_TAYLOR_BUBBLE_VELOCITY`

- **In plain words:** Tells how fast a large bubble with a round cap rises.

- **Call:** `=FLUIDPARTICLES.DAVIES_TAYLOR_BUBBLE_VELOCITY(curvature_radius, g)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `curvature_radius` | number (one cell or value) | m | Radius of curvature of the cap | finite, > 0 |
  | `g` | number (one cell or value) | m/s^2 | Gravity | finite, > 0 |

- **Result:** one number: Velocity (m/s). It is not a struct: it is one cell value.
- **Errors:**
  - An input is not finite or is not valid (cell shows `#NUM!`).
  - An input is outside the range of the method (cell shows `#VALUE!`).
  - The result is too large for the number type (cell shows `#NUM!`).
  - To correct it, change the input that the cause names so that it is inside its limits.
- **Example:**

  ```text
  =FLUIDPARTICLES.DAVIES_TAYLOR_BUBBLE_VELOCITY(0.002,9.81) | 0.0933809402394
  ```

- **Method:** It takes two thirds of the root of gravity times the radius.

### `BUBBLE_DRAG_COEFFICIENT_TOMIYAMA_CLEAN`

- **In plain words:** Gives the drag on a bubble in very clean liquid.

- **Call:** `=FLUIDPARTICLES.BUBBLE_DRAG_COEFFICIENT_TOMIYAMA_CLEAN(re, eotvos)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | number (one cell or value) | dimensionless | Bubble Reynolds number | finite, > 0 |
  | `eotvos` | number (one cell or value) | dimensionless | Eotvos number | finite, >= 0 |

- **Result:** one number: Drag coefficient (dimensionless). It is not a struct: it is one cell value.
- **Errors:**
  - An input is not finite or is not valid (cell shows `#NUM!`).
  - An input is outside the range of the method (cell shows `#VALUE!`).
  - The result is too large for the number type (cell shows `#NUM!`).
  - To correct it, change the input that the cause names so that it is inside its limits.
- **Example:**

  ```text
  =FLUIDPARTICLES.BUBBLE_DRAG_COEFFICIENT_TOMIYAMA_CLEAN(100,1) | 0.533333333333
  ```

- **Method:** It takes the larger of a viscous value and a shape value.

### `BUBBLE_DRAG_COEFFICIENT_TOMIYAMA_CONTAMINATED`

- **In plain words:** Gives the drag on a bubble in liquid that is not clean.

- **Call:** `=FLUIDPARTICLES.BUBBLE_DRAG_COEFFICIENT_TOMIYAMA_CONTAMINATED(re, eotvos)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | number (one cell or value) | dimensionless | Bubble Reynolds number | finite, > 0 |
  | `eotvos` | number (one cell or value) | dimensionless | Eotvos number | finite, >= 0 |

- **Result:** one number: Drag coefficient (dimensionless). It is not a struct: it is one cell value.
- **Errors:**
  - An input is not finite or is not valid (cell shows `#NUM!`).
  - An input is outside the range of the method (cell shows `#VALUE!`).
  - The result is too large for the number type (cell shows `#NUM!`).
  - To correct it, change the input that the cause names so that it is inside its limits.
- **Example:**

  ```text
  =FLUIDPARTICLES.BUBBLE_DRAG_COEFFICIENT_TOMIYAMA_CONTAMINATED(100,1) | 1.09173109109
  ```

- **Method:** It takes the larger of a viscous value and a shape value.

### `DISTORTED_DRAG_COEFFICIENT_ISHII_ZUBER`

- **In plain words:** Gives the drag on a bubble or drop that is not round.

- **Call:** `=FLUIDPARTICLES.DISTORTED_DRAG_COEFFICIENT_ISHII_ZUBER(eotvos)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `eotvos` | number (one cell or value) | dimensionless | Eotvos number | finite, > 0 |

- **Result:** one number: Drag coefficient (dimensionless). It is not a struct: it is one cell value.
- **Errors:**
  - An input is not finite or is not valid (cell shows `#NUM!`).
  - An input is outside the range of the method (cell shows `#VALUE!`).
  - The result is too large for the number type (cell shows `#NUM!`).
  - To correct it, change the input that the cause names so that it is inside its limits.
- **Example:**

  ```text
  =FLUIDPARTICLES.DISTORTED_DRAG_COEFFICIENT_ISHII_ZUBER(0.5) | 0.471404520791
  ```

- **Method:** It takes two thirds of the root of the Eotvos number.

### `GRACE_TERMINAL_VELOCITY`

- **In plain words:** Tells how fast a bubble rises or a drop falls in a liquid.

- **Call:** `=FLUIDPARTICLES.GRACE_TERMINAL_VELOCITY(diameter, rho_particle, rho_fluid, mu, surface_tension, g)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `diameter` | number (one cell or value) | m | Particle diameter | finite, > 0 |
  | `rho_particle` | number (one cell or value) | kg/m^3 | Particle density | finite, > 0 |
  | `rho_fluid` | number (one cell or value) | kg/m^3 | Fluid density | finite, > 0 |
  | `mu` | number (one cell or value) | Pa s | Dynamic viscosity | finite, > 0 |
  | `surface_tension` | number (one cell or value) | N/m | Surface tension | finite, > 0 |
  | `g` | number (one cell or value) | m/s^2 | Gravity | finite, > 0 |

- **Result:** one number: Velocity (m/s). It is not a struct: it is one cell value.
- **Errors:**
  - An input is not finite or is not valid (cell shows `#NUM!`).
  - An input is outside the range of the method (cell shows `#VALUE!`).
  - The result is too large for the number type (cell shows `#NUM!`).
  - To correct it, change the input that the cause names so that it is inside its limits.
- **Example:**

  ```text
  =FLUIDPARTICLES.GRACE_TERMINAL_VELOCITY(0.002,1.2,998,0.001,0.072,9.81) | 0.198524216332
  ```

- **Method:** It uses the Grace correlation. It needs a Morton number below 0.001, an Eotvos number below 40, H above 2 and a Reynolds number above 0.1.

### `RANDOM_BED_VOIDAGE_JESCHAR`

- **In plain words:** Tells what share of a packed tube is empty space.

- **Call:** `=FLUIDPARTICLES.RANDOM_BED_VOIDAGE_JESCHAR(diameter_ratio)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `diameter_ratio` | number (one cell or value) | dimensionless | Particle diameter divided by bed diameter | 0 < diameter_ratio <= 0.5 |

- **Result:** one number: Voidage (dimensionless). It is not a struct: it is one cell value.
- **Errors:**
  - An input is not finite or is not valid (cell shows `#NUM!`).
  - An input is outside the range of the method (cell shows `#VALUE!`).
  - The result is too large for the number type (cell shows `#NUM!`).
  - To correct it, change the input that the cause names so that it is inside its limits.
- **Example:**

  ```text
  =FLUIDPARTICLES.RANDOM_BED_VOIDAGE_JESCHAR(0.1) | 0.409000000000
  ```

- **Method:** It is a straight line in the diameter ratio.

### `RANDOM_BED_VOIDAGE_DIXON`

- **In plain words:** Gives a second estimate of the empty space in a packed tube.

- **Call:** `=FLUIDPARTICLES.RANDOM_BED_VOIDAGE_DIXON(diameter_ratio)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `diameter_ratio` | number (one cell or value) | dimensionless | Particle diameter divided by bed diameter | 0 < diameter_ratio <= 0.5 |

- **Result:** one number: Voidage (dimensionless). It is not a struct: it is one cell value.
- **Errors:**
  - An input is not finite or is not valid (cell shows `#NUM!`).
  - An input is outside the range of the method (cell shows `#VALUE!`).
  - The result is too large for the number type (cell shows `#NUM!`).
  - To correct it, change the input that the cause names so that it is inside its limits.
- **Example:**

  ```text
  =FLUIDPARTICLES.RANDOM_BED_VOIDAGE_DIXON(0.1) | 0.409120000000
  ```

- **Method:** It is a quadratic in the diameter ratio.

### `DI_FELICE_WALL_FACTOR`

- **In plain words:** Tells how much a tube wall slows a falling sphere, by the Di Felice relation.

- **Call:** `=FLUIDPARTICLES.DI_FELICE_WALL_FACTOR(re,wall_ratio)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | number (one cell or value) | dimensionless | Particle Reynolds number | finite, re >= 0 |
  | `wall_ratio` | number (one cell or value) | dimensionless | Particle diameter divided by tube diameter | 0 <= wall_ratio < 1 |

- **Result:** one number: Wall factor (dimensionless). It is not a struct: it is one cell value.
- **Errors:**
  - An input is not finite or is not valid (cell shows `#NUM!`).
  - An input is outside the range of the method (cell shows `#VALUE!`).
  - The result is too large for the number type (cell shows `#NUM!`).
  - To correct it, change the input that the cause names so that it is inside its limits.
- **Example:**

  ```text
  =FLUIDPARTICLES.DI_FELICE_WALL_FACTOR(1,0.1) | 0.801749016904
  ```

- **Method:** Wall factor of a sphere in a tube by the Di Felice relation. See the page of the function in the library for the formula.

### `DIMENSIONLESS_DIAMETER`

- **In plain words:** Gives the particle size in the units of settling theory.

- **Call:** `=FLUIDPARTICLES.DIMENSIONLESS_DIAMETER(diameter,rho_particle,rho_fluid,mu,g)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `diameter` | number (one cell or value) | m | Particle diameter | positive |
  | `rho_particle` | number (one cell or value) | kg/m^3 | Particle density | positive |
  | `rho_fluid` | number (one cell or value) | kg/m^3 | Fluid density | positive |
  | `mu` | number (one cell or value) | Pa s | Fluid dynamic viscosity | positive |
  | `g` | number (one cell or value) | m/s^2 | Gravitational acceleration | positive |

- **Result:** one number: Dimensionless diameter (dimensionless). It is not a struct: it is one cell value.
- **Errors:**
  - An input is not finite or is not valid (cell shows `#NUM!`).
  - An input is outside the range of the method (cell shows `#VALUE!`).
  - The result is too large for the number type (cell shows `#NUM!`).
  - To correct it, change the input that the cause names so that it is inside its limits.
- **Example:**

  ```text
  =FLUIDPARTICLES.DIMENSIONLESS_DIAMETER(0.001,2650,1000,0.001,9.81) | 25.2959494002
  ```

- **Method:** Dimensionless particle diameter d* of settling theory. See the page of the function in the library for the formula.

### `DIMENSIONLESS_VELOCITY`

- **In plain words:** Gives the particle speed in the units of settling theory.

- **Call:** `=FLUIDPARTICLES.DIMENSIONLESS_VELOCITY(velocity,rho_particle,rho_fluid,mu,g)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `velocity` | number (one cell or value) | m/s | Particle velocity | finite, either sign |
  | `rho_particle` | number (one cell or value) | kg/m^3 | Particle density | positive |
  | `rho_fluid` | number (one cell or value) | kg/m^3 | Fluid density | positive |
  | `mu` | number (one cell or value) | Pa s | Fluid dynamic viscosity | positive |
  | `g` | number (one cell or value) | m/s^2 | Gravitational acceleration | positive |

- **Result:** one number: Dimensionless velocity (dimensionless). It is not a struct: it is one cell value.
- **Errors:**
  - An input is not finite or is not valid (cell shows `#NUM!`).
  - An input is outside the range of the method (cell shows `#VALUE!`).
  - The result is too large for the number type (cell shows `#NUM!`).
  - To correct it, change the input that the cause names so that it is inside its limits.
- **Example:**

  ```text
  =FLUIDPARTICLES.DIMENSIONLESS_VELOCITY(0.1,2650,1000,0.001,9.81) | 3.95320208852
  ```

- **Method:** Dimensionless settling velocity v* of settling theory; the sign of the velocity is ignored. See the page of the function in the library for the formula.

### `FERGUSON_CHURCH_DIMENSIONLESS_VELOCITY`

- **In plain words:** Gives the settling speed from the dimensionless diameter by the Ferguson-Church law.

- **Call:** `=FLUIDPARTICLES.FERGUSON_CHURCH_DIMENSIONLESS_VELOCITY(d_star,c1,c2)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d_star` | number (one cell or value) | dimensionless | Dimensionless diameter | nonnegative |
  | `c1` | number (one cell or value) | dimensionless | Shape constant c1 | positive |
  | `c2` | number (one cell or value) | dimensionless | Drag constant c2 | positive |

- **Result:** one number: Dimensionless velocity (dimensionless). It is not a struct: it is one cell value.
- **Errors:**
  - An input is not finite or is not valid (cell shows `#NUM!`).
  - An input is outside the range of the method (cell shows `#VALUE!`).
  - The result is too large for the number type (cell shows `#NUM!`).
  - To correct it, change the input that the cause names so that it is inside its limits.
- **Example:**

  ```text
  =FLUIDPARTICLES.FERGUSON_CHURCH_DIMENSIONLESS_VELOCITY(1,18,1) | 0.0530053351778
  ```

- **Method:** Dimensionless settling velocity by the Ferguson-Church law. See the page of the function in the library for the formula.

### `FRANCIS_WALL_FACTOR`

- **In plain words:** Tells how much a tube wall slows a falling sphere, by the Francis relation.

- **Call:** `=FLUIDPARTICLES.FRANCIS_WALL_FACTOR(wall_ratio)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `wall_ratio` | number (one cell or value) | dimensionless | Particle diameter divided by tube diameter | 0 <= wall_ratio < 1 |

- **Result:** one number: Wall factor (dimensionless). It is not a struct: it is one cell value.
- **Errors:**
  - An input is not finite or is not valid (cell shows `#NUM!`).
  - An input is outside the range of the method (cell shows `#VALUE!`).
  - The result is too large for the number type (cell shows `#NUM!`).
  - To correct it, change the input that the cause names so that it is inside its limits.
- **Example:**

  ```text
  =FLUIDPARTICLES.FRANCIS_WALL_FACTOR(0.1) | 0.797095028377
  ```

- **Method:** Wall factor of a sphere in a tube by the Francis relation. See the page of the function in the library for the formula.

### `HABERMAN_SAYRE_WALL_FACTOR`

- **In plain words:** Tells how much a tube wall slows a falling sphere, by the Haberman-Sayre relation.

- **Call:** `=FLUIDPARTICLES.HABERMAN_SAYRE_WALL_FACTOR(wall_ratio)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `wall_ratio` | number (one cell or value) | dimensionless | Particle diameter divided by tube diameter | 0 <= wall_ratio < 1 |

- **Result:** one number: Wall factor (dimensionless). It is not a struct: it is one cell value.
- **Errors:**
  - An input is not finite or is not valid (cell shows `#NUM!`).
  - An input is outside the range of the method (cell shows `#VALUE!`).
  - The result is too large for the number type (cell shows `#NUM!`).
  - To correct it, change the input that the cause names so that it is inside its limits.
- **Example:**

  ```text
  =FLUIDPARTICLES.HABERMAN_SAYRE_WALL_FACTOR(0.1) | 0.791576162689
  ```

- **Method:** Wall factor of a sphere in a tube by the Haberman-Sayre relation. See the page of the function in the library for the formula.

### `HADAMARD_RYBCZYNSKI_DRAG_COEFFICIENT`

- **In plain words:** Gives the drag of a bubble or a drop in slow flow.

- **Call:** `=FLUIDPARTICLES.HADAMARD_RYBCZYNSKI_DRAG_COEFFICIENT(re,viscosity_ratio)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | number (one cell or value) | dimensionless | Particle Reynolds number | 0 < re <= 1 |
  | `viscosity_ratio` | number (one cell or value) | dimensionless | Internal to external dynamic viscosity ratio | nonnegative |

- **Result:** one number: Drag coefficient (dimensionless). It is not a struct: it is one cell value.
- **Errors:**
  - An input is not finite or is not valid (cell shows `#NUM!`).
  - An input is outside the range of the method (cell shows `#VALUE!`).
  - The result is too large for the number type (cell shows `#NUM!`).
  - To correct it, change the input that the cause names so that it is inside its limits.
- **Example:**

  ```text
  =FLUIDPARTICLES.HADAMARD_RYBCZYNSKI_DRAG_COEFFICIENT(0.5,0) | 32.0000000000
  ```

- **Method:** Drag coefficient of a fluid sphere by the Hadamard-Rybczynski relation. See the page of the function in the library for the formula.

### `HADAMARD_RYBCZYNSKI_FACTOR`

- **In plain words:** Gives how much a moving inside surface lowers the drag of a bubble or a drop.

- **Call:** `=FLUIDPARTICLES.HADAMARD_RYBCZYNSKI_FACTOR(viscosity_ratio)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `viscosity_ratio` | number (one cell or value) | dimensionless | Internal to external dynamic viscosity ratio | nonnegative |

- **Result:** one number: Viscosity factor (dimensionless). It is not a struct: it is one cell value.
- **Errors:**
  - An input is not finite or is not valid (cell shows `#NUM!`).
  - An input is outside the range of the method (cell shows `#VALUE!`).
  - The result is too large for the number type (cell shows `#NUM!`).
  - To correct it, change the input that the cause names so that it is inside its limits.
- **Example:**

  ```text
  =FLUIDPARTICLES.HADAMARD_RYBCZYNSKI_FACTOR(0.5) | 0.777777777778
  ```

- **Method:** Viscosity factor of a fluid sphere by Hadamard-Rybczynski. See the page of the function in the library for the formula.

### `HADAMARD_RYBCZYNSKI_TERMINAL_VELOCITY`

- **In plain words:** Gives the steady rise or fall speed of a bubble or a drop in slow flow.

- **Call:** `=FLUIDPARTICLES.HADAMARD_RYBCZYNSKI_TERMINAL_VELOCITY(diameter,rho_particle,rho_fluid,mu,mu_particle,g)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `diameter` | number (one cell or value) | m | Sphere diameter | positive |
  | `rho_particle` | number (one cell or value) | kg/m^3 | Sphere density | positive |
  | `rho_fluid` | number (one cell or value) | kg/m^3 | Fluid density | positive |
  | `mu` | number (one cell or value) | Pa s | External dynamic viscosity | positive |
  | `mu_particle` | number (one cell or value) | Pa s | Internal dynamic viscosity | nonnegative |
  | `g` | number (one cell or value) | m/s^2 | Gravitational acceleration | positive |

- **Result:** one number: Terminal velocity magnitude (m/s). It is not a struct: it is one cell value.
- **Errors:**
  - An input is not finite or is not valid (cell shows `#NUM!`).
  - An input is outside the range of the method (cell shows `#VALUE!`).
  - The result is too large for the number type (cell shows `#NUM!`).
  - To correct it, change the input that the cause names so that it is inside its limits.
- **Example:**

  ```text
  =FLUIDPARTICLES.HADAMARD_RYBCZYNSKI_TERMINAL_VELOCITY(0.0001,1000.01,1000,0.001,0,9.81) | 8.17499999999e-8
  ```

- **Method:** Terminal velocity of a bubble or drop in the Stokes range by Hadamard-Rybczynski. See the page of the function in the library for the formula.

### `HOLZER_SOMMERFELD_DRAG_COEFFICIENT`

- **In plain words:** Gives the drag of a particle that is not round, from two sphericities.

- **Call:** `=FLUIDPARTICLES.HOLZER_SOMMERFELD_DRAG_COEFFICIENT(re,sphericity,crosswise_sphericity)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | number (one cell or value) | dimensionless | Particle Reynolds number | 0 < re <= 300000 |
  | `sphericity` | number (one cell or value) | dimensionless | Sphericity | 0 < sphericity <= 1 |
  | `crosswise_sphericity` | number (one cell or value) | dimensionless | Crosswise sphericity | 0 < crosswise_sphericity <= 1 |

- **Result:** one number: Drag coefficient (dimensionless). It is not a struct: it is one cell value.
- **Errors:**
  - An input is not finite or is not valid (cell shows `#NUM!`).
  - An input is outside the range of the method (cell shows `#VALUE!`).
  - The result is too large for the number type (cell shows `#NUM!`).
  - To correct it, change the input that the cause names so that it is inside its limits.
- **Example:**

  ```text
  =FLUIDPARTICLES.HOLZER_SOMMERFELD_DRAG_COEFFICIENT(100,0.7,0.6) | 2.00650309187
  ```

- **Method:** Drag coefficient of a non-spherical particle by Holzer-Sommerfeld. See the page of the function in the library for the formula.

### `MUNROE_WALL_FACTOR`

- **In plain words:** Tells how much a tube wall slows a falling sphere, by the Munroe relation.

- **Call:** `=FLUIDPARTICLES.MUNROE_WALL_FACTOR(wall_ratio)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `wall_ratio` | number (one cell or value) | dimensionless | Particle diameter divided by tube diameter | 0 <= wall_ratio < 1 |

- **Result:** one number: Wall factor (dimensionless). It is not a struct: it is one cell value.
- **Errors:**
  - An input is not finite or is not valid (cell shows `#NUM!`).
  - An input is outside the range of the method (cell shows `#VALUE!`).
  - The result is too large for the number type (cell shows `#NUM!`).
  - To correct it, change the input that the cause names so that it is inside its limits.
- **Example:**

  ```text
  =FLUIDPARTICLES.MUNROE_WALL_FACTOR(0.1) | 0.968377223398
  ```

- **Method:** Wall factor of a sphere in a tube by the Munroe relation. See the page of the function in the library for the formula.

### `STOKES_NUMBER`

- **In plain words:** Compares how fast a particle reacts to the flow with the time scale of the flow.

- **Call:** `=FLUIDPARTICLES.STOKES_NUMBER(velocity,diameter,rho_particle,mu,length)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `velocity` | number (one cell or value) | m/s | Flow velocity | finite, either sign |
  | `diameter` | number (one cell or value) | m | Particle diameter | positive |
  | `rho_particle` | number (one cell or value) | kg/m^3 | Particle density | positive |
  | `mu` | number (one cell or value) | Pa s | Fluid dynamic viscosity | positive |
  | `length` | number (one cell or value) | m | Characteristic length | positive |

- **Result:** one number: Stokes number (dimensionless). It is not a struct: it is one cell value.
- **Errors:**
  - An input is not finite or is not valid (cell shows `#NUM!`).
  - An input is outside the range of the method (cell shows `#VALUE!`).
  - The result is too large for the number type (cell shows `#NUM!`).
  - To correct it, change the input that the cause names so that it is inside its limits.
- **Example:**

  ```text
  =FLUIDPARTICLES.STOKES_NUMBER(0.1,0.001,2650,0.001,0.01) | 1.47222222222
  ```

- **Method:** Stokes number of a particle in a flow. See the page of the function in the library for the formula.

### `TRAN_CONG_DRAG_COEFFICIENT`

- **In plain words:** Gives the drag of a particle that is not round, from its area diameter and circularity.

- **Call:** `=FLUIDPARTICLES.TRAN_CONG_DRAG_COEFFICIENT(re,diameter_ratio,circularity)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | number (one cell or value) | dimensionless | Particle Reynolds number | 0 < re <= 1500 |
  | `diameter_ratio` | number (one cell or value) | dimensionless | Area diameter over equal-volume diameter | positive |
  | `circularity` | number (one cell or value) | dimensionless | Circularity | 0 < circularity <= 1 |

- **Result:** one number: Drag coefficient (dimensionless). It is not a struct: it is one cell value.
- **Errors:**
  - An input is not finite or is not valid (cell shows `#NUM!`).
  - An input is outside the range of the method (cell shows `#VALUE!`).
  - The result is too large for the number type (cell shows `#NUM!`).
  - To correct it, change the input that the cause names so that it is inside its limits.
- **Example:**

  ```text
  =FLUIDPARTICLES.TRAN_CONG_DRAG_COEFFICIENT(100,1,1) | 1.09378570680
  ```

- **Method:** Drag coefficient of a non-spherical particle by Tran-Cong. See the page of the function in the library for the formula.

Correlation limits that go beyond the table:

- `HAIDER_LEVENSPIEL_SHAPE_DRAG_COEFFICIENT`: Re <= 260000 and
  sphericity >= 0.026. `GANSER_DRAG_COEFFICIENT`: Re <= 100000 and sphericity >= 0.1.
- Packed-bed velocity and pressure gradient must be >= 0.
  `KTA_PRESSURE_GRADIENT` requires 0.36 <= voidage <= 0.42 and
  1 <= Re' <= 100000. `KOZENY_CARMAN_PRESSURE_GRADIENT` requires Re' <= 10,
  where Re' = rho_fluid velocity diameter / (mu (1 - voidage)).
- `STOKES_TERMINAL_VELOCITY` requires the resulting particle Re <= 1.
  The Archimedes number and terminal solves use the magnitude of the density
  difference and allow equal densities (zero result). Terminal Reynolds ar may
  be zero, despite the stricter description in the generated metadata.
- Dispatch and terminal functions obey the selected law's Re and sphericity
  limits. A terminal root must be <= re_max, and every evaluated drag value must
  lie inside the law's range. The solver does not extrapolate.

Excel has no form for a drag function that you write yourself. Cells use the numeric law codes.

### Particle motion (`basset_history_force`, `particle_trajectory_step`)

Excel does not offer these two functions. Excel goes over the WebAssembly module, which takes a fixed count of plain numbers and gives back one number. `basset_history_force` takes an array of any length. `particle_trajectory_step` gives four numbers and takes a drag callback.
A callback cannot be an Excel function.

## Errors

| Cause | Excel cell |
|---|---|
| An input is invalid or has no finite result, or the law code is wrong | `#NUM!` |
| An input is outside the range of the method, the solver does not converge, or the add-in fails inside | `#VALUE!` |

Hover over an error cell to see `field: reason`. No error maps to `#N/A`. Stokes drag at Re = 0 gives `#NUM!`. At Re = 2 it gives `#VALUE!`, because the value is outside the range. No formula extrapolates or substitutes a value when it fails.

## Number types

The Excel functions use `f64` (double precision) only. Excel itself holds numbers as doubles. Single precision (`f32`) is not available in a cell. The add-in does not round a result: only the page examples show 12 significant digits.

## Accuracy

The [validation report](https://github.com/ricemath/ricemath-fluid-particles/blob/main/docs/validation-report.json) covers 43 functions in f64 and f32.
It checks 4684 reference cases, and 1351 of them are error cases.
The largest error is 39.34 in units of `eps * scale` (`khan_richardson_drag_coefficient`, f64).
Some coefficients come from commonly quoted forms and are not yet checked against their papers.

The add-in calls the same code as the Rust core. A test replays every reference case through the add-in code and checks that each f64 result has the same bits as the Rust result.

## Uncertainty

See also the guide [Numbers with an uncertainty](https://github.com/ricemath/ricemath-fluid-particles/blob/main/docs/guide/numbers-with-an-uncertainty.md).

This section is for readers who have measured inputs with a known standard deviation. The formulas above do not change: an existing formula gives the same value, the same errors and the same result type as before.

A cell holds one number, so the name of a formula cannot also return an uncertainty. Each function that has an uncertain form has a second formula with `_U` at the end. Its arguments are the inputs in the same order as the plain formula, then one standard deviation for each input in the same order. An empty standard deviation cell counts as 0 (an exact input). The result is a row of three cells: value, standard deviation, note.

| Plain formula | Uncertain formula |
|---|---|
| `=FLUIDPARTICLES.STOKES_DRAG_COEFFICIENT(0.5)` | `=FLUIDPARTICLES.STOKES_DRAG_COEFFICIENT_U(0.5,0.0005)` |
| the cell shows `48` | the row shows `48`, `0.048` and an empty note |

The value of the uncertain row has the same bits as the plain result. The standard deviation has the unit of its input; for a temperature it is a difference. A standard deviation of 0 is an exact input, and all inputs exact give a standard deviation of 0. In Excel 365 the row spills into three cells; in older Excel, select three cells and confirm with Ctrl+Shift+Enter.

The note cell is empty. When an input plus or minus two standard deviations leaves its range, the formula still gives the full result and the note cell holds a `near_limit` warning that names the input. A nominal value outside the range is an error, as in the plain formula. A standard deviation that is negative, infinite or not a number shows `#NUM!` and the hover text names `std_dev`. When the result is not available (a jump in the formula inside two standard deviations), the cell shows `#N/A` and the hover text gives the reason.

Every function that has one output returns one row. The functions that take a drag-law code (`DRAG_COEFFICIENT`, `SETTLING_VELOCITY`, `TERMINAL_REYNOLDS_NUMBER`, `TERMINAL_VELOCITY`) have no `_U` form.

Functions with an uncertain form:

| Formula | Call |
|---|---|
| `ALMEDEIJ_DRAG_COEFFICIENT_U` | `=FLUIDPARTICLES.ALMEDEIJ_DRAG_COEFFICIENT_U(re,re_std_dev)` |
| `ARCHIMEDES_NUMBER_U` | `=FLUIDPARTICLES.ARCHIMEDES_NUMBER_U(diameter,rho_particle,rho_fluid,mu,g,diameter_std_dev,rho_particle_std_dev,rho_fluid_std_dev,mu_std_dev,g_std_dev)` |
| `BABU_MINIMUM_FLUIDIZATION_REYNOLDS_U` | `=FLUIDPARTICLES.BABU_MINIMUM_FLUIDIZATION_REYNOLDS_U(ar,ar_std_dev)` |
| `BED_HEIGHT_AT_VOIDAGE_U` | `=FLUIDPARTICLES.BED_HEIGHT_AT_VOIDAGE_U(height0,voidage0,voidage,height0_std_dev,voidage0_std_dev,voidage_std_dev)` |
| `BUBBLE_DRAG_COEFFICIENT_TOMIYAMA_CLEAN_U` | `=FLUIDPARTICLES.BUBBLE_DRAG_COEFFICIENT_TOMIYAMA_CLEAN_U(re,eotvos,re_std_dev,eotvos_std_dev)` |
| `BUBBLE_DRAG_COEFFICIENT_TOMIYAMA_CONTAMINATED_U` | `=FLUIDPARTICLES.BUBBLE_DRAG_COEFFICIENT_TOMIYAMA_CONTAMINATED_U(re,eotvos,re_std_dev,eotvos_std_dev)` |
| `CEYLAN_DRAG_COEFFICIENT_U` | `=FLUIDPARTICLES.CEYLAN_DRAG_COEFFICIENT_U(re,re_std_dev)` |
| `CHENG_DRAG_COEFFICIENT_U` | `=FLUIDPARTICLES.CHENG_DRAG_COEFFICIENT_U(re,re_std_dev)` |
| `CHITESTER_MINIMUM_FLUIDIZATION_REYNOLDS_U` | `=FLUIDPARTICLES.CHITESTER_MINIMUM_FLUIDIZATION_REYNOLDS_U(ar,ar_std_dev)` |
| `CLIFT_GAUVIN_DRAG_COEFFICIENT_U` | `=FLUIDPARTICLES.CLIFT_GAUVIN_DRAG_COEFFICIENT_U(re,re_std_dev)` |
| `DAVIES_TAYLOR_BUBBLE_VELOCITY_U` | `=FLUIDPARTICLES.DAVIES_TAYLOR_BUBBLE_VELOCITY_U(curvature_radius,g,curvature_radius_std_dev,g_std_dev)` |
| `DIMENSIONLESS_DIAMETER_U` | `=FLUIDPARTICLES.DIMENSIONLESS_DIAMETER_U(diameter,rho_particle,rho_fluid,mu,g,diameter_std_dev,rho_particle_std_dev,rho_fluid_std_dev,mu_std_dev,g_std_dev)` |
| `DIMENSIONLESS_VELOCITY_U` | `=FLUIDPARTICLES.DIMENSIONLESS_VELOCITY_U(velocity,rho_particle,rho_fluid,mu,g,velocity_std_dev,rho_particle_std_dev,rho_fluid_std_dev,mu_std_dev,g_std_dev)` |
| `DISTORTED_DRAG_COEFFICIENT_ISHII_ZUBER_U` | `=FLUIDPARTICLES.DISTORTED_DRAG_COEFFICIENT_ISHII_ZUBER_U(eotvos,eotvos_std_dev)` |
| `DI_FELICE_WALL_FACTOR_U` | `=FLUIDPARTICLES.DI_FELICE_WALL_FACTOR_U(re,wall_ratio,re_std_dev,wall_ratio_std_dev)` |
| `ENGELUND_HANSEN_DRAG_COEFFICIENT_U` | `=FLUIDPARTICLES.ENGELUND_HANSEN_DRAG_COEFFICIENT_U(re,re_std_dev)` |
| `EOTVOS_NUMBER_U` | `=FLUIDPARTICLES.EOTVOS_NUMBER_U(diameter,rho_particle,rho_fluid,surface_tension,g,diameter_std_dev,rho_particle_std_dev,rho_fluid_std_dev,surface_tension_std_dev,g_std_dev)` |
| `ERGUN_MINIMUM_FLUIDIZATION_REYNOLDS_U` | `=FLUIDPARTICLES.ERGUN_MINIMUM_FLUIDIZATION_REYNOLDS_U(ar,voidage,sphericity,ar_std_dev,voidage_std_dev,sphericity_std_dev)` |
| `ERGUN_PRESSURE_GRADIENT_U` | `=FLUIDPARTICLES.ERGUN_PRESSURE_GRADIENT_U(diameter,voidage,velocity,rho_fluid,mu,diameter_std_dev,voidage_std_dev,velocity_std_dev,rho_fluid_std_dev,mu_std_dev)` |
| `ERGUN_SUPERFICIAL_VELOCITY_U` | `=FLUIDPARTICLES.ERGUN_SUPERFICIAL_VELOCITY_U(diameter,voidage,gradient,rho_fluid,mu,diameter_std_dev,voidage_std_dev,gradient_std_dev,rho_fluid_std_dev,mu_std_dev)` |
| `EXPANDED_BED_VOIDAGE_U` | `=FLUIDPARTICLES.EXPANDED_BED_VOIDAGE_U(velocity,v_terminal,n,velocity_std_dev,v_terminal_std_dev,n_std_dev)` |
| `FERGUSON_CHURCH_DIMENSIONLESS_VELOCITY_U` | `=FLUIDPARTICLES.FERGUSON_CHURCH_DIMENSIONLESS_VELOCITY_U(d_star,c1,c2,d_star_std_dev,c1_std_dev,c2_std_dev)` |
| `FLUIDIZED_BED_PRESSURE_DROP_U` | `=FLUIDPARTICLES.FLUIDIZED_BED_PRESSURE_DROP_U(height,voidage,rho_particle,rho_fluid,g,height_std_dev,voidage_std_dev,rho_particle_std_dev,rho_fluid_std_dev,g_std_dev)` |
| `FRANCIS_WALL_FACTOR_U` | `=FLUIDPARTICLES.FRANCIS_WALL_FACTOR_U(wall_ratio,wall_ratio_std_dev)` |
| `GANSER_DRAG_COEFFICIENT_U` | `=FLUIDPARTICLES.GANSER_DRAG_COEFFICIENT_U(re,sphericity,re_std_dev,sphericity_std_dev)` |
| `GARSIDE_AL_DIBOUNI_EXPONENT_U` | `=FLUIDPARTICLES.GARSIDE_AL_DIBOUNI_EXPONENT_U(re,re_std_dev)` |
| `GRACE_MINIMUM_FLUIDIZATION_REYNOLDS_U` | `=FLUIDPARTICLES.GRACE_MINIMUM_FLUIDIZATION_REYNOLDS_U(ar,ar_std_dev)` |
| `GRACE_TERMINAL_VELOCITY_U` | `=FLUIDPARTICLES.GRACE_TERMINAL_VELOCITY_U(diameter,rho_particle,rho_fluid,mu,surface_tension,g,diameter_std_dev,rho_particle_std_dev,rho_fluid_std_dev,mu_std_dev,surface_tension_std_dev,g_std_dev)` |
| `GRAF_DRAG_COEFFICIENT_U` | `=FLUIDPARTICLES.GRAF_DRAG_COEFFICIENT_U(re,re_std_dev)` |
| `GRAVITY_YIELD_NUMBER_U` | `=FLUIDPARTICLES.GRAVITY_YIELD_NUMBER_U(yield_stress,diameter,rho_particle,rho_fluid,g,yield_stress_std_dev,diameter_std_dev,rho_particle_std_dev,rho_fluid_std_dev,g_std_dev)` |
| `HABERMAN_SAYRE_WALL_FACTOR_U` | `=FLUIDPARTICLES.HABERMAN_SAYRE_WALL_FACTOR_U(wall_ratio,wall_ratio_std_dev)` |
| `HADAMARD_RYBCZYNSKI_DRAG_COEFFICIENT_U` | `=FLUIDPARTICLES.HADAMARD_RYBCZYNSKI_DRAG_COEFFICIENT_U(re,viscosity_ratio,re_std_dev,viscosity_ratio_std_dev)` |
| `HADAMARD_RYBCZYNSKI_FACTOR_U` | `=FLUIDPARTICLES.HADAMARD_RYBCZYNSKI_FACTOR_U(viscosity_ratio,viscosity_ratio_std_dev)` |
| `HADAMARD_RYBCZYNSKI_TERMINAL_VELOCITY_U` | `=FLUIDPARTICLES.HADAMARD_RYBCZYNSKI_TERMINAL_VELOCITY_U(diameter,rho_particle,rho_fluid,mu,mu_particle,g,diameter_std_dev,rho_particle_std_dev,rho_fluid_std_dev,mu_std_dev,mu_particle_std_dev,g_std_dev)` |
| `HAIDER_LEVENSPIEL_DRAG_COEFFICIENT_U` | `=FLUIDPARTICLES.HAIDER_LEVENSPIEL_DRAG_COEFFICIENT_U(re,re_std_dev)` |
| `HAIDER_LEVENSPIEL_SHAPE_DRAG_COEFFICIENT_U` | `=FLUIDPARTICLES.HAIDER_LEVENSPIEL_SHAPE_DRAG_COEFFICIENT_U(re,sphericity,re_std_dev,sphericity_std_dev)` |
| `HINDERED_SETTLING_VELOCITY_U` | `=FLUIDPARTICLES.HINDERED_SETTLING_VELOCITY_U(v_terminal,voidage,n,v_terminal_std_dev,voidage_std_dev,n_std_dev)` |
| `HOLZER_SOMMERFELD_DRAG_COEFFICIENT_U` | `=FLUIDPARTICLES.HOLZER_SOMMERFELD_DRAG_COEFFICIENT_U(re,sphericity,crosswise_sphericity,re_std_dev,sphericity_std_dev,crosswise_sphericity_std_dev)` |
| `KHAN_RICHARDSON_DRAG_COEFFICIENT_U` | `=FLUIDPARTICLES.KHAN_RICHARDSON_DRAG_COEFFICIENT_U(re,re_std_dev)` |
| `KOZENY_CARMAN_PRESSURE_GRADIENT_U` | `=FLUIDPARTICLES.KOZENY_CARMAN_PRESSURE_GRADIENT_U(diameter,voidage,velocity,rho_fluid,mu,diameter_std_dev,voidage_std_dev,velocity_std_dev,rho_fluid_std_dev,mu_std_dev)` |
| `KTA_PRESSURE_GRADIENT_U` | `=FLUIDPARTICLES.KTA_PRESSURE_GRADIENT_U(diameter,voidage,velocity,rho_fluid,mu,diameter_std_dev,voidage_std_dev,velocity_std_dev,rho_fluid_std_dev,mu_std_dev)` |
| `MENDELSON_BUBBLE_VELOCITY_U` | `=FLUIDPARTICLES.MENDELSON_BUBBLE_VELOCITY_U(diameter,rho_fluid,surface_tension,g,diameter_std_dev,rho_fluid_std_dev,surface_tension_std_dev,g_std_dev)` |
| `MIKHAILOV_FREIRE_DRAG_COEFFICIENT_U` | `=FLUIDPARTICLES.MIKHAILOV_FREIRE_DRAG_COEFFICIENT_U(re,re_std_dev)` |
| `MORRISON_DRAG_COEFFICIENT_U` | `=FLUIDPARTICLES.MORRISON_DRAG_COEFFICIENT_U(re,re_std_dev)` |
| `MORTON_NUMBER_U` | `=FLUIDPARTICLES.MORTON_NUMBER_U(rho_particle,rho_fluid,mu,surface_tension,g,rho_particle_std_dev,rho_fluid_std_dev,mu_std_dev,surface_tension_std_dev,g_std_dev)` |
| `MUNROE_WALL_FACTOR_U` | `=FLUIDPARTICLES.MUNROE_WALL_FACTOR_U(wall_ratio,wall_ratio_std_dev)` |
| `OSEEN_DRAG_COEFFICIENT_U` | `=FLUIDPARTICLES.OSEEN_DRAG_COEFFICIENT_U(re,re_std_dev)` |
| `PACKED_BED_REYNOLDS_NUMBER_U` | `=FLUIDPARTICLES.PACKED_BED_REYNOLDS_NUMBER_U(velocity,diameter,rho_fluid,mu,voidage,velocity_std_dev,diameter_std_dev,rho_fluid_std_dev,mu_std_dev,voidage_std_dev)` |
| `PARTICLE_REYNOLDS_NUMBER_U` | `=FLUIDPARTICLES.PARTICLE_REYNOLDS_NUMBER_U(velocity,diameter,rho_fluid,mu,velocity_std_dev,diameter_std_dev,rho_fluid_std_dev,mu_std_dev)` |
| `POWER_LAW_DRAG_COEFFICIENT_AMU_U` | `=FLUIDPARTICLES.POWER_LAW_DRAG_COEFFICIENT_AMU_U(re,flow_index,re_std_dev,flow_index_std_dev)` |
| `POWER_LAW_DRAG_COEFFICIENT_KMY_U` | `=FLUIDPARTICLES.POWER_LAW_DRAG_COEFFICIENT_KMY_U(re,flow_index,re_std_dev,flow_index_std_dev)` |
| `POWER_LAW_PARTICLE_REYNOLDS_NUMBER_U` | `=FLUIDPARTICLES.POWER_LAW_PARTICLE_REYNOLDS_NUMBER_U(velocity,diameter,rho_fluid,consistency,flow_index,velocity_std_dev,diameter_std_dev,rho_fluid_std_dev,consistency_std_dev,flow_index_std_dev)` |
| `POWER_LAW_TERMINAL_VELOCITY_AMU_U` | `=FLUIDPARTICLES.POWER_LAW_TERMINAL_VELOCITY_AMU_U(diameter,rho_particle,rho_fluid,consistency,flow_index,g,diameter_std_dev,rho_particle_std_dev,rho_fluid_std_dev,consistency_std_dev,flow_index_std_dev,g_std_dev)` |
| `POWER_LAW_TERMINAL_VELOCITY_KMY_U` | `=FLUIDPARTICLES.POWER_LAW_TERMINAL_VELOCITY_KMY_U(diameter,rho_particle,rho_fluid,consistency,flow_index,g,diameter_std_dev,rho_particle_std_dev,rho_fluid_std_dev,consistency_std_dev,flow_index_std_dev,g_std_dev)` |
| `RANDOM_BED_VOIDAGE_DIXON_U` | `=FLUIDPARTICLES.RANDOM_BED_VOIDAGE_DIXON_U(diameter_ratio,diameter_ratio_std_dev)` |
| `RANDOM_BED_VOIDAGE_JESCHAR_U` | `=FLUIDPARTICLES.RANDOM_BED_VOIDAGE_JESCHAR_U(diameter_ratio,diameter_ratio_std_dev)` |
| `RICHARDSON_MINIMUM_FLUIDIZATION_REYNOLDS_U` | `=FLUIDPARTICLES.RICHARDSON_MINIMUM_FLUIDIZATION_REYNOLDS_U(ar,ar_std_dev)` |
| `RICHARDSON_ZAKI_EXPONENT_U` | `=FLUIDPARTICLES.RICHARDSON_ZAKI_EXPONENT_U(re,wall_ratio,re_std_dev,wall_ratio_std_dev)` |
| `ROUSE_DRAG_COEFFICIENT_U` | `=FLUIDPARTICLES.ROUSE_DRAG_COEFFICIENT_U(re,re_std_dev)` |
| `ROWE_EXPONENT_U` | `=FLUIDPARTICLES.ROWE_EXPONENT_U(re,re_std_dev)` |
| `SAXENA_VOGEL_MINIMUM_FLUIDIZATION_REYNOLDS_U` | `=FLUIDPARTICLES.SAXENA_VOGEL_MINIMUM_FLUIDIZATION_REYNOLDS_U(ar,ar_std_dev)` |
| `SCHILLER_NAUMANN_DRAG_COEFFICIENT_U` | `=FLUIDPARTICLES.SCHILLER_NAUMANN_DRAG_COEFFICIENT_U(re,re_std_dev)` |
| `STOKES_DRAG_COEFFICIENT_U` | `=FLUIDPARTICLES.STOKES_DRAG_COEFFICIENT_U(re,re_std_dev)` |
| `STOKES_NUMBER_U` | `=FLUIDPARTICLES.STOKES_NUMBER_U(velocity,diameter,rho_particle,mu,length,velocity_std_dev,diameter_std_dev,rho_particle_std_dev,mu_std_dev,length_std_dev)` |
| `STOKES_RELAXATION_TIME_U` | `=FLUIDPARTICLES.STOKES_RELAXATION_TIME_U(diameter,rho_particle,mu,diameter_std_dev,rho_particle_std_dev,mu_std_dev)` |
| `STOKES_TERMINAL_VELOCITY_U` | `=FLUIDPARTICLES.STOKES_TERMINAL_VELOCITY_U(diameter,rho_particle,rho_fluid,mu,g,diameter_std_dev,rho_particle_std_dev,rho_fluid_std_dev,mu_std_dev,g_std_dev)` |
| `STOKES_TRANSIENT_DISTANCE_U` | `=FLUIDPARTICLES.STOKES_TRANSIENT_DISTANCE_U(time,tau,v0,v_terminal,time_std_dev,tau_std_dev,v0_std_dev,v_terminal_std_dev)` |
| `STOKES_TRANSIENT_VELOCITY_U` | `=FLUIDPARTICLES.STOKES_TRANSIENT_VELOCITY_U(time,tau,v0,v_terminal,time_std_dev,tau_std_dev,v0_std_dev,v_terminal_std_dev)` |
| `SWAMEE_OJHA_DRAG_COEFFICIENT_U` | `=FLUIDPARTICLES.SWAMEE_OJHA_DRAG_COEFFICIENT_U(re,re_std_dev)` |
| `THONGLIMP_MINIMUM_FLUIDIZATION_REYNOLDS_U` | `=FLUIDPARTICLES.THONGLIMP_MINIMUM_FLUIDIZATION_REYNOLDS_U(ar,ar_std_dev)` |
| `TRAN_CONG_DRAG_COEFFICIENT_U` | `=FLUIDPARTICLES.TRAN_CONG_DRAG_COEFFICIENT_U(re,diameter_ratio,circularity,re_std_dev,diameter_ratio_std_dev,circularity_std_dev)` |
| `WEN_YU_MINIMUM_FLUIDIZATION_REYNOLDS_U` | `=FLUIDPARTICLES.WEN_YU_MINIMUM_FLUIDIZATION_REYNOLDS_U(ar,ar_std_dev)` |
| `WEN_YU_VOIDAGE_INERTIAL_U` | `=FLUIDPARTICLES.WEN_YU_VOIDAGE_INERTIAL_U(sphericity,sphericity_std_dev)` |
| `WEN_YU_VOIDAGE_VISCOUS_U` | `=FLUIDPARTICLES.WEN_YU_VOIDAGE_VISCOUS_U(sphericity,sphericity_std_dev)` |

Every function of the library that is in the uncertainty scope has a `_U` form here; none is left that is not in Excel today.

## Release notes

Only what a user of Excel can see:

- **0.1.1 (2026-12-13):** the Excel add-ins are in this repository, in no package registry. Build them from a checkout, as shown under Install. The Office add-in and the XLL use the same function names.
- **0.1.0 (2026-12-08):** the Rust core has the 36 functions that the add-ins give as worksheet formulas: drag, dimensionless numbers, terminal velocity, settling over time, hindered settling, packed beds and minimum fluidization. A function outside the range of its method gives an error. It never extrapolates.

The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-fluid-particles/blob/main/CHANGELOG.md).

## Help

Report a problem or ask a question on the [issues page](https://github.com/ricemath/ricemath-fluid-particles/issues).

The batch functions and `batch_kernel` are in the Rust library only.
Not in this language: stokes_drag_coefficient_batch, oseen_drag_coefficient_batch, rouse_drag_coefficient_batch, batch_kernel

## Technical notes

For maintainers. The XLL has its own technical text in [the XLL page](https://github.com/ricemath/ricemath-fluid-particles/blob/main/docs/excel-xll.md).

### How it works

The shared runtime page, `excel/src/functions.html`, loads Office.js and `register.js`. After
`Office.onReady`, registration fetches the adjacent wasm module, calls `load` and `setEngine`, installs the
`CustomFunctions.Error` factory and associates every id. Worksheet functions call `engine().f64` through the
error adapter.

`node excel/tools/addin.mjs functions-json` generates `excel/generated/functions.json` from exported JSDoc;
`--check` detects drift. The manifest connects the namespace, script, runtime page and metadata. The build
compiles erasable TypeScript and copies these resources, the JavaScript wrapper and the module from
`target/wasm/`. A missing-module message means the output is not ready for sideloading.

The wasm crate calls the C ABI over the Rust core and `libm`. JavaScript passes f64 values without decimal
rounding; only example display uses 12 significant digits. Fixture replay checks results bit for bit before
display formatting.

### Lint and tests

Install host tools outside the repository as an owner step:

```sh
npm install --prefix ~/.local/share/ricemath-js-tools typescript eslint typescript-eslint prettier @types/node
```

Put the prefix's `node_modules/.bin` on PATH; `RICEMATH_JS_TOOLS` selects another prefix. The gate never runs
`npm install`.

Run `nice -n 10 tools/gate.sh` from the repository. Its Excel steps are:

- `node excel/tools/addin.mjs functions-json --check` compares generated metadata.
- `tsc -p excel/tsconfig.json --noEmit` checks source; strict NodeNext checks
  `excel/tests/*.test.ts`. Add `excel/examples/example.ts` to check the example too.
- `eslint --config excel/eslint.config.mjs --max-warnings 0 excel/src excel/tests`
  enforces typescript-eslint strict rules.
- `prettier --config excel/package.json --check excel` checks all add-in files.
- `node excel/tools/addin.mjs check-manifest` checks local XML, resources, namespace and version.
- Set `RICEMATH_FLUID_PARTICLES_WASM` to the staged module and
  `RICEMATH_FLUID_PARTICLES_RESULTS` to `target/wasm/fixture_results.tsv`, then run
  `node --experimental-strip-types --test excel/tests/*.test.ts` without Excel.
  Replay checks f64 results and errors. `docs.test.ts` checks output (reporting the
  changed line), exact source, sections and every id. Missing inputs fail.
- `node excel/tools/addin.mjs build target/excel/dist` builds the add-in.

Use `// eslint-disable-next-line <rule> -- <reason>` on the smallest applicable line for ESLint exceptions;
this example and its tests need none. Documentation tests run offline in less than one minute. The gate must
end with `GATE GREEN`.

The page examples of every function come from `excel/examples/page_examples.ts`. `excel/tests/docs.test.ts` runs it and compares each Example block with its output.

### Example program

Source of [`excel/examples/example.ts`](https://github.com/ricemath/ricemath-fluid-particles/blob/main/excel/examples/example.ts):

```ts
import { readFile } from "node:fs/promises";
import { load } from "../../wasm/js/fluid-particles.js";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";

const modulePath = process.argv[2];
if (!modulePath) throw new Error("Usage: example.ts <module.wasm>");
setEngine(await load(await readFile(modulePath)));

const rows: [string, () => number][] = [
  ["STOKES_DRAG_COEFFICIENT(0.5)", (): number => functions.stokes_drag_coefficient(0.5)],
  [
    "ARCHIMEDES_NUMBER(0.0001,2650,1000,0.001,9.81)",
    (): number => functions.archimedes_number(0.0001, 2650, 1000, 0.001, 9.81),
  ],
  ["ROWE_EXPONENT(10)", (): number => functions.rowe_exponent(10)],
  [
    "ERGUN_PRESSURE_GRADIENT(0.001,0.4,0.01,1000,0.001)",
    (): number => functions.ergun_pressure_gradient(0.001, 0.4, 0.01, 1000, 0.001),
  ],
  [
    "WEN_YU_MINIMUM_FLUIDIZATION_REYNOLDS(1000)",
    (): number => functions.wen_yu_minimum_fluidization_reynolds(1000),
  ],
  ["STOKES_DRAG_COEFFICIENT(0)", (): number => functions.stokes_drag_coefficient(0)],
  ["STOKES_DRAG_COEFFICIENT(2)", (): number => functions.stokes_drag_coefficient(2)],
];
console.log("Formula | Value or error (hover message)");
for (const [formula, evaluate] of rows) {
  let value: string;
  try {
    value = evaluate().toPrecision(12);
  } catch (error: unknown) {
    if (!(error instanceof Error)) throw error;
    value = error.message;
  }
  console.log(`=FLUIDPARTICLES.${formula} | ${value}`);
}
```

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-fluid-particles/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-fluid-particles/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
