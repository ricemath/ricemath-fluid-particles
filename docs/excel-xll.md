# Excel XLL

## Status

The XLL supports **64-bit Excel for Windows only**. It is not published and is
not signed. Under owner decision D55, the add-in is never code-signed.
It calls the Rust C library in double precision; it has no formulas of its own.

## Which route

Use the Office.js add-in where it exists for Excel on the web, Mac and Windows.
Use this XLL for Windows desktop Excel without a web server. Native calls avoid
the JavaScript/WebAssembly bridge and are intended to be faster on large sheets;
no worksheet performance benchmark is claimed here.

The main page, [Excel](https://github.com/ricemath/ricemath-fluid-particles/blob/main/docs/excel.md),
explains each function in plain words, with its inputs, errors and an example. This page keeps the install
steps and the technical text of the XLL.

Both routes use the same names, `FLUIDPARTICLES.<ID>`. **Load only one route** in
Excel at a time to avoid duplicate function names.

## Functions

Each function takes scalar numeric arguments in the order below and returns a
scalar double or an Excel error. Use one consistent unit system per call. The
units shown are SI; `1` means dimensionless. See [the C API](c-api.md) and
`spec/` for input domains and correlation ranges. The XLL never extrapolates.

Every C function in the table starts with `rm_fluidparticles_`; the table gives
the complete name. The XLL supplies the C `out` and optional `detail` arguments
internally; these are not worksheet inputs. Callback-based C functions and the
`_f32` precision variants are not registered worksheet functions.

| Excel name | Arguments in order (SI units); result | C function |
|---|---|---|
| `FLUIDPARTICLES.STOKES_DRAG_COEFFICIENT` | re (1). Result: 1. | `rm_fluidparticles_stokes_drag_coefficient` |
| `FLUIDPARTICLES.OSEEN_DRAG_COEFFICIENT` | re (1). Result: 1. | `rm_fluidparticles_oseen_drag_coefficient` |
| `FLUIDPARTICLES.SCHILLER_NAUMANN_DRAG_COEFFICIENT` | re (1). Result: 1. | `rm_fluidparticles_schiller_naumann_drag_coefficient` |
| `FLUIDPARTICLES.CLIFT_GAUVIN_DRAG_COEFFICIENT` | re (1). Result: 1. | `rm_fluidparticles_clift_gauvin_drag_coefficient` |
| `FLUIDPARTICLES.PARTICLE_REYNOLDS_NUMBER` | velocity (m/s), diameter (m), rho_fluid (kg/m^3), mu (Pa s). Result: 1. | `rm_fluidparticles_particle_reynolds_number` |
| `FLUIDPARTICLES.PACKED_BED_REYNOLDS_NUMBER` | velocity (m/s), diameter (m), rho_fluid (kg/m^3), mu (Pa s), voidage (1). Result: 1. | `rm_fluidparticles_packed_bed_reynolds_number` |
| `FLUIDPARTICLES.ARCHIMEDES_NUMBER` | diameter (m), rho_particle (kg/m^3), rho_fluid (kg/m^3), mu (Pa s), g (m/s^2). Result: 1. | `rm_fluidparticles_archimedes_number` |
| `FLUIDPARTICLES.HAIDER_LEVENSPIEL_DRAG_COEFFICIENT` | re (1). Result: 1. | `rm_fluidparticles_haider_levenspiel_drag_coefficient` |
| `FLUIDPARTICLES.MORRISON_DRAG_COEFFICIENT` | re (1). Result: 1. | `rm_fluidparticles_morrison_drag_coefficient` |
| `FLUIDPARTICLES.CHENG_DRAG_COEFFICIENT` | re (1). Result: 1. | `rm_fluidparticles_cheng_drag_coefficient` |
| `FLUIDPARTICLES.KHAN_RICHARDSON_DRAG_COEFFICIENT` | re (1). Result: 1. | `rm_fluidparticles_khan_richardson_drag_coefficient` |
| `FLUIDPARTICLES.SWAMEE_OJHA_DRAG_COEFFICIENT` | re (1). Result: 1. | `rm_fluidparticles_swamee_ojha_drag_coefficient` |
| `FLUIDPARTICLES.ROUSE_DRAG_COEFFICIENT` | re (1). Result: 1. | `rm_fluidparticles_rouse_drag_coefficient` |
| `FLUIDPARTICLES.HAIDER_LEVENSPIEL_SHAPE_DRAG_COEFFICIENT` | re (1), sphericity (1). Result: 1. | `rm_fluidparticles_haider_levenspiel_shape_drag_coefficient` |
| `FLUIDPARTICLES.GANSER_DRAG_COEFFICIENT` | re (1), sphericity (1). Result: 1. | `rm_fluidparticles_ganser_drag_coefficient` |
| `FLUIDPARTICLES.ERGUN_MINIMUM_FLUIDIZATION_REYNOLDS` | ar (1), voidage (1), sphericity (1). Result: 1. | `rm_fluidparticles_ergun_minimum_fluidization_reynolds` |
| `FLUIDPARTICLES.WEN_YU_MINIMUM_FLUIDIZATION_REYNOLDS` | ar (1). Result: 1. | `rm_fluidparticles_wen_yu_minimum_fluidization_reynolds` |
| `FLUIDPARTICLES.CHITESTER_MINIMUM_FLUIDIZATION_REYNOLDS` | ar (1). Result: 1. | `rm_fluidparticles_chitester_minimum_fluidization_reynolds` |
| `FLUIDPARTICLES.GRACE_MINIMUM_FLUIDIZATION_REYNOLDS` | ar (1). Result: 1. | `rm_fluidparticles_grace_minimum_fluidization_reynolds` |
| `FLUIDPARTICLES.RICHARDSON_ZAKI_EXPONENT` | re (1), wall_ratio (1). Result: 1. | `rm_fluidparticles_richardson_zaki_exponent` |
| `FLUIDPARTICLES.GARSIDE_AL_DIBOUNI_EXPONENT` | re (1). Result: 1. | `rm_fluidparticles_garside_al_dibouni_exponent` |
| `FLUIDPARTICLES.ROWE_EXPONENT` | re (1). Result: 1. | `rm_fluidparticles_rowe_exponent` |
| `FLUIDPARTICLES.HINDERED_SETTLING_VELOCITY` | v_terminal (m/s), voidage (1), n (1). Result: m/s. | `rm_fluidparticles_hindered_settling_velocity` |
| `FLUIDPARTICLES.EXPANDED_BED_VOIDAGE` | velocity (m/s), v_terminal (m/s), n (1). Result: 1. | `rm_fluidparticles_expanded_bed_voidage` |
| `FLUIDPARTICLES.ERGUN_PRESSURE_GRADIENT` | diameter (m), voidage (1), velocity (m/s), rho_fluid (kg/m^3), mu (Pa s). Result: Pa/m. | `rm_fluidparticles_ergun_pressure_gradient` |
| `FLUIDPARTICLES.KTA_PRESSURE_GRADIENT` | diameter (m), voidage (1), velocity (m/s), rho_fluid (kg/m^3), mu (Pa s). Result: Pa/m. | `rm_fluidparticles_kta_pressure_gradient` |
| `FLUIDPARTICLES.KOZENY_CARMAN_PRESSURE_GRADIENT` | diameter (m), voidage (1), velocity (m/s), rho_fluid (kg/m^3), mu (Pa s). Result: Pa/m. | `rm_fluidparticles_kozeny_carman_pressure_gradient` |
| `FLUIDPARTICLES.ERGUN_SUPERFICIAL_VELOCITY` | diameter (m), voidage (1), gradient (Pa/m), rho_fluid (kg/m^3), mu (Pa s). Result: m/s. | `rm_fluidparticles_ergun_superficial_velocity` |
| `FLUIDPARTICLES.STOKES_RELAXATION_TIME` | diameter (m), rho_particle (kg/m^3), mu (Pa s). Result: s. | `rm_fluidparticles_stokes_relaxation_time` |
| `FLUIDPARTICLES.STOKES_TRANSIENT_VELOCITY` | time (s), tau (s), v0 (m/s), v_terminal (m/s). Result: m/s. | `rm_fluidparticles_stokes_transient_velocity` |
| `FLUIDPARTICLES.STOKES_TRANSIENT_DISTANCE` | time (s), tau (s), v0 (m/s), v_terminal (m/s). Result: m. | `rm_fluidparticles_stokes_transient_distance` |
| `FLUIDPARTICLES.STOKES_TERMINAL_VELOCITY` | diameter (m), rho_particle (kg/m^3), rho_fluid (kg/m^3), mu (Pa s), g (m/s^2). Result: m/s. | `rm_fluidparticles_stokes_terminal_velocity` |
| `FLUIDPARTICLES.DRAG_COEFFICIENT` | law (1), sphericity (1), re (1). Result: 1. | `rm_fluidparticles_drag_coefficient` |
| `FLUIDPARTICLES.SETTLING_VELOCITY` | law (1), sphericity (1), diameter (m), rho_particle (kg/m^3), rho_fluid (kg/m^3), mu (Pa s), g (m/s^2). Result: m/s. | `rm_fluidparticles_settling_velocity` |
| `FLUIDPARTICLES.FRANCIS_WALL_FACTOR` | wall_ratio (1). Result: 1. | `rm_fluidparticles_francis_wall_factor` |
| `FLUIDPARTICLES.HABERMAN_SAYRE_WALL_FACTOR` | wall_ratio (1). Result: 1. | `rm_fluidparticles_haberman_sayre_wall_factor` |
| `FLUIDPARTICLES.MUNROE_WALL_FACTOR` | wall_ratio (1). Result: 1. | `rm_fluidparticles_munroe_wall_factor` |
| `FLUIDPARTICLES.DI_FELICE_WALL_FACTOR` | re (1), wall_ratio (1). Result: 1. | `rm_fluidparticles_di_felice_wall_factor` |
| `FLUIDPARTICLES.DIMENSIONLESS_DIAMETER` | diameter (m), rho_particle (kg/m^3), rho_fluid (kg/m^3), mu (Pa s), g (m/s^2). Result: 1. | `rm_fluidparticles_dimensionless_diameter` |
| `FLUIDPARTICLES.DIMENSIONLESS_VELOCITY` | velocity (m/s), rho_particle (kg/m^3), rho_fluid (kg/m^3), mu (Pa s), g (m/s^2). Result: 1. | `rm_fluidparticles_dimensionless_velocity` |
| `FLUIDPARTICLES.STOKES_NUMBER` | velocity (m/s), diameter (m), rho_particle (kg/m^3), mu (Pa s), length (m). Result: 1. | `rm_fluidparticles_stokes_number` |
| `FLUIDPARTICLES.FERGUSON_CHURCH_DIMENSIONLESS_VELOCITY` | d_star (1), c1 (1), c2 (1). Result: 1. | `rm_fluidparticles_ferguson_church_dimensionless_velocity` |
| `FLUIDPARTICLES.HADAMARD_RYBCZYNSKI_FACTOR` | viscosity_ratio (1). Result: 1. | `rm_fluidparticles_hadamard_rybczynski_factor` |
| `FLUIDPARTICLES.HADAMARD_RYBCZYNSKI_DRAG_COEFFICIENT` | re (1), viscosity_ratio (1). Result: 1. | `rm_fluidparticles_hadamard_rybczynski_drag_coefficient` |
| `FLUIDPARTICLES.HADAMARD_RYBCZYNSKI_TERMINAL_VELOCITY` | diameter (m), rho_particle (kg/m^3), rho_fluid (kg/m^3), mu (Pa s), mu_particle (Pa s), g (m/s^2). Result: m/s. | `rm_fluidparticles_hadamard_rybczynski_terminal_velocity` |
| `FLUIDPARTICLES.HOLZER_SOMMERFELD_DRAG_COEFFICIENT` | re (1), sphericity (1), crosswise_sphericity (1). Result: 1. | `rm_fluidparticles_holzer_sommerfeld_drag_coefficient` |
| `FLUIDPARTICLES.TRAN_CONG_DRAG_COEFFICIENT` | re (1), diameter_ratio (1), circularity (1). Result: 1. | `rm_fluidparticles_tran_cong_drag_coefficient` |
| `FLUIDPARTICLES.POWER_LAW_PARTICLE_REYNOLDS_NUMBER` | velocity (m/s), diameter (m), rho_fluid (kg/m^3), consistency (Pa s^n), flow_index (1). Result: 1. | `rm_fluidparticles_power_law_particle_reynolds_number` |
| `FLUIDPARTICLES.POWER_LAW_DRAG_COEFFICIENT_AMU` | re (1), flow_index (1). Result: 1. | `rm_fluidparticles_power_law_drag_coefficient_amu` |
| `FLUIDPARTICLES.POWER_LAW_DRAG_COEFFICIENT_KMY` | re (1), flow_index (1). Result: 1. | `rm_fluidparticles_power_law_drag_coefficient_kmy` |
| `FLUIDPARTICLES.POWER_LAW_TERMINAL_VELOCITY_AMU` | diameter (m), rho_particle (kg/m^3), rho_fluid (kg/m^3), consistency (Pa s^n), flow_index (1), g (m/s^2). Result: m/s. | `rm_fluidparticles_power_law_terminal_velocity_amu` |
| `FLUIDPARTICLES.POWER_LAW_TERMINAL_VELOCITY_KMY` | diameter (m), rho_particle (kg/m^3), rho_fluid (kg/m^3), consistency (Pa s^n), flow_index (1), g (m/s^2). Result: m/s. | `rm_fluidparticles_power_law_terminal_velocity_kmy` |
| `FLUIDPARTICLES.GRAVITY_YIELD_NUMBER` | yield_stress (Pa), diameter (m), rho_particle (kg/m^3), rho_fluid (kg/m^3), g (m/s^2). Result: 1. | `rm_fluidparticles_gravity_yield_number` |
| `FLUIDPARTICLES.EOTVOS_NUMBER` | diameter (m), rho_particle (kg/m^3), rho_fluid (kg/m^3), surface_tension (N/m), g (m/s^2). Result: 1. | `rm_fluidparticles_eotvos_number` |
| `FLUIDPARTICLES.MORTON_NUMBER` | rho_particle (kg/m^3), rho_fluid (kg/m^3), mu (Pa s), surface_tension (N/m), g (m/s^2). Result: 1. | `rm_fluidparticles_morton_number` |
| `FLUIDPARTICLES.MENDELSON_BUBBLE_VELOCITY` | diameter (m), rho_fluid (kg/m^3), surface_tension (N/m), g (m/s^2). Result: m/s. | `rm_fluidparticles_mendelson_bubble_velocity` |
| `FLUIDPARTICLES.DAVIES_TAYLOR_BUBBLE_VELOCITY` | curvature_radius (m), g (m/s^2). Result: m/s. | `rm_fluidparticles_davies_taylor_bubble_velocity` |
| `FLUIDPARTICLES.BUBBLE_DRAG_COEFFICIENT_TOMIYAMA_CLEAN` | re (1), eotvos (1). Result: 1. | `rm_fluidparticles_bubble_drag_coefficient_tomiyama_clean` |
| `FLUIDPARTICLES.BUBBLE_DRAG_COEFFICIENT_TOMIYAMA_CONTAMINATED` | re (1), eotvos (1). Result: 1. | `rm_fluidparticles_bubble_drag_coefficient_tomiyama_contaminated` |
| `FLUIDPARTICLES.DISTORTED_DRAG_COEFFICIENT_ISHII_ZUBER` | eotvos (1). Result: 1. | `rm_fluidparticles_distorted_drag_coefficient_ishii_zuber` |
| `FLUIDPARTICLES.GRACE_TERMINAL_VELOCITY` | diameter (m), rho_particle (kg/m^3), rho_fluid (kg/m^3), mu (Pa s), surface_tension (N/m), g (m/s^2). Result: m/s. | `rm_fluidparticles_grace_terminal_velocity` |
| `FLUIDPARTICLES.RANDOM_BED_VOIDAGE_JESCHAR` | diameter_ratio (1). Result: 1. | `rm_fluidparticles_random_bed_voidage_jeschar` |
| `FLUIDPARTICLES.RANDOM_BED_VOIDAGE_DIXON` | diameter_ratio (1). Result: 1. | `rm_fluidparticles_random_bed_voidage_dixon` |

`law` is an integer code, with these values:

| Code | Drag law |
|---|---|
| 0 | Stokes |
| 1 | Oseen |
| 2 | Schiller-Naumann |
| 3 | Clift-Gauvin |
| 4 | Haider-Levenspiel (sphere) |
| 5 | Morrison |
| 6 | Cheng |
| 7 | Khan-Richardson |
| 8 | Swamee-Ojha |
| 9 | Rouse |
| 10 | Haider-Levenspiel (shape) |
| 11 | Ganser |

Codes 10 and 11 use `sphericity` within the selected correlation's range; codes
0 to 9 ignore it (use 1 in a worksheet). Fractional, non-finite or other law
codes give `#NUM!`. These codes apply to `DRAG_COEFFICIENT` and
`SETTLING_VELOCITY`; individual correlation functions take no law code.

## Errors

| Excel error | Meaning |
|---|---|
| `#NUM!` | Invalid input, no finite value, or invalid law code |
| `#VALUE!` | Out of the correlation's stated range, failure to converge, or another C error (including a caught panic) |

Excel also performs its own numeric argument conversion before a UDF call.
For example, Stokes drag at zero gives `#NUM!`, while a positive Reynolds number
above its upper range gives `#VALUE!`. No caller-owned C detail is exposed in a
worksheet cell.

## Build

Run from the repository root. The project gate checks and builds all available
bindings, including the XLL:

```sh
nice -n 10 tools/gate.sh
```

The XLL steps require `x86_64-w64-mingw32-gcc`, the Rust
`x86_64-pc-windows-gnu` target and Wine for execution. Missing optional tools or
targets are reported as skipped; a skipped Wine step does not validate the XLL
runtime. The successful gate ends with `GATE GREEN`.

The gate builds the C static library offline, with the lockfile and two jobs:

```sh
cargo build --offline --locked -j 2 --release --target x86_64-pc-windows-gnu -p ricemath-fluid-particles-capi
```

It uses `cargo rustc` with `--print native-static-libs` to obtain the native link
libraries (falling back to `kernel32`, `advapi32`, `ntdll`, `userenv`, `ws2_32`,
`bcrypt`), then links `excel-xll/src/xll.c` with
`target/x86_64-pc-windows-gnu/release/libricemath_fluid_particles_capi.a` using
`-shared`. The output is **`target/xll/ricemath_fluidparticles.xll`**.
The same flags and archive build `excel-xll/tests/harness.c` as
`target/xll/harness.exe`. There is no signing step or certificate placeholder.

## Install and unblock (owner steps)

1. Obtain the built XLL and copy it to a trusted folder that you control on the
   Windows computer with 64-bit Excel.
2. Before adding a downloaded file, right-click the XLL in File Explorer, select
   **Properties**, tick **Unblock**, then select **Apply** and **OK**. If Windows
   has not marked the file as downloaded, the Unblock box may be absent.
3. In Excel, select **File > Options > Add-ins**. In **Manage**, select
   **Excel Add-ins**, then **Go > Browse**. Select
   `ricemath_fluidparticles.xll` in that folder and enable its checkbox.
4. Enter a formula from the example below. To unload, clear the add-in checkbox.

The add-in is never signed (D55). Windows SmartScreen or Excel may warn about an
unsigned add-in; unblocking does not sign it. Verify its origin before loading.
An organization may block unsigned XLLs through policy; ask its administrator
about approved use. These are owner installation steps, not actions run by the
build or gate.

## The declarations

`excel-xll/src/xll_abi.h` contains this project's own declarations, written from
interoperability facts in the public Microsoft Excel C API reference, as
recorded in `PROVENANCE.md`. No Microsoft SDK file is in the tree or fetched by
the build, and no SDK header, sample code or reference text was copied.
The declarations are project code under **MIT OR Apache-2.0**, like the rest of
the project; they do not incorporate an SDK licence.

Compile-time size checks pin 64-bit pointers, the 32-byte `XLOPER12` layout and
the tag at offset 24. The union reserves 24 bytes and has 8-byte alignment.
These checks pin the supported layout; they do not add support for 32-bit Excel
or Mac. Registration uses Excel's callback entry point, and the harness supplies
a substitute callback to check registration and lifecycle behavior.

## Lint and tests

The gate compiles the XLL and harness with MinGW GCC, `-std=c11 -O2
-static-libgcc`, both include directories (`capi/include`, `excel-xll/src`) and:

```text
-Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow
-Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2
-Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer
```

It runs `clang-tidy` with `excel-xll/.clang-tidy`, warnings as errors and
`--target=x86_64-w64-mingw32`, using the MinGW system include directory. It also
runs `cppcheck --platform=win64 --enable=warning,style,performance,portability
--error-exitcode=1 --inline-suppr --std=c11` on the XLL and harness.
The included `replay.h` and `docs.h` are checked through the harness translation
unit. Lint exceptions use only `// NOLINT(<check>): <reason>` or
`// cppcheck-suppress <id> ; <reason>`, on the smallest applicable item.

The gate generates native fixture results and runs the harness from the repository
root with the Wine prefix in `target/xll/wine` and DLL overrides disabling
`mscoree` and `mshtml`:

```sh
cargo run --offline --locked -j 2 --quiet -p ricemath-fluid-particles-wasm --example fixture_results > target/xll/fixture_results.tsv
WINEPREFIX="$PWD/target/xll/wine" WINEDEBUG=-all WINEDLLOVERRIDES="mscoree,mshtml=" wine target/xll/harness.exe target/xll/ricemath_fluidparticles.xll target/xll/fixture_results.tsv tests/fixtures
```

The harness checks registration of every UDF, lifecycle callbacks, error mapping
and exact f64 result bits against fixture replay. The document check in
`excel-xll/tests/docs.h` calls exported UDFs, prints the following example with
12 significant digits and compares its lines to this document. A changed line
fails with the first differing line and its line number. It also requires each
registered Excel name once in the function table. A missing document fails.
This harness does not automate Excel itself or test Windows installation prompts.

## Example

Enter these formulas with a leading `=` in Excel (commas are argument separators;
use the separator required by your Excel locale). The examples cover sphere drag,
particle Reynolds number and transient settling, followed by an invalid input.
Numbers in the harness output use 12 significant digits; Excel's displayed cell
format can show fewer digits.

<!-- expected output of the XLL harness example -->
```text
FLUIDPARTICLES.STOKES_DRAG_COEFFICIENT(0.5) = 48
FLUIDPARTICLES.PARTICLE_REYNOLDS_NUMBER(0.1,0.001,1000,0.001) = 100
FLUIDPARTICLES.STOKES_TRANSIENT_VELOCITY(1,1,0,1) = 0.632120558829
FLUIDPARTICLES.STOKES_DRAG_COEFFICIENT(0) = #NUM!
```
