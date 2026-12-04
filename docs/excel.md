# Excel Office.js add-in

The add-in exposes drag, settling, packed-bed and fluidization formulas in the `FLUIDPARTICLES` namespace,
using f64 only and no runtime npm dependency.

## Status

Nothing is published on AppSource or npm. The Office.js chain is complete; the native [XLL
chain](excel-xll.md), over the C library, follows.

## Functions

Enter `=FLUIDPARTICLES.<ID>(...)` with arguments in the order below. Examples use English separators (decimal
points and commas); local Excel settings may differ. All numeric inputs must be finite. Units assume SI; keep
units consistent per call. Reynolds and Archimedes numbers, drag coefficients, voidages, sphericities and
exponents are dimensionless. Terminal solves return velocity magnitudes; transient and hindered velocities may
be signed.

The Excel name is the namespace followed by the id in `excel/generated/functions.json`. Rust names refer to
the public core functions; the worksheet terminal functions select a law code in place of a callback.

| Excel name | Arguments in order, units and input bounds | Rust function |
|---|---|---|
| `FLUIDPARTICLES.STOKES_DRAG_COEFFICIENT` | `re`: Particle Reynolds number (dimensionless), 0 < re <= 1. | `stokes_drag_coefficient` |
| `FLUIDPARTICLES.OSEEN_DRAG_COEFFICIENT` | `re`: Particle Reynolds number (dimensionless), 0 < re <= 5. | `oseen_drag_coefficient` |
| `FLUIDPARTICLES.SCHILLER_NAUMANN_DRAG_COEFFICIENT` | `re`: Particle Reynolds number (dimensionless), 0 < re <= 1000. | `schiller_naumann_drag_coefficient` |
| `FLUIDPARTICLES.CLIFT_GAUVIN_DRAG_COEFFICIENT` | `re`: Particle Reynolds number (dimensionless), 0 < re <= 300000. | `clift_gauvin_drag_coefficient` |
| `FLUIDPARTICLES.HAIDER_LEVENSPIEL_DRAG_COEFFICIENT` | `re`: Particle Reynolds number (dimensionless), finite, 0 < re <= 260000. | `haider_levenspiel_drag_coefficient` |
| `FLUIDPARTICLES.MORRISON_DRAG_COEFFICIENT` | `re`: Particle Reynolds number (dimensionless), finite, 0 < re <= 1000000. | `morrison_drag_coefficient` |
| `FLUIDPARTICLES.ALMEDEIJ_DRAG_COEFFICIENT` | `re`: Particle Reynolds number (dimensionless), finite, 0 < re <= 1000000. | `almedeij_drag_coefficient` |
| `FLUIDPARTICLES.CEYLAN_DRAG_COEFFICIENT` | `re`: Particle Reynolds number (dimensionless), finite, 0.1 <= re <= 1000000. | `ceylan_drag_coefficient` |
| `FLUIDPARTICLES.CHENG_DRAG_COEFFICIENT` | `re`: Particle Reynolds number (dimensionless), finite, 0 < re <= 200000. | `cheng_drag_coefficient` |
| `FLUIDPARTICLES.KHAN_RICHARDSON_DRAG_COEFFICIENT` | `re`: Particle Reynolds number (dimensionless), finite, 0 < re <= 100000. | `khan_richardson_drag_coefficient` |
| `FLUIDPARTICLES.SWAMEE_OJHA_DRAG_COEFFICIENT` | `re`: Particle Reynolds number (dimensionless), finite, 0 < re <= 150000. | `swamee_ojha_drag_coefficient` |
| `FLUIDPARTICLES.ROUSE_DRAG_COEFFICIENT` | `re`: Particle Reynolds number (dimensionless), finite, 0 < re <= 200000. | `rouse_drag_coefficient` |
| `FLUIDPARTICLES.ENGELUND_HANSEN_DRAG_COEFFICIENT` | `re`: Particle Reynolds number (dimensionless), finite, 0 < re <= 200000. | `engelund_hansen_drag_coefficient` |
| `FLUIDPARTICLES.GRAF_DRAG_COEFFICIENT` | `re`: Particle Reynolds number (dimensionless), finite, 0 < re <= 200000. | `graf_drag_coefficient` |
| `FLUIDPARTICLES.MIKHAILOV_FREIRE_DRAG_COEFFICIENT` | `re`: Particle Reynolds number (dimensionless), finite, 0 < re <= 118300. | `mikhailov_freire_drag_coefficient` |
| `FLUIDPARTICLES.WEN_YU_VOIDAGE_INERTIAL` | `sphericity`: Particle sphericity (dimensionless), finite, 0 < sphericity <= 1. | `wen_yu_voidage_inertial` |
| `FLUIDPARTICLES.WEN_YU_VOIDAGE_VISCOUS` | `sphericity`: Particle sphericity (dimensionless), finite, 0 < sphericity <= 1. | `wen_yu_voidage_viscous` |
| `FLUIDPARTICLES.FLUIDIZED_BED_PRESSURE_DROP` | `height`: Bed height (m), finite, height > 0.; `voidage`: Fluid volume fraction (dimensionless), finite, 0 < voidage < 1.; `rho_particle`: Particle density (kg/m^3), finite, rho_particle > rho_fluid.; `rho_fluid`: Fluid density (kg/m^3), finite, rho_fluid > 0.; `g`: Acceleration (m/s^2), finite, g > 0. | `fluidized_bed_pressure_drop` |
| `FLUIDPARTICLES.BED_HEIGHT_AT_VOIDAGE` | `height0`: Initial bed height (m), finite, height0 > 0.; `voidage0`: Initial fluid volume fraction (dimensionless), finite, 0 < voidage0 < 1.; `voidage`: Fluid volume fraction (dimensionless), finite, 0 < voidage < 1. | `bed_height_at_voidage` |
| `FLUIDPARTICLES.ERGUN_MINIMUM_FLUIDIZATION_REYNOLDS` | `ar`: Archimedes number (dimensionless), finite, ar >= 0.; `voidage`: Fluid volume fraction (dimensionless), finite, 0 < voidage < 1.; `sphericity`: Particle sphericity (dimensionless), finite, 0 < sphericity <= 1. | `ergun_minimum_fluidization_reynolds` |
| `FLUIDPARTICLES.WEN_YU_MINIMUM_FLUIDIZATION_REYNOLDS` | `ar`: Archimedes number (dimensionless), finite, ar >= 0. | `wen_yu_minimum_fluidization_reynolds` |
| `FLUIDPARTICLES.CHITESTER_MINIMUM_FLUIDIZATION_REYNOLDS` | `ar`: Archimedes number (dimensionless), finite, ar >= 0. | `chitester_minimum_fluidization_reynolds` |
| `FLUIDPARTICLES.GRACE_MINIMUM_FLUIDIZATION_REYNOLDS` | `ar`: Archimedes number (dimensionless), finite, ar >= 0. | `grace_minimum_fluidization_reynolds` |
| `FLUIDPARTICLES.RICHARDSON_MINIMUM_FLUIDIZATION_REYNOLDS` | `ar`: Archimedes number (dimensionless), finite, ar >= 0. | `richardson_minimum_fluidization_reynolds` |
| `FLUIDPARTICLES.SAXENA_VOGEL_MINIMUM_FLUIDIZATION_REYNOLDS` | `ar`: Archimedes number (dimensionless), finite, ar >= 0. | `saxena_vogel_minimum_fluidization_reynolds` |
| `FLUIDPARTICLES.BABU_MINIMUM_FLUIDIZATION_REYNOLDS` | `ar`: Archimedes number (dimensionless), finite, ar >= 0. | `babu_minimum_fluidization_reynolds` |
| `FLUIDPARTICLES.THONGLIMP_MINIMUM_FLUIDIZATION_REYNOLDS` | `ar`: Archimedes number (dimensionless), finite, ar >= 0. | `thonglimp_minimum_fluidization_reynolds` |
| `FLUIDPARTICLES.RICHARDSON_ZAKI_EXPONENT` | `re`: Terminal Reynolds number (dimensionless), finite, re >= 0.; `wall_ratio`: Particle/vessel diameter ratio (dimensionless), finite, 0 <= wall_ratio < 1. | `richardson_zaki_exponent` |
| `FLUIDPARTICLES.GARSIDE_AL_DIBOUNI_EXPONENT` | `re`: Terminal Reynolds number (dimensionless), finite, re >= 0. | `garside_al_dibouni_exponent` |
| `FLUIDPARTICLES.ROWE_EXPONENT` | `re`: Terminal Reynolds number (dimensionless), finite, re >= 0. | `rowe_exponent` |
| `FLUIDPARTICLES.HINDERED_SETTLING_VELOCITY` | `v_terminal`: Signed terminal velocity (m/s), finite.; `voidage`: Fluid volume fraction (dimensionless), finite, 0 < voidage <= 1.; `n`: Exponent (dimensionless), finite, n >= 0. | `hindered_settling_velocity` |
| `FLUIDPARTICLES.EXPANDED_BED_VOIDAGE` | `velocity`: Superficial velocity (m/s), finite, 0 <= velocity <= v_terminal.; `v_terminal`: Terminal velocity (m/s), finite, v_terminal > 0.; `n`: Exponent (dimensionless), finite, n > 0. | `expanded_bed_voidage` |
| `FLUIDPARTICLES.PARTICLE_REYNOLDS_NUMBER` | `velocity`: Relative velocity (m/s), finite.; `diameter`: Particle diameter (m), finite, > 0.; `rho_fluid`: Fluid density (kg/m^3), finite, > 0.; `mu`: Dynamic viscosity (Pa s), finite, > 0. | `particle_reynolds_number` |
| `FLUIDPARTICLES.PACKED_BED_REYNOLDS_NUMBER` | `velocity`: Superficial velocity (m/s), finite.; `diameter`: Particle diameter (m), finite, > 0.; `rho_fluid`: Fluid density (kg/m^3), finite, > 0.; `mu`: Dynamic viscosity (Pa s), finite, > 0.; `voidage`: Bed voidage (dimensionless), 0 < voidage < 1. | `packed_bed_reynolds_number` |
| `FLUIDPARTICLES.ARCHIMEDES_NUMBER` | `diameter`: Particle diameter (m), finite, > 0.; `rho_particle`: Particle density (kg/m^3), finite, > 0.; `rho_fluid`: Fluid density (kg/m^3), finite, > 0.; `mu`: Dynamic viscosity (Pa s), finite, > 0.; `g`: Gravity (m/s^2), finite, > 0. | `archimedes_number` |
| `FLUIDPARTICLES.ERGUN_PRESSURE_GRADIENT` | `diameter`: Particle diameter (m), finite, > 0.; `voidage`: Bed voidage (dimensionless), 0 < voidage < 1.; `velocity`: Superficial velocity (m/s), finite.; `rho_fluid`: Fluid density (kg/m^3), finite, > 0.; `mu`: Dynamic viscosity (Pa s), finite, > 0. | `ergun_pressure_gradient` |
| `FLUIDPARTICLES.KTA_PRESSURE_GRADIENT` | `diameter`: Particle diameter (m), finite, > 0.; `voidage`: Bed voidage (dimensionless), 0 < voidage < 1.; `velocity`: Superficial velocity (m/s), finite.; `rho_fluid`: Fluid density (kg/m^3), finite, > 0.; `mu`: Dynamic viscosity (Pa s), finite, > 0. | `kta_pressure_gradient` |
| `FLUIDPARTICLES.KOZENY_CARMAN_PRESSURE_GRADIENT` | `diameter`: Particle diameter (m), finite, > 0.; `voidage`: Bed voidage (dimensionless), 0 < voidage < 1.; `velocity`: Superficial velocity (m/s), finite.; `rho_fluid`: Fluid density (kg/m^3), finite, > 0.; `mu`: Dynamic viscosity (Pa s), finite, > 0. | `kozeny_carman_pressure_gradient` |
| `FLUIDPARTICLES.ERGUN_SUPERFICIAL_VELOCITY` | `diameter`: Particle diameter (m), finite, > 0.; `voidage`: Bed voidage (dimensionless), 0 < voidage < 1.; `gradient`: Pressure gradient (Pa/m), finite.; `rho_fluid`: Fluid density (kg/m^3), finite, > 0.; `mu`: Dynamic viscosity (Pa s), finite, > 0. | `ergun_superficial_velocity` |
| `FLUIDPARTICLES.STOKES_TERMINAL_VELOCITY` | `diameter`: Particle diameter (m), finite, > 0.; `rho_particle`: Particle density (kg/m^3), finite, > 0.; `rho_fluid`: Fluid density (kg/m^3), finite, > 0.; `mu`: Dynamic viscosity (Pa s), finite, > 0.; `g`: Gravity (m/s^2), finite, > 0. | `stokes_terminal_velocity` |
| `FLUIDPARTICLES.HAIDER_LEVENSPIEL_SHAPE_DRAG_COEFFICIENT` | `re`: Particle Reynolds number (dimensionless), finite, > 0.; `sphericity`: Sphericity (dimensionless), 0 < sphericity <= 1. | `haider_levenspiel_shape_drag_coefficient` |
| `FLUIDPARTICLES.GANSER_DRAG_COEFFICIENT` | `re`: Particle Reynolds number (dimensionless), finite, > 0.; `sphericity`: Sphericity (dimensionless), 0 < sphericity <= 1. | `ganser_drag_coefficient` |
| `FLUIDPARTICLES.DRAG_COEFFICIENT` | `law`: Drag law code (number of the LAW table).; `sphericity`: Sphericity (dimensionless), 0 < sphericity <= 1.; `re`: Particle Reynolds number (dimensionless), finite, > 0. | `drag_coefficient` |
| `FLUIDPARTICLES.SETTLING_VELOCITY` | `law`: Drag law code (number of the LAW table).; `sphericity`: Sphericity (dimensionless), 0 < sphericity <= 1.; `diameter`: Particle diameter (m), finite, > 0.; `rho_particle`: Particle density (kg/m^3), finite, > 0.; `rho_fluid`: Fluid density (kg/m^3), finite, > 0.; `mu`: Dynamic viscosity (Pa s), finite, > 0.; `g`: Gravity (m/s^2), finite, > 0. | `settling_velocity` |
| `FLUIDPARTICLES.TERMINAL_REYNOLDS_NUMBER` | `law`: Drag law code (number of the LAW table).; `sphericity`: Sphericity (dimensionless), 0 < sphericity <= 1.; `ar`: Archimedes number (dimensionless), finite, > 0.; `re_max`: Upper search bound of the Reynolds number (dimensionless), finite, > 0. | `terminal_reynolds_number` |
| `FLUIDPARTICLES.TERMINAL_VELOCITY` | `law`: Drag law code (number of the LAW table).; `sphericity`: Sphericity (dimensionless), 0 < sphericity <= 1.; `diameter`: Particle diameter (m), finite, > 0.; `rho_particle`: Particle density (kg/m^3), finite, > 0.; `rho_fluid`: Fluid density (kg/m^3), finite, > 0.; `mu`: Dynamic viscosity (Pa s), finite, > 0.; `g`: Gravity (m/s^2), finite, > 0.; `re_max`: Upper search bound of the Reynolds number (dimensionless), finite, > 0. | `terminal_velocity` |
| `FLUIDPARTICLES.STOKES_RELAXATION_TIME` | `diameter`: Particle diameter (m), finite, > 0.; `rho_particle`: Particle density (kg/m^3), finite, > 0.; `mu`: Dynamic viscosity (Pa s), finite, > 0. | `stokes_relaxation_time` |
| `FLUIDPARTICLES.STOKES_TRANSIENT_VELOCITY` | `time`: Time (s), finite, >= 0.; `tau`: Relaxation time (s), finite, > 0.; `v0`: Initial velocity (m/s), finite.; `v_terminal`: Terminal velocity (m/s), finite. | `stokes_transient_velocity` |
| `FLUIDPARTICLES.STOKES_TRANSIENT_DISTANCE` | `time`: Time (s), finite, >= 0.; `tau`: Relaxation time (s), finite, > 0.; `v0`: Initial velocity (m/s), finite.; `v_terminal`: Terminal velocity (m/s), finite. | `stokes_transient_distance` |

