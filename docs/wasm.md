# WebAssembly module and JavaScript wrapper

The `wasm/` crate exposes the 36 C library functions through numbered calls in f64 and f32 precision. It uses a plain C ABI with no host imports, wasm-bindgen, wasm-pack or npm.

## Status

| Part | Content | Status |
|---|---|---|
| 1 | Crate wasm/: call exports for the 36 functions of the C library | done |
| 2 | JavaScript wrapper wasm/js/ with types | done |
| 3 | Gate step: build, types check, fixture replay under Node with equal bits | done |
| 4 | Document, Node example, README | done |

## Install from npm

```sh
npm install @ricemath/fluid-particles
```

Use Node 22 or later. The npm page is https://www.npmjs.com/package/@ricemath/fluid-particles

## Build from source

From the repository root, install the target once (an owner step), then build:

```sh
rustup target add wasm32-unknown-unknown
cargo build --release --target wasm32-unknown-unknown -p ricemath-fluid-particles-wasm
```

The output is `target/wasm32-unknown-unknown/release/ricemath_fluid_particles_wasm.wasm`.
No wasm-bindgen, wasm-pack or npm is needed. The gate does not install targets;
it copies the built module to `target/wasm/ricemath_fluid_particles_wasm.wasm`
for its checks and the example below.

## Module ABI

All addresses are unsigned 32-bit byte offsets into exported `memory`; numbers use WebAssembly little-endian layout. One instance is for one thread; a Rust panic is a trap. All export names below start with `rm_fluidparticles_wasm_`.

| Export suffix | Arguments | Result |
|---|---|---|
| args | count: u32 | u32 address of count zeroed f64 arguments |
| call | function: u32 | i32 status, computes in f64 |
| call_f32 | function: u32 | i32 status, computes in f32 |
| result_ptr | — | u32 address of f64 results |
| result_len | — | u32 result count, one on success, zero on error |
| detail_ptr | — | u32 address of last call detail, 208 bytes |
| function_count | — | u32, always 36 |
| function_name | function: u32 | u32 address of static NUL-terminated name; zero if unknown |
| status_name | status: i32 | u32 address of static NUL-terminated status name |
| version | — | u32 address of static NUL-terminated core version |

Call `args(count)`, refresh views of `memory.buffer`, and write the arguments as f64 at the returned address. Call `call(number)` or `call_f32(number)`, then refresh views again before reading the status, detail and result. Memory growth can detach old JavaScript views. Arguments remain valid until the next `args`; results remain valid until the next call. Do not free or modify returned names or details. The f32 call rounds floating arguments to f32 and widens its single result exactly to f64; law codes are validated before conversion. Each call clears previous results; success clears the entire detail. A malformed call returns 100 with empty field and its fault text in reason. The detail layout is identical to the [C ABI](c-api.md):

| Member | C type | Byte offset |
|---|---|---|
| code | int32_t | 0 |
| set | uint32_t | 4 |
| expected | uint64_t | 8 |
| found | uint64_t | 16 |
| index | uint64_t | 24 |
| expected_value | double | 32 |
| found_value | double | 40 |
| field | char[32] | 48 |
| reason | char[128] | 80 |

Numeric payloads are valid only for the `set` bits: expected 1, found 2, index 4, expected_value 8, found_value 16. Currently these payloads are zero. Text arrays are NUL-terminated UTF-8 with zero-filled tails; `code` equals the returned status.

C status codes are `kind + 256 * (position + 1)` when the C argument position is known (zero-based, including out), otherwise just `kind`. Callback positions include drag and ctx as in C; they are not offsets in the wasm argument list. The field always names the core input. The additional wasm status 100 is `bad_call` for an unknown function number, wrong argument count or invalid law code. Kinds: 0 `ok`, 1 `invalid_input`, 2 `out_of_range`, 3 `no_value`, 4 `no_convergence`, 5 `null_pointer`, 6 `panic`, 7 `unknown_error`; other kinds return `unknown`. Status 258 is `out_of_range`. Law codes: 0 Stokes; 1 Oseen; 2 Schiller-Naumann; 3 Clift-Gauvin; 4 Haider-Levenspiel (sphere); 5 Morrison; 6 Cheng; 7 Khan-Richardson; 8 Swamee-Ojha; 9 Rouse; 10 Haider-Levenspiel (shape); 11 Ganser. Laws 0–9 ignore sphericity (including NaN); laws 10–11 require finite `0 < sphericity <= 1`. Law codes must be whole numbers from 0 to 11. For calls 34–35 choose re_max within the selected law's range.

