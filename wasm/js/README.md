# @ricemath/fluid-particles

This package calculates the drag coefficient of spheres and of non-spherical particles, terminal settling velocity, hindered settling, Ergun packed-bed pressure gradient and minimum fluidization, in f64 and f32.
Every number comes from the packaged `fluid-particles.wasm` file.
The JavaScript wrapper computes nothing.

## Install

```sh
npm install @ricemath/fluid-particles
```

Use Node 22 or later.
The package is an ES module only.

## Example (Node)

```js
import { load, LAW, FluidParticlesError } from '@ricemath/fluid-particles';

const m = await load(); // reads the packaged fluid-particles.wasm
console.log(m.f64.stokesDragCoefficient(0.5)); // 48
console.log(m.f64.dragCoefficient(LAW.GANSER, 0.7, 10)); // 5.982893585336514
try { m.f64.stokesDragCoefficient(2); } catch (e) {
  if (e instanceof FluidParticlesError) console.log(e.code, e.field); // out_of_range re
}
```

## Example (browser)

`load()` with no argument fetches `fluid-particles.wasm` from the folder of `fluid-particles.js`.
If a bundler moves the .wasm file, fetch the bytes yourself and pass them to `load`.
`load` also accepts a compiled `WebAssembly.Module`.

```js
import { load } from '@ricemath/fluid-particles';

const bytes = await (await fetch('/assets/fluid-particles.wasm')).arrayBuffer();
const m = await load(bytes);
// or: const m = await load(await WebAssembly.compile(bytes));
```

## Functions

`load()` returns `version`, `exports`, `functionNames`, `f64` and `f32`.
The objects `f64` and `f32` have the same members.
All members are listed in `fluid-particles.d.ts`.

| Member | What it does |
|---|---|
| `call(name, args)` | Calls a function by its snake_case name with an array of numbers. |
| `particleReynoldsNumber`, `packedBedReynoldsNumber`, `archimedesNumber` | Dimensionless numbers. |
| `stokesDragCoefficient`, `oseenDragCoefficient`, `schillerNaumannDragCoefficient`, `cliftGauvinDragCoefficient`, `haiderLevenspielDragCoefficient`, `morrisonDragCoefficient`, `chengDragCoefficient`, `khanRichardsonDragCoefficient`, `swameeOjhaDragCoefficient`, `rouseDragCoefficient` | Drag coefficient of a sphere from Re. |
| `haiderLevenspielShapeDragCoefficient`, `ganserDragCoefficient` | Drag coefficient of a non-spherical particle from Re and sphericity. |
| `dragCoefficient(law, sphericity, re)` | Drag coefficient with a law code from `LAW`. |
| `settlingVelocity`, `terminalReynoldsNumber`, `terminalVelocity` | Settling and terminal values with a law code. |
| `stokesRelaxationTime`, `stokesTransientVelocity`, `stokesTransientDistance`, `stokesTerminalVelocity` | Stokes-regime motion. |
| `richardsonZakiExponent`, `garsideAlDibouniExponent`, `roweExponent`, `hinderedSettlingVelocity`, `expandedBedVoidage` | Hindered settling. |
| `ergunPressureGradient`, `ktaPressureGradient`, `kozenyCarmanPressureGradient`, `ergunSuperficialVelocity` | Packed-bed pressure gradient. |
| `ergunMinimumFluidizationReynolds`, `wenYuMinimumFluidizationReynolds`, `chitesterMinimumFluidizationReynolds`, `graceMinimumFluidizationReynolds` | Minimum fluidization. |

The package also exports `STATUS`, `LAW` and `WASM_FILE`.

## Errors

A function that fails throws `FluidParticlesError`.
Its members are `status`, `kind` (`status & 255`), `code` (the status name of the module), `position` (the zero-based argument position or -1), `field` and `reason`.
The `STATUS` object has these kinds: OK 0, INVALID_INPUT 1, OUT_OF_RANGE 2, NO_VALUE 3, NO_CONVERGENCE 4, NULL_POINTER 5, PANIC 6, UNKNOWN_ERROR 7 and BAD_CALL 100.
An unknown function name, a wrong argument count or a wrong law code gives BAD_CALL.
A WebAssembly trap stays a trap.

## Numbers and accuracy

Each function takes and returns JavaScript numbers.
The `f64` object computes in f64.
The `f32` object rounds each input to f32 and returns an f32 value as a JavaScript number.
Law codes are integers.
Use one consistent set of units for each call, for example SI: m, kg/m³, Pa s, m/s², m/s, s and Pa/m.
Other inputs are dimensionless.
The module gives the same bits as the native Rust build on the fixture rows of the repository.
A correlation outside its stated range returns an error. It does not extrapolate.
Use one instance for one thread.

## Documentation

Read the full document at https://github.com/ricemath/ricemath-fluid-particles/blob/HEAD/docs/wasm.md

## Licence

MIT OR Apache-2.0, at your option. See LICENSE-MIT, LICENSE-APACHE and NOTICE in the package.