Additional correlation limits apply to the table:

- `HAIDER_LEVENSPIEL_SHAPE_DRAG_COEFFICIENT`: Re <= 260000 and
  sphericity >= 0.026. `GANSER_DRAG_COEFFICIENT`: Re <= 100000 and sphericity >= 0.1.
- Packed-bed velocity and pressure gradient must be >= 0.
  `KTA_PRESSURE_GRADIENT` requires 0.36 <= voidage <= 0.42 and
  1 <= Re′ <= 100000. `KOZENY_CARMAN_PRESSURE_GRADIENT` requires Re′ <= 10,
  where Re′ = rho_fluid velocity diameter / (mu (1 - voidage)).
- `STOKES_TERMINAL_VELOCITY` requires the resulting particle Re <= 1.
  The Archimedes number and terminal solves use the magnitude of the density
  difference and allow equal densities (zero result). Terminal Reynolds ar may
  be zero, despite the stricter description in the generated metadata.
- Dispatch and terminal functions obey the selected law's Re and sphericity
  limits. A terminal root must be <= re_max, and every evaluated drag value must
  lie inside the law's range. The solver does not extrapolate.

The `law` argument uses these codes from `wasm/js/fluid-particles.js`:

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

Codes 0 through 9 ignore sphericity; use 1. Codes 10 and 11 use the shape bounds above. A standalone
correlation in the function table need not have a law code.