| Number | Function | Arguments in order |
|---|---|---|
| 0 | particle_reynolds_number | velocity, diameter, rho_fluid, mu |
| 1 | packed_bed_reynolds_number | velocity, diameter, rho_fluid, mu, voidage |
| 2 | archimedes_number | diameter, rho_particle, rho_fluid, mu, g |
| 3 | stokes_drag_coefficient | re |
| 4 | oseen_drag_coefficient | re |
| 5 | schiller_naumann_drag_coefficient | re |
| 6 | clift_gauvin_drag_coefficient | re |
| 7 | haider_levenspiel_drag_coefficient | re |
| 8 | morrison_drag_coefficient | re |
| 9 | cheng_drag_coefficient | re |
| 10 | khan_richardson_drag_coefficient | re |
| 11 | swamee_ojha_drag_coefficient | re |
| 12 | rouse_drag_coefficient | re |
| 13 | haider_levenspiel_shape_drag_coefficient | re, sphericity |
| 14 | ganser_drag_coefficient | re, sphericity |
| 15 | ergun_minimum_fluidization_reynolds | ar, voidage, sphericity |
| 16 | wen_yu_minimum_fluidization_reynolds | ar |
| 17 | chitester_minimum_fluidization_reynolds | ar |
| 18 | grace_minimum_fluidization_reynolds | ar |
| 19 | richardson_zaki_exponent | re, wall_ratio |
| 20 | garside_al_dibouni_exponent | re |
| 21 | rowe_exponent | re |
| 22 | hindered_settling_velocity | v_terminal, voidage, n |
| 23 | expanded_bed_voidage | velocity, v_terminal, n |
| 24 | ergun_pressure_gradient | diameter, voidage, velocity, rho_fluid, mu |
| 25 | kta_pressure_gradient | diameter, voidage, velocity, rho_fluid, mu |
| 26 | kozeny_carman_pressure_gradient | diameter, voidage, velocity, rho_fluid, mu |
| 27 | ergun_superficial_velocity | diameter, voidage, gradient, rho_fluid, mu |
| 28 | stokes_relaxation_time | diameter, rho_particle, mu |
| 29 | stokes_transient_velocity | time, tau, v0, v_terminal |
| 30 | stokes_transient_distance | time, tau, v0, v_terminal |
| 31 | stokes_terminal_velocity | diameter, rho_particle, rho_fluid, mu, g |
| 32 | drag_coefficient | law, sphericity, re |
| 33 | settling_velocity | law, sphericity, diameter, rho_particle, rho_fluid, mu, g |
| 34 | terminal_reynolds_number | law, sphericity, ar, re_max |
| 35 | terminal_velocity | law, sphericity, diameter, rho_particle, rho_fluid, mu, g, re_max |

## JavaScript wrapper

`wasm/js/fluid-particles.js` is an ES module for Node 22 and browsers. Its four
exports are `STATUS`, `LAW`, `FluidParticlesError`, `WASM_FILE` and `load`. The npm
package `@ricemath/fluid-particles` includes hand-written declarations in
`fluid-particles.d.ts` and the module `fluid-particles.wasm` (made by
`wasm/build-npm.sh`, never committed); it has no dependencies.

`await load(source)` accepts an ArrayBuffer, a typed array (including a Node
Buffer), or a WebAssembly.Module. It instantiates with `{}` as the import object
and returns exactly `version`, `exports`, `functionNames`, `f64` and `f32`.
`exports` is the raw instance exports; `functionNames` is the frozen array read
from the module. `await load()` with no argument loads the packaged
`fluid-particles.wasm` next to `fluid-particles.js`: from disk under Node, with
`fetch` in a browser. With a source, the wrapper makes no network requests.

Both precision objects have `call(name, args)` and the 36 named members below.
`call` takes a module function name in snake_case and an array of numbers in the
ABI order. Named members take separate parameters. Both return one JavaScript
number. Function numbers are found by name in the module's metadata.
`f32` rounds each floating point input to f32 in the module and returns an f32
value represented exactly as a JavaScript number. The law code remains an integer.

`LAW` is a frozen object with the 12 codes in the ABI law table above. For
`dragCoefficient`, `settlingVelocity`, `terminalReynoldsNumber` and
`terminalVelocity`, pass a law code and sphericity. The terminal functions take
this code rather than a JavaScript drag function. Codes 0 through 9 ignore
sphericity; shape laws use it. Use consistent units; the units below assume SI,
and `1` means dimensionless. Input units are m for diameter, kg/m³ for densities,
Pa s for mu, m/s² for g, m/s for velocities, s for time and tau, and Pa/m for
gradient. Other inputs are dimensionless.