Rust's `terminal_reynolds_number` and `terminal_velocity` accept drag closures; the C library also offers
callbacks. These have no Excel form: cells use numeric law codes. See [wasm](wasm.md) for the ABI and [the
Rust API](../README.md) for units.

## Errors

| Core or wrapper error kind | Excel cell |
|---|---|
| InvalidInput (1), NoValue (3) | `#NUM!` |
| OutOfRange (2), NoConvergence (4) | `#VALUE!` |
| NullPointer (5), Panic status (6), UnknownError (7), BadCall (100) | `#VALUE!` |

Hover over an error cell to see `field: reason`. An empty reason uses the wrapper's code text; an empty field
is omitted. No current core error maps to `#N/A`. Exceptions other than `FluidParticlesError` pass through
unchanged, including wasm panic traps (`WebAssembly.RuntimeError`).

Stokes at Re = 0 gives `#NUM!`; Re = 2 gives `#VALUE!` (outside the range). No formula extrapolates or
substitutes a value on failure.

## How it works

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

## Build and sideload

These are **owner steps**. Use Node 22, TypeScript and the Rust wasm target. The gate does not install
packages or targets, sideload or publish the add-in.

1. Build and stage the module from the repository root:

   ```sh
   cargo build --offline --locked -j 2 --release --target wasm32-unknown-unknown -p ricemath-fluid-particles-wasm
   mkdir -p target/wasm
   cp target/wasm32-unknown-unknown/release/ricemath_fluid_particles_wasm.wasm target/wasm/ricemath_fluid_particles_wasm.wasm
   node excel/tools/addin.mjs build target/excel/dist
   ```

2. Serve `target/excel/dist` over HTTPS on `localhost:3000`, using a certificate
   trusted by the Excel host. The manifest's URLs are placeholders for local
   sideloading, not a deployed service. Keep the complete output tree:
   `excel/src/functions.html`, `excel/src/register.js`,
   `excel/src/ricemath_fluid_particles_wasm.wasm`,
   `excel/generated/functions.json` and `wasm/js/fluid-particles.js` must resolve
   relative to that server root. The host must support the manifest's
   `CustomFunctionsRuntime` and `SharedRuntime` requirements.
3. In Excel, use **Insert > Add-ins > Upload My Add-in** and select
   `target/excel/dist/manifest.xml`. Wait for runtime initialization, then enter
   a formula from the example. The exact upload UI depends on the host and tenant.
4. The online `office-addin-manifest validate target/excel/dist/manifest.xml`
   command is an owner check with a separately installed validator. It can use
   the network; the offline gate runs only the repository's local manifest check.

The owner supplies HTTPS hosting, trusted certificates and Office access.

## Lint and tests

Install host tools outside the repository as an owner step:

```sh
npm install --prefix ~/.local/share/ricemath-js-tools typescript eslint typescript-eslint prettier @types/node
```

Put the prefix's `node_modules/.bin` on PATH; `RICEMATH_JS_TOOLS` selects another prefix. The gate never runs
`npm install`.