| Member | Arguments | Result | Unit |
|---|---|---|---|
| call | name, args | Selected function result | As below |
| particleReynoldsNumber | velocity, diameter, rhoFluid, mu | Reynolds number | 1 |
| packedBedReynoldsNumber | velocity, diameter, rhoFluid, mu, voidage | Reynolds number | 1 |
| archimedesNumber | diameter, rhoParticle, rhoFluid, mu, g | Archimedes number | 1 |
| stokesDragCoefficient | re | Drag coefficient | 1 |
| oseenDragCoefficient | re | Drag coefficient | 1 |
| schillerNaumannDragCoefficient | re | Drag coefficient | 1 |
| cliftGauvinDragCoefficient | re | Drag coefficient | 1 |
| haiderLevenspielDragCoefficient | re | Drag coefficient | 1 |
| morrisonDragCoefficient | re | Drag coefficient | 1 |
| chengDragCoefficient | re | Drag coefficient | 1 |
| khanRichardsonDragCoefficient | re | Drag coefficient | 1 |
| swameeOjhaDragCoefficient | re | Drag coefficient | 1 |
| rouseDragCoefficient | re | Drag coefficient | 1 |
| haiderLevenspielShapeDragCoefficient | re, sphericity | Drag coefficient | 1 |
| ganserDragCoefficient | re, sphericity | Drag coefficient | 1 |
| ergunMinimumFluidizationReynolds | ar, voidage, sphericity | Reynolds number | 1 |
| wenYuMinimumFluidizationReynolds | ar | Reynolds number | 1 |
| chitesterMinimumFluidizationReynolds | ar | Reynolds number | 1 |
| graceMinimumFluidizationReynolds | ar | Reynolds number | 1 |
| richardsonZakiExponent | re, wallRatio | Exponent | 1 |
| garsideAlDibouniExponent | re | Exponent | 1 |
| roweExponent | re | Exponent | 1 |
| hinderedSettlingVelocity | vTerminal, voidage, n | Velocity | m/s |
| expandedBedVoidage | velocity, vTerminal, n | Voidage | 1 |
| ergunPressureGradient | diameter, voidage, velocity, rhoFluid, mu | Pressure gradient | Pa/m |
| ktaPressureGradient | diameter, voidage, velocity, rhoFluid, mu | Pressure gradient | Pa/m |
| kozenyCarmanPressureGradient | diameter, voidage, velocity, rhoFluid, mu | Pressure gradient | Pa/m |
| ergunSuperficialVelocity | diameter, voidage, gradient, rhoFluid, mu | Velocity | m/s |
| stokesRelaxationTime | diameter, rhoParticle, mu | Relaxation time | s |
| stokesTransientVelocity | time, tau, v0, vTerminal | Velocity | m/s |
| stokesTransientDistance | time, tau, v0, vTerminal | Distance | m |
| stokesTerminalVelocity | diameter, rhoParticle, rhoFluid, mu, g | Velocity | m/s |
| dragCoefficient | law, sphericity, re | Drag coefficient | 1 |
| settlingVelocity | law, sphericity, diameter, rhoParticle, rhoFluid, mu, g | Velocity | m/s |
| terminalReynoldsNumber | law, sphericity, ar, reMax | Reynolds number | 1 |
| terminalVelocity | law, sphericity, diameter, rhoParticle, rhoFluid, mu, g, reMax | Velocity | m/s |

A nonzero status throws `FluidParticlesError`. Its `status` is the complete ABI
status, `kind` is `status & 255`, `code` is the module's status name, `position`
is the zero-based C argument position or -1, and `field` and `reason` are the
UTF-8 detail texts. Its name is `FluidParticlesError`; its message combines the
code, status and nonempty detail texts. `STATUS` is the frozen set of error kinds
listed above, plus `BAD_CALL: 100`. An unknown function name throws status 100
without invoking a numbered call. Wrong argument counts and invalid law codes
also produce status 100 with position -1. A WebAssembly trap remains a trap.

## Use from Node

With Node 22, run an ES module from the repository root (or adjust the paths
relative to your script and working directory):

```js
import { readFileSync } from 'node:fs';
import { load, LAW } from './wasm/js/fluid-particles.js';

const m = await load(readFileSync(
  'target/wasm32-unknown-unknown/release/ricemath_fluid_particles_wasm.wasm'));
console.log(m.f64.stokesDragCoefficient(0.5));
console.log(m.f64.settlingVelocity(LAW.SCHILLER_NAUMANN, 1,
  1e-4, 2650, 1000, 1e-3, 9.81));
```

## Uncertainty