Run `nice -n 10 tools/gate.sh` from the repository. Its Excel steps are:

- `node excel/tools/addin.mjs functions-json --check` compares generated metadata.
- `tsc -p excel/tsconfig.json --noEmit` and a strict NodeNext types check of
  `excel/tests/*.test.ts` check source and tests. The standalone example can be included explicitly in the same NodeNext
  types check by adding `excel/examples/example.ts` to its file arguments.
- `eslint --config excel/eslint.config.mjs --max-warnings 0 excel/src excel/tests`
  applies typescript-eslint strict rules. `prettier --config excel/package.json
  --check excel` checks all add-in files, including the example.
- `node excel/tools/addin.mjs check-manifest` checks local resources, XML,
  namespace and version without an online service.
- Set `RICEMATH_FLUID_PARTICLES_WASM` to the staged module and
  `RICEMATH_FLUID_PARTICLES_RESULTS` to `target/wasm/fixture_results.tsv`, then run
  `node --experimental-strip-types --test excel/tests/*.test.ts` without Excel.
  Replay checks f64 results and errors. `docs.test.ts` checks output (reporting the
  changed line), exact source, sections and every id. Missing inputs fail.
- `node excel/tools/addin.mjs build target/excel/dist` builds the add-in.

Use `// eslint-disable-next-line <rule> -- <reason>` on the smallest applicable line for ESLint exceptions;
this example and its tests need none. Documentation tests run offline in less than one minute. The gate must
end with `GATE GREEN`.

## Example

Run the checked example after staging the wasm module:

```sh
node --experimental-strip-types excel/examples/example.ts target/wasm/ricemath_fluid_particles_wasm.wasm
```

Five numeric formulas cover drag, dimensionless numbers, hindered settling, packed beds and fluidization. Two
errors show hover messages. Output is captured from the example, not entered as reference fixture values.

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

Source of [`excel/examples/example.ts`](../excel/examples/example.ts):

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