See also the guide [Numbers with an uncertainty](https://github.com/ricemath/ricemath-fluid-particles/blob/main/docs/guide/numbers-with-an-uncertainty.md).

Plain calls do not change: a call with only numbers keeps its signature, return type, errors and
result bits. Every function that takes plain real numbers also accepts `{ value, stdDev }` records
under the same name, mixed with numbers. A number is exact (standard deviation zero). The result
holds `value`, `stdDev`, `gradient` (in plain argument order), `warnings` and `unavailable`.

```js
const r = f64.stokesDragCoefficient({ value: 0.25, stdDev: 0.00025 });
console.log(r.value, r.stdDev, r.gradient[0]);
```

The inputs of a record call are independent. For linked inputs call
`f64.propagate(name, values, stdDevs, correlation)` with a correlation matrix, or combine the
returned gradient yourself: the variance is the sum of
`gradient[i] * gradient[j] * stdDev[i] * stdDev[j] * correlation[i][j]`.

When a value plus or minus two standard deviations leaves a range, `warnings` holds a `near_limit`
entry that names the input, and `console.warn` is called. At a corner the standard deviation is
`u + s` (see [uncertainty-scope.md](uncertainty-scope.md)); a jump throws `unavailable`. A bad
standard deviation throws `bad_std_dev` with field `std_dev`; an Uncertain object is refused.

The module exports `rm_fluidparticles_wasm_propagate` and `rm_fluidparticles_wasm_propagate_f32`
for the numbered functions. The arguments are the values, then the standard deviations, then an
optional row-major correlation matrix. The result is `value`, `std_dev`, a note code and the
gradient. `rm_fluidparticles_wasm_argument_names` gives the argument names. The rows of
`wasm/src/propagate_table.rs` are made by `tools/gen_wasm_propagate.py`, and the overloads of
`wasm/js/fluid-particles.d.ts` by `tools/gen_wasm_dts.py`; do not edit them by hand.

### Particle motion (`basset_history_force`, `particle_trajectory_step`)

WebAssembly does not offer these two functions. The module takes a fixed count of plain numbers and gives back one number. `basset_history_force` takes an array of any length. `particle_trajectory_step` gives four numbers and takes a drag callback.

## Rules

- One instance is for one thread. Use a separate instance for each thread.
- The module has no imports; callers supply its bytes to `load`.
- The `f32` object rounds each floating point input to f32 and gives f32 values
  represented exactly as JavaScript numbers.
- The terminal functions take a drag law code, sphericity and `reMax`, within
  the law's range. A JavaScript drag function is not offered; Rust and C take
  a function.
- Units are those of the caller: use one consistent set per call, for example
  SI, as in [PLAN.md](../PLAN.md), design point C2.
- A Rust panic is a `WebAssembly.RuntimeError`.
- Install `@ricemath/fluid-particles` with the npm command above. If the registry
  does not have the requested version, use the source build steps above.
- A browser example page is not made yet.

## Tests and proof of equal bits

After the C library steps, `tools/gate.sh` builds the release module for
`wasm32-unknown-unknown` and runs the Node checks. It prints a `SKIPPED:` line
when Node or that Rust target is unavailable.

`wasm/examples/fixture_results.rs` reads the generated fixture pair by column
name and checks the native dispatcher against direct core calls and fixture
error kinds and fields. `wasm/tests/check-types.mjs` compares JavaScript exports,
value declarations, both precision objects and package metadata.
`wasm/tests/replay.mjs` requires an import-free module and replays the native
results through its raw exports, comparing statuses, result counts, result bits
and error fields. It also checks named wrappers against `call` and raw exports,
the Stokes result and error, and the root package version.

`wasm/tests/missing.mjs` covers the 13 functions that the wrapper lacked (the wall factors of
Di Felice, Francis, Haberman and Sayre and Munroe; the dimensionless diameter and velocity;
the Ferguson and Church velocity; the Stokes number; the drag laws of Holzer and Sommerfeld,
Tran-Cong and Hadamard and Rybczynski; the Hadamard and Rybczynski factor and terminal
velocity). It reads the rows of `tests/data/` in place, in f64 and f32, with the bound of the
Rust tests, and checks one invalid input for each function. `wasm/js/README.md` lists them
with units and errors and gives real example output.

Native output has tab-separated columns `R`, precision, function, file:line,
comma-separated 16-digit f64 argument bits, status, result bits (or `-`), and
field (or `-`). Its final line is `END 4322`: 2162 f64 rows and 2160 f32 rows.
Successful checks print `types check: 4 exports, 6 declarations, 37 members match`
and `wasm replay: 4322 fixture rows with equal bits (f64 2162, f32 2160), 27 wrapper checks`.

## Example

[`wasm/js/example.mjs`](../wasm/js/example.mjs) uses the same inputs as the
[C example](c-api.md): a grain of diameter 1e-4 m, particle density 2650 kg/m³,
fluid density 1000 kg/m³, viscosity 1e-3 Pa s and gravity 9.81 m/s². The
`Callback terminal velocity` label matches the C output; here the terminal
function selects the Schiller-Naumann law by code.

After the gate has built and copied the module, run:

```sh
node wasm/js/example.mjs target/wasm/ricemath_fluid_particles_wasm.wasm
```

The gate compares its output with this block, which also equals the C example
output. The numbers below were copied from a run of the Node example.

<!-- expected output of wasm/js/example.mjs -->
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
