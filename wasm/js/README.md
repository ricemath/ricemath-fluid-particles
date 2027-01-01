# @ricemath/fluid-particles, for JavaScript and TypeScript

**Languages:** [Rust](https://github.com/ricemath/ricemath-fluid-particles/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fluid-particles/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fluid-particles/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-fluid-particles/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-fluid-particles/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-fluid-particles/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-fluid-particles/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-fluid-particles/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-fluid-particles/blob/main/docs/ada.md) | [COBOL](https://github.com/ricemath/ricemath-fluid-particles/blob/main/cobol/README.md) | [Kotlin](https://github.com/ricemath/ricemath-fluid-particles/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-fluid-particles/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-fluid-particles/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-fluid-particles/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-fluid-particles/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-fluid-particles/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-fluid-particles/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-fluid-particles/blob/main/vb/README.md)

This library calculates how small particles move through a fluid. A fluid is a gas or a liquid. For example, you can ask how fast a grain of sand sinks in a river. You can also ask how much pressure you lose when water flows through a tube that is full of gravel. Engineers, scientists and students use it to size filters, settling tanks and fluidized beds. You give it sizes, densities and fluid properties in SI units (metres, kilograms, seconds). It gives you a number back, or an error that says what is wrong with your input. It never guesses outside the range where a published method is valid.

In this package the calculation runs in a WebAssembly module (a small program that Node and browsers can run). The JavaScript code only passes numbers to the module and back. The package has type declarations for TypeScript.

## Install

```sh
npm install @ricemath/fluid-particles
```

- Version: 0.1.1 is on npm (released 2026-12-12).
- Node: use Node 22 or later.
- Browsers: any browser that runs WebAssembly and ES modules.
- Platform: any. The module is the same on every platform.
- The package is an ES module only. Use `import`, not `require`.

The import line:

```js
import { load, LAW, STATUS, FluidParticlesError, WASM_FILE } from '@ricemath/fluid-particles';
```

## Quick start

A program that gets a result (Node). `load()` reads the packaged `fluid-particles.wasm`. It gives an object with `f64` (double precision) and `f32` (single precision). Save the program as an `.mjs` file and run it with `node`.

```js
import { load, LAW } from '@ricemath/fluid-particles';

const { f64 } = await load(); // reads the packaged fluid-particles.wasm
console.log(f64.stokesDragCoefficient(0.5)); // 48
console.log(f64.dragCoefficient(LAW.GANSER, 0.7, 10)); // 5.982893585336514
```

A program that shows an error. A value outside the range of a method throws `FluidParticlesError`.

```js
import { load, FluidParticlesError } from '@ricemath/fluid-particles';

const { f64 } = await load();
try {
  f64.stokesDragCoefficient(2); // Re is above 1
} catch (e) {
  if (!(e instanceof FluidParticlesError)) throw e;
  console.log(e.code); // out_of_range
  console.log(e.position); // 0
  console.log(e.field); // re
}
```

In the browser, `load()` with no argument fetches `fluid-particles.wasm` from the folder of `fluid-particles.js`. If a bundler moves the .wasm file, fetch the bytes yourself and pass them to `load`. `load` also accepts a compiled `WebAssembly.Module`.

```js
import { load } from '@ricemath/fluid-particles';

const bytes = await (await fetch('/assets/fluid-particles.wasm')).arrayBuffer();
const { f64 } = await load(bytes);
// or: const { f64 } = await load(await WebAssembly.compile(bytes));
```

## Functions

`load()` returns an object with `version`, `exports`, `functionNames`, `f64` and `f32`. The objects `f64` and `f32` have the same functions. `f64.call(name, args)` calls a function by its snake_case name with an array of numbers. The package also exports `STATUS`, `LAW` and `WASM_FILE`.

Each example in this section follows this start. It prints the value that the comment shows.

```js
import { load, LAW } from '@ricemath/fluid-particles';
const { f64, f32 } = await load();
```

| Group | Functions |
|---|---|
| Dimensionless numbers | [`particleReynoldsNumber`](#particlereynoldsnumber), [`packedBedReynoldsNumber`](#packedbedreynoldsnumber), [`archimedesNumber`](#archimedesnumber) |
| Drag of a sphere | [`stokesDragCoefficient`](#stokesdragcoefficient), [`oseenDragCoefficient`](#oseendragcoefficient), [`schillerNaumannDragCoefficient`](#schillernaumanndragcoefficient), [`cliftGauvinDragCoefficient`](#cliftgauvindragcoefficient), [`haiderLevenspielDragCoefficient`](#haiderlevenspieldragcoefficient), [`morrisonDragCoefficient`](#morrisondragcoefficient), [`chengDragCoefficient`](#chengdragcoefficient), [`khanRichardsonDragCoefficient`](#khanrichardsondragcoefficient), [`swameeOjhaDragCoefficient`](#swameeojhadragcoefficient), [`rouseDragCoefficient`](#rousedragcoefficient) |
| Drag of a non-spherical particle | [`haiderLevenspielShapeDragCoefficient`](#haiderlevenspielshapedragcoefficient), [`ganserDragCoefficient`](#ganserdragcoefficient) |
| Terminal velocity | [`terminalReynoldsNumber`](#terminalreynoldsnumber), [`terminalVelocity`](#terminalvelocity), [`stokesTerminalVelocity`](#stokesterminalvelocity) |
| Settling over time | [`stokesRelaxationTime`](#stokesrelaxationtime), [`stokesTransientVelocity`](#stokestransientvelocity), [`stokesTransientDistance`](#stokestransientdistance) |
| Hindered settling and bed expansion | [`richardsonZakiExponent`](#richardsonzakiexponent), [`garsideAlDibouniExponent`](#garsidealdibouniexponent), [`roweExponent`](#roweexponent), [`hinderedSettlingVelocity`](#hinderedsettlingvelocity), [`expandedBedVoidage`](#expandedbedvoidage) |
| Packed bed pressure drop | [`ergunPressureGradient`](#ergunpressuregradient), [`ktaPressureGradient`](#ktapressuregradient), [`kozenyCarmanPressureGradient`](#kozenycarmanpressuregradient), [`ergunSuperficialVelocity`](#ergunsuperficialvelocity) |
| Minimum fluidization | [`ergunMinimumFluidizationReynolds`](#ergunminimumfluidizationreynolds), [`wenYuMinimumFluidizationReynolds`](#wenyuminimumfluidizationreynolds), [`chitesterMinimumFluidizationReynolds`](#chitesterminimumfluidizationreynolds), [`graceMinimumFluidizationReynolds`](#graceminimumfluidizationreynolds) |
| Choose the drag law | [`dragCoefficient`](#dragcoefficient), [`settlingVelocity`](#settlingvelocity) |

Law codes for the `law` inputs: `LAW.STOKES` 0, `LAW.OSEEN` 1, `LAW.SCHILLER_NAUMANN` 2, `LAW.CLIFT_GAUVIN` 3, `LAW.HAIDER_LEVENSPIEL` 4, `LAW.MORRISON` 5, `LAW.CHENG` 6, `LAW.KHAN_RICHARDSON` 7, `LAW.SWAMEE_OJHA` 8, `LAW.ROUSE` 9, `LAW.HAIDER_LEVENSPIEL_SHAPE` 10 and `LAW.GANSER` 11.

### `particleReynoldsNumber`

**In plain words:** Tells you if the flow around a moving particle is smooth or turbulent. You need it before you pick a drag law.

- **Call:** `f64.particleReynoldsNumber(velocity, diameter, rhoFluid, mu)` in double precision (f64). `f32.particleReynoldsNumber(velocity, diameter, rhoFluid, mu)` in single precision (f32): it rounds each input to f32 and gives an f32 value. `f64.call('particle_reynolds_number', [velocity, diameter, rhoFluid, mu])` is the same call by name.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `velocity` | number | m/s | speed of the particle against the fluid | It must be finite. |
| `diameter` | number | m | particle diameter | It must be more than 0. |
| `rhoFluid` | number | kg/m^3 | fluid density | It must be more than 0. |
| `mu` | number | Pa s | fluid viscosity | It must be more than 0. |

- **Result:** a JavaScript `number`. The Reynolds number `Re` (no unit).
- **Errors:** the call throws `FluidParticlesError`. Its `code` is one of:
  - `invalid_input`: An input is not finite, or a positive input is 0 or less. Give finite values that are inside the limits of the input table.
  - `no_value`: The result is too large for the number type. Use smaller inputs.
- **Example:** the first line is f64 and the second line is f32.

```js
console.log(f64.particleReynoldsNumber(0.01, 1e-4, 1000, 1e-3)); // 1
console.log(f32.particleReynoldsNumber(0.01, 1e-4, 1000, 1e-3)); // 0.9999999403953552
```

- **Method:** It multiplies density, speed and diameter, and divides by the viscosity.

### `packedBedReynoldsNumber`

**In plain words:** Tells you if the flow between the grains of a packed bed is smooth or turbulent. Use it for a bed of particles, not for one particle.

- **Call:** `f64.packedBedReynoldsNumber(velocity, diameter, rhoFluid, mu, voidage)` in double precision (f64). `f32.packedBedReynoldsNumber(velocity, diameter, rhoFluid, mu, voidage)` in single precision (f32): it rounds each input to f32 and gives an f32 value. `f64.call('packed_bed_reynolds_number', [velocity, diameter, rhoFluid, mu, voidage])` is the same call by name.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `velocity` | number | m/s | speed of the fluid if the bed were empty | It must be finite. |
| `diameter` | number | m | grain diameter | It must be more than 0. |
| `rhoFluid` | number | kg/m^3 | fluid density | It must be more than 0. |
| `mu` | number | Pa s | fluid viscosity | It must be more than 0. |
| `voidage` | number | no unit | the part of the bed volume that is empty | It must be more than 0 and less than 1. |

- **Result:** a JavaScript `number`. The bed Reynolds number `Re'` (no unit).
- **Errors:** the call throws `FluidParticlesError`. Its `code` is one of:
  - `invalid_input`: An input is not finite, or a positive input is 0 or less. Give finite values that are inside the limits of the input table.
  - `invalid_input`: `voidage` is 0 or less, or 1 or more. Give finite values that are inside the limits of the input table.
  - `no_value`: The result is too large for the number type. Use smaller inputs.
- **Example:** the first line is f64 and the second line is f32.

```js
console.log(f64.packedBedReynoldsNumber(0.01, 1e-3, 1000, 1e-3, 0.4)); // 16.666666666666668
console.log(f32.packedBedReynoldsNumber(0.01, 1e-3, 1000, 1e-3, 0.4)); // 16.66666603088379
```

- **Method:** It takes the particle Reynolds number and divides it by one minus the voidage.

### `archimedesNumber`

**In plain words:** Tells you how strongly gravity drives a particle through a fluid, compared with the drag of the fluid. You need it to find the terminal speed.

- **Call:** `f64.archimedesNumber(diameter, rhoParticle, rhoFluid, mu, g)` in double precision (f64). `f32.archimedesNumber(diameter, rhoParticle, rhoFluid, mu, g)` in single precision (f32): it rounds each input to f32 and gives an f32 value. `f64.call('archimedes_number', [diameter, rhoParticle, rhoFluid, mu, g])` is the same call by name.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `diameter` | number | m | particle diameter | It must be more than 0. |
| `rhoParticle` | number | kg/m^3 | particle density | It must be more than 0. |
| `rhoFluid` | number | kg/m^3 | fluid density | It must be more than 0. |
| `mu` | number | Pa s | fluid viscosity | It must be more than 0. |
| `g` | number | m/s^2 | gravity | It must be more than 0. |

- **Result:** a JavaScript `number`. The Archimedes number `Ar` (no unit).
- **Errors:** the call throws `FluidParticlesError`. Its `code` is one of:
  - `invalid_input`: An input is not finite, or is 0 or less. Give finite values that are inside the limits of the input table.
  - `no_value`: The result is too large for the number type. Use smaller inputs.
- **Example:** the first line is f64 and the second line is f32.

```js
console.log(f64.archimedesNumber(1e-4, 2650, 1000, 1e-3, 9.81)); // 16.186500000000002
console.log(f32.archimedesNumber(1e-4, 2650, 1000, 1e-3, 9.81)); // 16.186498641967773
```

- **Method:** It combines the density difference, gravity, diameter and viscosity in one number.

### `stokesDragCoefficient`

**In plain words:** Gives the drag on a sphere when the flow is very slow and smooth. Use it for tiny particles in a thick fluid.

- **Call:** `f64.stokesDragCoefficient(re)` in double precision (f64). `f32.stokesDragCoefficient(re)` in single precision (f32): it rounds each input to f32 and gives an f32 value. `f64.call('stokes_drag_coefficient', [re])` is the same call by name.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | number | no unit | the particle Reynolds number | It must be finite, more than 0, and at most 1. |

- **Result:** a JavaScript `number`. The drag coefficient `Cd` (no unit).
- **Errors:** the call throws `FluidParticlesError`. Its `code` is one of:
  - `invalid_input`: `re` is not finite, or is 0 or less. Give finite values that are inside the limits of the input table.
  - `out_of_range`: `re` is above 1. The crate does not go outside the range of the method. Give a value inside the range of this method, or use another function for this range.
  - `no_value`: The result is too large for the number type. Use smaller inputs.
- **Example:** the first line is f64 and the second line is f32.

```js
console.log(f64.stokesDragCoefficient(0.5)); // 48
console.log(f32.stokesDragCoefficient(0.5)); // 48
```

- **Method:** It divides 24 by the Reynolds number.

### `oseenDragCoefficient`

**In plain words:** Gives the drag on a sphere for slow flow, a little more exact than the Stokes value.

- **Call:** `f64.oseenDragCoefficient(re)` in double precision (f64). `f32.oseenDragCoefficient(re)` in single precision (f32): it rounds each input to f32 and gives an f32 value. `f64.call('oseen_drag_coefficient', [re])` is the same call by name.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | number | no unit | the particle Reynolds number | It must be finite, more than 0, and at most 5. |

- **Result:** a JavaScript `number`. The drag coefficient `Cd` (no unit).
- **Errors:** the call throws `FluidParticlesError`. Its `code` is one of:
  - `invalid_input`: `re` is not finite, or is 0 or less. Give finite values that are inside the limits of the input table.
  - `out_of_range`: `re` is above 5. The crate does not go outside the range of the method. Give a value inside the range of this method, or use another function for this range.
  - `no_value`: The result is too large for the number type. Use smaller inputs.
- **Example:** the first line is f64 and the second line is f32.

```js
console.log(f64.oseenDragCoefficient(0.5)); // 52.5
console.log(f32.oseenDragCoefficient(0.5)); // 52.5
```

- **Method:** It is the Stokes value with one correction term.

### `schillerNaumannDragCoefficient`

**In plain words:** Gives the drag on a sphere for flow from slow up to fast but not yet chaotic. It is a good default for many sand and droplet jobs.

- **Call:** `f64.schillerNaumannDragCoefficient(re)` in double precision (f64). `f32.schillerNaumannDragCoefficient(re)` in single precision (f32): it rounds each input to f32 and gives an f32 value. `f64.call('schiller_naumann_drag_coefficient', [re])` is the same call by name.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | number | no unit | the particle Reynolds number | It must be finite, more than 0, and at most 1000. |

- **Result:** a JavaScript `number`. The drag coefficient `Cd` (no unit).
- **Errors:** the call throws `FluidParticlesError`. Its `code` is one of:
  - `invalid_input`: `re` is not finite, or is 0 or less. Give finite values that are inside the limits of the input table.
  - `out_of_range`: `re` is above 1000. The crate does not go outside the range of the method. Give a value inside the range of this method, or use another function for this range.
  - `no_value`: The result is too large for the number type. Use smaller inputs.
- **Example:** the first line is f64 and the second line is f32.

```js
console.log(f64.schillerNaumannDragCoefficient(0.5)); // 52.47223781442398
console.log(f32.schillerNaumannDragCoefficient(0.5)); // 52.47223663330078
```

- **Method:** It is the Stokes value with a correction for faster flow.

### `cliftGauvinDragCoefficient`

**In plain words:** Gives the drag on a sphere over a very wide range of flow speed. Use it when the flow can be fast.

- **Call:** `f64.cliftGauvinDragCoefficient(re)` in double precision (f64). `f32.cliftGauvinDragCoefficient(re)` in single precision (f32): it rounds each input to f32 and gives an f32 value. `f64.call('clift_gauvin_drag_coefficient', [re])` is the same call by name.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | number | no unit | the particle Reynolds number | It must be finite, more than 0, and at most 3e5. |

- **Result:** a JavaScript `number`. The drag coefficient `Cd` (no unit).
- **Errors:** the call throws `FluidParticlesError`. Its `code` is one of:
  - `invalid_input`: `re` is not finite, or is 0 or less. Give finite values that are inside the limits of the input table.
  - `out_of_range`: `re` is above 3e5. The crate does not go outside the range of the method. Give a value inside the range of this method, or use another function for this range.
  - `no_value`: The result is too large for the number type. Use smaller inputs.
- **Example:** the first line is f64 and the second line is f32.

```js
console.log(f64.cliftGauvinDragCoefficient(0.5)); // 52.5634321504796
console.log(f32.cliftGauvinDragCoefficient(0.5)); // 52.56343078613281
```

- **Method:** It uses a published curve fit of measured data.

### `haiderLevenspielDragCoefficient`

**In plain words:** Gives the drag on a sphere with the sphere form of the Haider and Levenspiel fit.

- **Call:** `f64.haiderLevenspielDragCoefficient(re)` in double precision (f64). `f32.haiderLevenspielDragCoefficient(re)` in single precision (f32): it rounds each input to f32 and gives an f32 value. `f64.call('haider_levenspiel_drag_coefficient', [re])` is the same call by name.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | number | no unit | the particle Reynolds number | It must be finite, more than 0, and at most 2.6e5. |

- **Result:** a JavaScript `number`. The drag coefficient `Cd` (no unit).
- **Errors:** the call throws `FluidParticlesError`. Its `code` is one of:
  - `invalid_input`: `re` is not finite, or is 0 or less. Give finite values that are inside the limits of the input table.
  - `out_of_range`: `re` is above 2.6e5. The crate does not go outside the range of the method. Give a value inside the range of this method, or use another function for this range.
  - `no_value`: The result is too large for the number type. Use smaller inputs.
- **Example:** the first line is f64 and the second line is f32.

```js
console.log(f64.haiderLevenspielDragCoefficient(0.5)); // 53.540208769812196
console.log(f32.haiderLevenspielDragCoefficient(0.5)); // 53.54020690917969
```

- **Method:** It uses a published curve fit of measured data.

### `morrisonDragCoefficient`

**In plain words:** Gives the drag on a sphere for the widest range of the sphere fits of this library.

- **Call:** `f64.morrisonDragCoefficient(re)` in double precision (f64). `f32.morrisonDragCoefficient(re)` in single precision (f32): it rounds each input to f32 and gives an f32 value. `f64.call('morrison_drag_coefficient', [re])` is the same call by name.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | number | no unit | the particle Reynolds number | It must be finite, more than 0, and at most 1e6. |

- **Result:** a JavaScript `number`. The drag coefficient `Cd` (no unit).
- **Errors:** the call throws `FluidParticlesError`. Its `code` is one of:
  - `invalid_input`: `re` is not finite, or is 0 or less. Give finite values that are inside the limits of the input table.
  - `out_of_range`: `re` is above 1e6. The crate does not go outside the range of the method. Give a value inside the range of this method, or use another function for this range.
  - `no_value`: The result is too large for the number type. Use smaller inputs.
- **Example:** the first line is f64 and the second line is f32.

```js
console.log(f64.morrisonDragCoefficient(0.5)); // 48.43883825398966
console.log(f32.morrisonDragCoefficient(0.5)); // 48.43883514404297
```

- **Method:** It uses a published curve fit of measured data.

### `chengDragCoefficient`

**In plain words:** Gives the drag on a sphere with a short formula by Cheng. Use it when you want a simple explicit formula.

- **Call:** `f64.chengDragCoefficient(re)` in double precision (f64). `f32.chengDragCoefficient(re)` in single precision (f32): it rounds each input to f32 and gives an f32 value. `f64.call('cheng_drag_coefficient', [re])` is the same call by name.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | number | no unit | the particle Reynolds number | It must be finite, more than 0, and at most 2e5. |

- **Result:** a JavaScript `number`. The drag coefficient `Cd` (no unit).
- **Errors:** the call throws `FluidParticlesError`. Its `code` is one of:
  - `invalid_input`: `re` is not finite, or is 0 or less. Give finite values that are inside the limits of the input table.
  - `out_of_range`: `re` is above 2e5. The crate does not go outside the range of the method. Give a value inside the range of this method, or use another function for this range.
  - `no_value`: The result is too large for the number type. Use smaller inputs.
- **Example:** the first line is f64 and the second line is f32.

```js
console.log(f64.chengDragCoefficient(0.5)); // 50.70039475350972
console.log(f32.chengDragCoefficient(0.5)); // 50.70039367675781
```

- **Method:** It adds two simple terms that follow the Reynolds number.

### `khanRichardsonDragCoefficient`

**In plain words:** Gives the drag on a sphere with a short formula by Khan and Richardson.

- **Call:** `f64.khanRichardsonDragCoefficient(re)` in double precision (f64). `f32.khanRichardsonDragCoefficient(re)` in single precision (f32): it rounds each input to f32 and gives an f32 value. `f64.call('khan_richardson_drag_coefficient', [re])` is the same call by name.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | number | no unit | the particle Reynolds number | It must be finite, more than 0, and at most 1e5. |

- **Result:** a JavaScript `number`. The drag coefficient `Cd` (no unit).
- **Errors:** the call throws `FluidParticlesError`. Its `code` is one of:
  - `invalid_input`: `re` is not finite, or is 0 or less. Give finite values that are inside the limits of the input table.
  - `out_of_range`: `re` is above 1e5. The crate does not go outside the range of the method. Give a value inside the range of this method, or use another function for this range.
  - `no_value`: The result is too large for the number type. Use smaller inputs.
- **Example:** the first line is f64 and the second line is f32.

```js
console.log(f64.khanRichardsonDragCoefficient(0.5)); // 51.32679447944558
console.log(f32.khanRichardsonDragCoefficient(0.5)); // 51.32679748535156
```

- **Method:** It uses a published explicit curve fit.

### `swameeOjhaDragCoefficient`

**In plain words:** Gives the drag on a sphere with a short formula by Swamee and Ojha.

- **Call:** `f64.swameeOjhaDragCoefficient(re)` in double precision (f64). `f32.swameeOjhaDragCoefficient(re)` in single precision (f32): it rounds each input to f32 and gives an f32 value. `f64.call('swamee_ojha_drag_coefficient', [re])` is the same call by name.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | number | no unit | the particle Reynolds number | It must be finite, more than 0, and at most 1.5e5. |

- **Result:** a JavaScript `number`. The drag coefficient `Cd` (no unit).
- **Errors:** the call throws `FluidParticlesError`. Its `code` is one of:
  - `invalid_input`: `re` is not finite, or is 0 or less. Give finite values that are inside the limits of the input table.
  - `out_of_range`: `re` is above 1.5e5. The crate does not go outside the range of the method. Give a value inside the range of this method, or use another function for this range.
  - `no_value`: The result is too large for the number type. Use smaller inputs.
- **Example:** the first line is f64 and the second line is f32.

```js
console.log(f64.swameeOjhaDragCoefficient(0.5)); // 51.289693205494174
console.log(f32.swameeOjhaDragCoefficient(0.5)); // 51.289695739746094
```

- **Method:** It uses a published explicit curve fit.

### `rouseDragCoefficient`

**In plain words:** Gives the drag on a sphere with the simple formula that Rouse proposed.

- **Call:** `f64.rouseDragCoefficient(re)` in double precision (f64). `f32.rouseDragCoefficient(re)` in single precision (f32): it rounds each input to f32 and gives an f32 value. `f64.call('rouse_drag_coefficient', [re])` is the same call by name.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | number | no unit | the particle Reynolds number | It must be finite, more than 0, and at most 2e5. |

- **Result:** a JavaScript `number`. The drag coefficient `Cd` (no unit).
- **Errors:** the call throws `FluidParticlesError`. Its `code` is one of:
  - `invalid_input`: `re` is not finite, or is 0 or less. Give finite values that are inside the limits of the input table.
  - `out_of_range`: `re` is above 2e5. The crate does not go outside the range of the method. Give a value inside the range of this method, or use another function for this range.
  - `no_value`: The result is too large for the number type. Use smaller inputs.
- **Example:** the first line is f64 and the second line is f32.

```js
console.log(f64.rouseDragCoefficient(0.5)); // 52.58264068711929
console.log(f32.rouseDragCoefficient(0.5)); // 52.5826416015625
```

- **Method:** It uses a published explicit curve fit.

### `haiderLevenspielShapeDragCoefficient`

**In plain words:** Gives the drag on a grain that is not round, when you know its sphericity.

- **Call:** `f64.haiderLevenspielShapeDragCoefficient(re, sphericity)` in double precision (f64). `f32.haiderLevenspielShapeDragCoefficient(re, sphericity)` in single precision (f32): it rounds each input to f32 and gives an f32 value. `f64.call('haider_levenspiel_shape_drag_coefficient', [re, sphericity])` is the same call by name.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | number | no unit | the particle Reynolds number | It must be finite, more than 0, and at most 2.6e5. |
| `sphericity` | number | no unit | how close the particle is to a sphere | It must be more than 0 and at most 1. Use 1 for a sphere. |

- **Result:** a JavaScript `number`. The drag coefficient `Cd` (no unit).
- **Errors:** the call throws `FluidParticlesError`. Its `code` is one of:
  - `invalid_input`: `re` or `sphericity` is not finite, or is 0 or less, or `sphericity` is above 1. Give finite values that are inside the limits of the input table.
  - `out_of_range`: `re` is above 2.6e5. Give a value inside the range of this method, or use another function for this range.
  - `out_of_range`: `sphericity` is below 0.026. Give a value inside the range of this method, or use another function for this range.
  - `no_value`: The result is too large for the number type. Use smaller inputs.
- **Example:** the first line is f64 and the second line is f32.

```js
console.log(f64.haiderLevenspielShapeDragCoefficient(10, 0.7)); // 5.2157164449229505
console.log(f32.haiderLevenspielShapeDragCoefficient(10, 0.7)); // 5.215717315673828
```

- **Method:** It uses a published curve fit that has the sphericity as a parameter.

### `ganserDragCoefficient`

**In plain words:** Gives the drag on a grain of about equal size in all directions (such as a cube or a rounded stone), when you know its sphericity.

- **Call:** `f64.ganserDragCoefficient(re, sphericity)` in double precision (f64). `f32.ganserDragCoefficient(re, sphericity)` in single precision (f32): it rounds each input to f32 and gives an f32 value. `f64.call('ganser_drag_coefficient', [re, sphericity])` is the same call by name.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | number | no unit | the particle Reynolds number | It must be finite, more than 0, and at most 1e5. |
| `sphericity` | number | no unit | how close the particle is to a sphere | It must be more than 0 and at most 1. Use 1 for a sphere. |

- **Result:** a JavaScript `number`. The drag coefficient `Cd` (no unit).
- **Errors:** the call throws `FluidParticlesError`. Its `code` is one of:
  - `invalid_input`: `re` or `sphericity` is not finite, or is 0 or less, or `sphericity` is above 1. Give finite values that are inside the limits of the input table.
  - `out_of_range`: `re` is above 1e5. Give a value inside the range of this method, or use another function for this range.
  - `out_of_range`: `sphericity` is below 0.1. Give a value inside the range of this method, or use another function for this range.
  - `no_value`: The result is too large for the number type. Use smaller inputs.
- **Example:** the first line is f64 and the second line is f32.

```js
console.log(f64.ganserDragCoefficient(10, 0.7)); // 5.982893585336514
console.log(f32.ganserDragCoefficient(10, 0.7)); // 5.982892990112305
```

- **Method:** It uses a published curve fit for isometric particles.

### `terminalReynoldsNumber`

**In plain words:** Finds the Reynolds number of a particle that falls at its steady speed. Use it when you pick the drag law yourself.

- **Call:** `f64.terminalReynoldsNumber(law, sphericity, ar, reMax)` in double precision (f64). `f32.terminalReynoldsNumber(law, sphericity, ar, reMax)` in single precision (f32): it rounds each input to f32 and gives an f32 value. `f64.call('terminal_reynolds_number', [law, sphericity, ar, reMax])` is the same call by name.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `law` | number | LAW code (integer) | the drag law, a code from `LAW` | It must be a code that the package knows. |
| `sphericity` | number | no unit | how close the particle is to a sphere | It must be more than 0 and at most 1. Use 1 for a sphere. |
| `ar` | number | no unit | the Archimedes number | It must be finite and 0 or more. |
| `reMax` | number | no unit | the largest Reynolds number that your drag law accepts | It must be finite and more than 0. |

- **Result:** a JavaScript `number`. The Reynolds number at the steady speed (no unit).
- **Errors:** the call throws `FluidParticlesError`. Its `code` is one of:
  - `invalid_input`: `ar` or `re_max` is not valid. Give finite values that are inside the limits of the input table.
  - `out_of_range`: The answer is above `re_max`. Give a value inside the range of this method, or use another function for this range.
  - Your drag function gives an error. The function passes that error on.
- **Example:** the first line is f64 and the second line is f32.

```js
console.log(f64.terminalReynoldsNumber(LAW.SCHILLER_NAUMANN, 1, 1000, 1000)); // 23.87750136974763
console.log(f32.terminalReynoldsNumber(LAW.SCHILLER_NAUMANN, 1, 1000, 1000)); // 23.87750244140625
```

- **Method:** It solves the balance of gravity and drag by bracketing and bisection.

### `terminalVelocity`

**In plain words:** Tells you how fast a particle falls at a steady speed in a fluid, with the drag law that you give. Use it for sand in water, dust in air and similar jobs.

- **Call:** `f64.terminalVelocity(law, sphericity, diameter, rhoParticle, rhoFluid, mu, g, reMax)` in double precision (f64). `f32.terminalVelocity(law, sphericity, diameter, rhoParticle, rhoFluid, mu, g, reMax)` in single precision (f32): it rounds each input to f32 and gives an f32 value. `f64.call('terminal_velocity', [law, sphericity, diameter, rhoParticle, rhoFluid, mu, g, reMax])` is the same call by name.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `law` | number | LAW code (integer) | the drag law, a code from `LAW` | It must be a code that the package knows. |
| `sphericity` | number | no unit | how close the particle is to a sphere | It must be more than 0 and at most 1. Use 1 for a sphere. |
| `diameter` | number | m | particle diameter | It must be more than 0. |
| `rhoParticle` | number | kg/m^3 | particle density | It must be more than 0. |
| `rhoFluid` | number | kg/m^3 | fluid density | It must be more than 0. |
| `mu` | number | Pa s | fluid viscosity | It must be more than 0. |
| `g` | number | m/s^2 | gravity | It must be more than 0. |
| `reMax` | number | no unit | the largest Reynolds number that your drag law accepts | It must be more than 0. |

- **Result:** a JavaScript `number`. The steady speed, in m/s.
- **Errors:** the call throws `FluidParticlesError`. Its `code` is one of:
  - `invalid_input`: An input is not finite, or is 0 or less. Give finite values that are inside the limits of the input table.
  - `out_of_range`: The answer is above `re_max`. Give a value inside the range of this method, or use another function for this range.
  - Your drag function gives an error. The function passes that error on.
- **Example:** the first line is f64 and the second line is f32.

```js
console.log(f64.terminalVelocity(LAW.SCHILLER_NAUMANN, 1, 1e-4, 2650, 1000, 1e-3, 9.81, 1000)); // 0.007969635822931833
console.log(f32.terminalVelocity(LAW.SCHILLER_NAUMANN, 1, 1e-4, 2650, 1000, 1e-3, 9.81, 1000)); // 0.007969635538756847
```

- **Method:** It finds the Reynolds number from the force balance, then turns it into a speed.

### `stokesTerminalVelocity`

**In plain words:** Tells you how fast a small particle falls in a thick fluid. It is the quick closed formula for slow flow.

- **Call:** `f64.stokesTerminalVelocity(diameter, rhoParticle, rhoFluid, mu, g)` in double precision (f64). `f32.stokesTerminalVelocity(diameter, rhoParticle, rhoFluid, mu, g)` in single precision (f32): it rounds each input to f32 and gives an f32 value. `f64.call('stokes_terminal_velocity', [diameter, rhoParticle, rhoFluid, mu, g])` is the same call by name.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `diameter` | number | m | particle diameter | It must be more than 0. |
| `rhoParticle` | number | kg/m^3 | particle density | It must be more than 0. |
| `rhoFluid` | number | kg/m^3 | fluid density | It must be more than 0. |
| `mu` | number | Pa s | fluid viscosity | It must be more than 0. |
| `g` | number | m/s^2 | gravity | It must be more than 0. |

- **Result:** a JavaScript `number`. The steady speed, in m/s.
- **Errors:** the call throws `FluidParticlesError`. Its `code` is one of:
  - `invalid_input`: An input is not finite, or is 0 or less. Give finite values that are inside the limits of the input table.
  - The particle Reynolds number of the answer is above 1 (`OutOfRange`, named `diameter`).
- **Example:** the first line is f64 and the second line is f32.

```js
console.log(f64.stokesTerminalVelocity(1e-4, 2650, 1000, 1e-3, 9.81)); // 0.0089925
console.log(f32.stokesTerminalVelocity(1e-4, 2650, 1000, 1e-3, 9.81)); // 0.00899249967187643
```

- **Method:** It uses the Stokes formula: gravity times diameter squared times the density difference, divided by 18 times the viscosity.

### `stokesRelaxationTime`

**In plain words:** Tells you how long a particle needs to adjust to a new fluid speed. A short time means that it follows the fluid fast.

- **Call:** `f64.stokesRelaxationTime(diameter, rhoParticle, mu)` in double precision (f64). `f32.stokesRelaxationTime(diameter, rhoParticle, mu)` in single precision (f32): it rounds each input to f32 and gives an f32 value. `f64.call('stokes_relaxation_time', [diameter, rhoParticle, mu])` is the same call by name.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `diameter` | number | m | particle diameter | It must be more than 0. |
| `rhoParticle` | number | kg/m^3 | particle density | It must be more than 0. |
| `mu` | number | Pa s | fluid viscosity | It must be more than 0. |

- **Result:** a JavaScript `number`. The relaxation time `tau`, in s.
- **Errors:** the call throws `FluidParticlesError`. Its `code` is one of:
  - `invalid_input`: An input is not finite, or is 0 or less. Give finite values that are inside the limits of the input table.
- **Example:** the first line is f64 and the second line is f32.

```js
console.log(f64.stokesRelaxationTime(1e-4, 2650, 1e-3)); // 0.0014722222222222224
console.log(f32.stokesRelaxationTime(1e-4, 2650, 1e-3)); // 0.0014722221530973911
```

- **Method:** It uses the Stokes formula: density times diameter squared, divided by 18 times the viscosity.

### `stokesTransientVelocity`

**In plain words:** Tells you how fast a particle moves some time after it starts to fall or to slow down.

- **Call:** `f64.stokesTransientVelocity(time, tau, v0, vTerminal)` in double precision (f64). `f32.stokesTransientVelocity(time, tau, v0, vTerminal)` in single precision (f32): it rounds each input to f32 and gives an f32 value. `f64.call('stokes_transient_velocity', [time, tau, v0, vTerminal])` is the same call by name.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `time` | number | s | time since the start | It must be 0 or more. |
| `tau` | number | s | the relaxation time | It must be more than 0. |
| `v0` | number | m/s | the speed at the start | It must be finite. |
| `vTerminal` | number | m/s | the steady speed | It must be finite. |

- **Result:** a JavaScript `number`. The speed at `time`, in m/s.
- **Errors:** the call throws `FluidParticlesError`. Its `code` is one of:
  - `invalid_input`: An input is not finite, `time` is negative, or `tau` is 0 or less. Give finite values that are inside the limits of the input table.
- **Example:** the first line is f64 and the second line is f32.

```js
console.log(f64.stokesTransientVelocity(0.01, 0.0074, 0, 0.009)); // 0.006669988446882444
console.log(f32.stokesTransientVelocity(0.01, 0.0074, 0, 0.009)); // 0.006669988390058279
```

- **Method:** The speed moves from `v0` to `v_terminal` with an exponential decay.

### `stokesTransientDistance`

**In plain words:** Tells you how far a particle has moved some time after it starts to fall or to slow down.

- **Call:** `f64.stokesTransientDistance(time, tau, v0, vTerminal)` in double precision (f64). `f32.stokesTransientDistance(time, tau, v0, vTerminal)` in single precision (f32): it rounds each input to f32 and gives an f32 value. `f64.call('stokes_transient_distance', [time, tau, v0, vTerminal])` is the same call by name.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `time` | number | s | time since the start | It must be 0 or more. |
| `tau` | number | s | the relaxation time | It must be more than 0. |
| `v0` | number | m/s | the speed at the start | It must be finite. |
| `vTerminal` | number | m/s | the steady speed | It must be finite. |

- **Result:** a JavaScript `number`. The distance moved, in m.
- **Errors:** the call throws `FluidParticlesError`. Its `code` is one of:
  - `invalid_input`: An input is not finite, `time` is negative, or `tau` is 0 or less. Give finite values that are inside the limits of the input table.
- **Example:** the first line is f64 and the second line is f32.

```js
console.log(f64.stokesTransientDistance(0.01, 0.0074, 0, 0.009)); // 0.00004064208549306991
console.log(f32.stokesTransientDistance(0.01, 0.0074, 0, 0.009)); // 0.00004064208405907266
```

- **Method:** It adds up the speed over time in closed form.

### `richardsonZakiExponent`

**In plain words:** Gives the exponent that tells how strongly a crowd of particles slows the settling. It also counts the effect of the tube wall.

- **Call:** `f64.richardsonZakiExponent(re, wallRatio)` in double precision (f64). `f32.richardsonZakiExponent(re, wallRatio)` in single precision (f32): it rounds each input to f32 and gives an f32 value. `f64.call('richardson_zaki_exponent', [re, wallRatio])` is the same call by name.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | number | no unit | the particle Reynolds number | It must be finite and 0 or more. |
| `wallRatio` | number | no unit | particle diameter divided by tube diameter | It must be 0 or more and less than 1. |

- **Result:** a JavaScript `number`. The exponent `n` (no unit).
- **Errors:** the call throws `FluidParticlesError`. Its `code` is one of:
  - `invalid_input`: `re` or `wall_ratio` is not finite or is out of its limits. Give finite values that are inside the limits of the input table.
- **Example:** the first line is f64 and the second line is f32.

```js
console.log(f64.richardsonZakiExponent(10, 0.01)); // 3.677739726773423
console.log(f32.richardsonZakiExponent(10, 0.01)); // 3.677739381790161
```

- **Method:** It uses the published Richardson and Zaki fit.

### `garsideAlDibouniExponent`

**In plain words:** Gives the exponent for the slowdown of a crowd of particles, with the method of Garside and Al-Dibouni.

- **Call:** `f64.garsideAlDibouniExponent(re)` in double precision (f64). `f32.garsideAlDibouniExponent(re)` in single precision (f32): it rounds each input to f32 and gives an f32 value. `f64.call('garside_al_dibouni_exponent', [re])` is the same call by name.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | number | no unit | the particle Reynolds number | It must be finite and 0 or more. |

- **Result:** a JavaScript `number`. The exponent `n` (no unit).
- **Errors:** the call throws `FluidParticlesError`. Its `code` is one of:
  - `invalid_input`: `re` is not finite or is negative. Give finite values that are inside the limits of the input table.
- **Example:** the first line is f64 and the second line is f32.

```js
console.log(f64.garsideAlDibouniExponent(10)); // 4.037547921029502
console.log(f32.garsideAlDibouniExponent(10)); // 4.037548065185547
```

- **Method:** It uses the published Garside and Al-Dibouni fit.

### `roweExponent`

**In plain words:** Gives the exponent for the slowdown of a crowd of particles, with the method of Rowe.

- **Call:** `f64.roweExponent(re)` in double precision (f64). `f32.roweExponent(re)` in single precision (f32): it rounds each input to f32 and gives an f32 value. `f64.call('rowe_exponent', [re])` is the same call by name.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | number | no unit | the particle Reynolds number | It must be finite and 0 or more. |

- **Result:** a JavaScript `number`. The exponent `n` (no unit).
- **Errors:** the call throws `FluidParticlesError`. Its `code` is one of:
  - `invalid_input`: `re` is not finite or is negative. Give finite values that are inside the limits of the input table.
- **Example:** the first line is f64 and the second line is f32.

```js
console.log(f64.roweExponent(10)); // 3.530874905127059
console.log(f32.roweExponent(10)); // 3.530874729156494
```

- **Method:** It uses the published Rowe fit.

### `hinderedSettlingVelocity`

**In plain words:** Tells you how fast a particle settles in a crowd, when you know how fast it settles alone.

- **Call:** `f64.hinderedSettlingVelocity(vTerminal, voidage, n)` in double precision (f64). `f32.hinderedSettlingVelocity(vTerminal, voidage, n)` in single precision (f32): it rounds each input to f32 and gives an f32 value. `f64.call('hindered_settling_velocity', [vTerminal, voidage, n])` is the same call by name.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `vTerminal` | number | m/s | the speed of one particle alone | It must be finite. |
| `voidage` | number | no unit | the part of the volume that is fluid | It must be more than 0 and at most 1. |
| `n` | number | no unit | the exponent from one of the exponent functions | It must be 0 or more. |

- **Result:** a JavaScript `number`. The hindered speed, in m/s.
- **Errors:** the call throws `FluidParticlesError`. Its `code` is one of:
  - `invalid_input`: An input is not finite or is out of its limits. Give finite values that are inside the limits of the input table.
- **Example:** the first line is f64 and the second line is f32.

```js
console.log(f64.hinderedSettlingVelocity(0.009, 0.6, 4)); // 0.0011664
console.log(f32.hinderedSettlingVelocity(0.009, 0.6, 4)); // 0.0011664001503959298
```

- **Method:** It multiplies the single-particle speed by the voidage to the power `n`.

### `expandedBedVoidage`

**In plain words:** Tells you how open a bed of particles becomes when fluid flows up through it at a given speed.

- **Call:** `f64.expandedBedVoidage(velocity, vTerminal, n)` in double precision (f64). `f32.expandedBedVoidage(velocity, vTerminal, n)` in single precision (f32): it rounds each input to f32 and gives an f32 value. `f64.call('expanded_bed_voidage', [velocity, vTerminal, n])` is the same call by name.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `velocity` | number | m/s | the upward fluid speed | It must be finite and 0 or more. |
| `vTerminal` | number | m/s | the speed of one particle alone | It must be more than 0. |
| `n` | number | no unit | the exponent | It must be more than 0. |

- **Result:** a JavaScript `number`. The voidage (no unit).
- **Errors:** the call throws `FluidParticlesError`. Its `code` is one of:
  - `invalid_input`: An input is not finite or is out of its limits. Give finite values that are inside the limits of the input table.
  - `no_value`: `velocity` is above `v_terminal`. Use smaller inputs.
- **Example:** the first line is f64 and the second line is f32.

```js
console.log(f64.expandedBedVoidage(0.003, 0.009, 4)); // 0.7598356856515925
console.log(f32.expandedBedVoidage(0.003, 0.009, 4)); // 0.7598357200622559
```

- **Method:** It reverses the hindered settling formula: the voidage is the speed ratio to the power 1 over `n`.

### `ergunPressureGradient`

**In plain words:** Tells you how much pressure you lose for each metre of a packed bed. Use it to size a pump or a column.

- **Call:** `f64.ergunPressureGradient(diameter, voidage, velocity, rhoFluid, mu)` in double precision (f64). `f32.ergunPressureGradient(diameter, voidage, velocity, rhoFluid, mu)` in single precision (f32): it rounds each input to f32 and gives an f32 value. `f64.call('ergun_pressure_gradient', [diameter, voidage, velocity, rhoFluid, mu])` is the same call by name.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `diameter` | number | m | grain diameter | It must be more than 0. |
| `voidage` | number | no unit | the part of the bed volume that is empty | It must be more than 0 and less than 1. |
| `velocity` | number | m/s | speed of the fluid if the bed were empty | It must be 0 or more. |
| `rhoFluid` | number | kg/m^3 | fluid density | It must be more than 0. |
| `mu` | number | Pa s | fluid viscosity | It must be more than 0. |

- **Result:** a JavaScript `number`. The pressure drop for each metre of bed, in Pa/m.
- **Errors:** the call throws `FluidParticlesError`. Its `code` is one of:
  - `invalid_input`: An input is not finite or is out of its limits. Give finite values that are inside the limits of the input table.
- **Example:** the first line is f64 and the second line is f32.

```js
console.log(f64.ergunPressureGradient(1e-3, 0.4, 0.01, 1000, 1e-3)); // 10078.124999999998
console.log(f32.ergunPressureGradient(1e-3, 0.4, 0.01, 1000, 1e-3)); // 10078.1240234375
```

- **Method:** It adds a viscous term and an inertial term (the Ergun equation).

### `ktaPressureGradient`

**In plain words:** Tells you the pressure loss for each metre of a packed bed, with the KTA rule. Use it for beds with a voidage in a narrow band.

- **Call:** `f64.ktaPressureGradient(diameter, voidage, velocity, rhoFluid, mu)` in double precision (f64). `f32.ktaPressureGradient(diameter, voidage, velocity, rhoFluid, mu)` in single precision (f32): it rounds each input to f32 and gives an f32 value. `f64.call('kta_pressure_gradient', [diameter, voidage, velocity, rhoFluid, mu])` is the same call by name.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `diameter` | number | m | grain diameter | It must be more than 0. |
| `voidage` | number | no unit | the part of the bed volume that is empty | It must be more than 0 and less than 1. |
| `velocity` | number | m/s | speed of the fluid if the bed were empty | It must be 0 or more. |
| `rhoFluid` | number | kg/m^3 | fluid density | It must be more than 0. |
| `mu` | number | Pa s | fluid viscosity | It must be more than 0. |

- **Result:** a JavaScript `number`. The pressure drop for each metre of bed, in Pa/m.
- **Errors:** the call throws `FluidParticlesError`. Its `code` is one of:
  - `invalid_input`: An input is not finite or is out of its limits. Give finite values that are inside the limits of the input table.
  - `out_of_range`: `voidage` is below 0.36 or above 0.42. Give a value inside the range of this method, or use another function for this range.
  - The bed Reynolds number is outside 1 to 1e5 (`OutOfRange`, named `velocity`).
- **Example:** the first line is f64 and the second line is f32.

```js
console.log(f64.ktaPressureGradient(1e-3, 0.4, 0.01, 1000, 1e-3)); // 11122.793045470078
console.log(f32.ktaPressureGradient(1e-3, 0.4, 0.01, 1000, 1e-3)); // 11122.7919921875
```

- **Method:** It uses the KTA correlation.

### `kozenyCarmanPressureGradient`

**In plain words:** Tells you the pressure loss for each metre of a packed bed when the flow is slow.

- **Call:** `f64.kozenyCarmanPressureGradient(diameter, voidage, velocity, rhoFluid, mu)` in double precision (f64). `f32.kozenyCarmanPressureGradient(diameter, voidage, velocity, rhoFluid, mu)` in single precision (f32): it rounds each input to f32 and gives an f32 value. `f64.call('kozeny_carman_pressure_gradient', [diameter, voidage, velocity, rhoFluid, mu])` is the same call by name.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `diameter` | number | m | grain diameter | It must be more than 0. |
| `voidage` | number | no unit | the part of the bed volume that is empty | It must be more than 0 and less than 1. |
| `velocity` | number | m/s | speed of the fluid if the bed were empty | It must be 0 or more. |
| `rhoFluid` | number | kg/m^3 | fluid density | It must be more than 0. |
| `mu` | number | Pa s | fluid viscosity | It must be more than 0. |

- **Result:** a JavaScript `number`. The pressure drop for each metre of bed, in Pa/m.
- **Errors:** the call throws `FluidParticlesError`. Its `code` is one of:
  - `invalid_input`: An input is not finite or is out of its limits. Give finite values that are inside the limits of the input table.
  - The bed Reynolds number is above 10 (`OutOfRange`, named `velocity`).
- **Example:** the first line is f64 and the second line is f32.

```js
console.log(f64.kozenyCarmanPressureGradient(1e-3, 0.4, 0.001, 1000, 1e-3)); // 1012.4999999999998
console.log(f32.kozenyCarmanPressureGradient(1e-3, 0.4, 0.001, 1000, 1e-3)); // 1012.5000610351562
```

- **Method:** It uses the Kozeny-Carman equation, which holds for slow flow.

### `ergunSuperficialVelocity`

**In plain words:** Tells you how fast the fluid can flow through a packed bed for a pressure loss that you allow.

- **Call:** `f64.ergunSuperficialVelocity(diameter, voidage, gradient, rhoFluid, mu)` in double precision (f64). `f32.ergunSuperficialVelocity(diameter, voidage, gradient, rhoFluid, mu)` in single precision (f32): it rounds each input to f32 and gives an f32 value. `f64.call('ergun_superficial_velocity', [diameter, voidage, gradient, rhoFluid, mu])` is the same call by name.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `diameter` | number | m | grain diameter | It must be more than 0. |
| `voidage` | number | no unit | the part of the bed volume that is empty | It must be more than 0 and less than 1. |
| `gradient` | number | Pa/m | the allowed pressure drop for each metre | It must be 0 or more. |
| `rhoFluid` | number | kg/m^3 | fluid density | It must be more than 0. |
| `mu` | number | Pa s | fluid viscosity | It must be more than 0. |

- **Result:** a JavaScript `number`. The speed of the fluid if the bed were empty, in m/s.
- **Errors:** the call throws `FluidParticlesError`. Its `code` is one of:
  - `invalid_input`: An input is not finite or is out of its limits. Give finite values that are inside the limits of the input table.
- **Example:** the first line is f64 and the second line is f32.

```js
console.log(f64.ergunSuperficialVelocity(1e-3, 0.4, 5000, 1000, 1e-3)); // 0.00536603594682042
console.log(f32.ergunSuperficialVelocity(1e-3, 0.4, 5000, 1000, 1e-3)); // 0.005366036202758551
```

- **Method:** It solves the Ergun equation for the speed.

### `ergunMinimumFluidizationReynolds`

**In plain words:** Tells you at which flow the bed starts to float, when you know the grain shape and the bed voidage.

- **Call:** `f64.ergunMinimumFluidizationReynolds(ar, voidage, sphericity)` in double precision (f64). `f32.ergunMinimumFluidizationReynolds(ar, voidage, sphericity)` in single precision (f32): it rounds each input to f32 and gives an f32 value. `f64.call('ergun_minimum_fluidization_reynolds', [ar, voidage, sphericity])` is the same call by name.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ar` | number | no unit | the Archimedes number | It must be finite and 0 or more. |
| `voidage` | number | no unit | the empty part of the bed at that point | It must be more than 0 and less than 1. |
| `sphericity` | number | no unit | how close the particle is to a sphere | It must be more than 0 and at most 1. Use 1 for a sphere. |

- **Result:** a JavaScript `number`. The Reynolds number at minimum fluidization (no unit).
- **Errors:** the call throws `FluidParticlesError`. Its `code` is one of:
  - `invalid_input`: An input is not finite or is out of its limits. Give finite values that are inside the limits of the input table.
- **Example:** the first line is f64 and the second line is f32.

```js
console.log(f64.ergunMinimumFluidizationReynolds(10000, 0.4, 0.8)); // 4.267782701528332
console.log(f32.ergunMinimumFluidizationReynolds(10000, 0.4, 0.8)); // 4.2677836418151855
```

- **Method:** It solves the Ergun balance between the weight of the bed and the pressure drop.

### `wenYuMinimumFluidizationReynolds`

**In plain words:** Tells you at which flow the bed starts to float, with the fit of Wen and Yu. You only need the Archimedes number.

- **Call:** `f64.wenYuMinimumFluidizationReynolds(ar)` in double precision (f64). `f32.wenYuMinimumFluidizationReynolds(ar)` in single precision (f32): it rounds each input to f32 and gives an f32 value. `f64.call('wen_yu_minimum_fluidization_reynolds', [ar])` is the same call by name.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ar` | number | no unit | the Archimedes number | It must be finite and 0 or more. |

- **Result:** a JavaScript `number`. The Reynolds number at minimum fluidization (no unit).
- **Errors:** the call throws `FluidParticlesError`. Its `code` is one of:
  - `invalid_input`: `ar` is not finite or is negative. Give finite values that are inside the limits of the input table.
- **Example:** the first line is f64 and the second line is f32.

```js
console.log(f64.wenYuMinimumFluidizationReynolds(10000)); // 5.589820564619533
console.log(f32.wenYuMinimumFluidizationReynolds(10000)); // 5.589820384979248
```

- **Method:** It uses a published curve fit.

### `chitesterMinimumFluidizationReynolds`

**In plain words:** Tells you at which flow the bed starts to float, with the fit of Chitester and others. You only need the Archimedes number.

- **Call:** `f64.chitesterMinimumFluidizationReynolds(ar)` in double precision (f64). `f32.chitesterMinimumFluidizationReynolds(ar)` in single precision (f32): it rounds each input to f32 and gives an f32 value. `f64.call('chitester_minimum_fluidization_reynolds', [ar])` is the same call by name.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ar` | number | no unit | the Archimedes number | It must be finite and 0 or more. |

- **Result:** a JavaScript `number`. The Reynolds number at minimum fluidization (no unit).
- **Errors:** the call throws `FluidParticlesError`. Its `code` is one of:
  - `invalid_input`: `ar` is not finite or is negative. Give finite values that are inside the limits of the input table.
- **Example:** the first line is f64 and the second line is f32.

```js
console.log(f64.chitesterMinimumFluidizationReynolds(10000)); // 7.6
console.log(f32.chitesterMinimumFluidizationReynolds(10000)); // 7.599999904632568
```

- **Method:** It uses a published curve fit.

### `graceMinimumFluidizationReynolds`

**In plain words:** Tells you at which flow the bed starts to float, with the fit of Grace. You only need the Archimedes number.

- **Call:** `f64.graceMinimumFluidizationReynolds(ar)` in double precision (f64). `f32.graceMinimumFluidizationReynolds(ar)` in single precision (f32): it rounds each input to f32 and gives an f32 value. `f64.call('grace_minimum_fluidization_reynolds', [ar])` is the same call by name.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ar` | number | no unit | the Archimedes number | It must be finite and 0 or more. |

- **Result:** a JavaScript `number`. The Reynolds number at minimum fluidization (no unit).
- **Errors:** the call throws `FluidParticlesError`. Its `code` is one of:
  - `invalid_input`: `ar` is not finite or is negative. Give finite values that are inside the limits of the input table.
- **Example:** the first line is f64 and the second line is f32.

```js
console.log(f64.graceMinimumFluidizationReynolds(10000)); // 6.67978748457552
console.log(f32.graceMinimumFluidizationReynolds(10000)); // 6.679787635803223
```

- **Method:** It uses a published curve fit.

### `dragCoefficient`

**In plain words:** Gives the drag coefficient with the law that you choose. Use it when the law is a setting of your program.

- **Call:** `f64.dragCoefficient(law, sphericity, re)` in double precision (f64). `f32.dragCoefficient(law, sphericity, re)` in single precision (f32): it rounds each input to f32 and gives an f32 value. `f64.call('drag_coefficient', [law, sphericity, re])` is the same call by name.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `law` | number | LAW code (integer) | the drag law, a code from `LAW` | It must be a code that the package knows. |
| `sphericity` | number | no unit | how close the particle is to a sphere | It must be more than 0 and at most 1. Use 1 for a sphere. |
| `re` | number | no unit | the particle Reynolds number | It must be more than 0 and in the range of the law. |

- **Result:** a JavaScript `number`. The drag coefficient `Cd` (no unit).
- **Errors:** the call throws `FluidParticlesError`. Its `code` is one of:
  - `invalid_input`: An input is not valid for the law. Give finite values that are inside the limits of the input table.
  - `out_of_range`: An input is outside the range of the law. Give a value inside the range of this method, or use another function for this range.
- **Example:** the first line is f64 and the second line is f32.

```js
console.log(f64.dragCoefficient(LAW.GANSER, 0.7, 10)); // 5.982893585336514
console.log(f32.dragCoefficient(LAW.GANSER, 0.7, 10)); // 5.982892990112305
```

- **Method:** It calls the function of the law that you choose.

### `settlingVelocity`

**In plain words:** Tells you how fast a particle falls at a steady speed, with the drag law that you choose.

- **Call:** `f64.settlingVelocity(law, sphericity, diameter, rhoParticle, rhoFluid, mu, g)` in double precision (f64). `f32.settlingVelocity(law, sphericity, diameter, rhoParticle, rhoFluid, mu, g)` in single precision (f32): it rounds each input to f32 and gives an f32 value. `f64.call('settling_velocity', [law, sphericity, diameter, rhoParticle, rhoFluid, mu, g])` is the same call by name.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `law` | number | LAW code (integer) | the drag law, a code from `LAW` | It must be a code that the package knows. |
| `sphericity` | number | no unit | how close the particle is to a sphere | It must be more than 0 and at most 1. Use 1 for a sphere. |
| `diameter` | number | m | particle diameter | It must be more than 0. |
| `rhoParticle` | number | kg/m^3 | particle density | It must be more than 0. |
| `rhoFluid` | number | kg/m^3 | fluid density | It must be more than 0. |
| `mu` | number | Pa s | fluid viscosity | It must be more than 0. |
| `g` | number | m/s^2 | gravity | It must be more than 0. |

- **Result:** a JavaScript `number`. The steady speed, in m/s.
- **Errors:** the call throws `FluidParticlesError`. Its `code` is one of:
  - `invalid_input`: An input is not valid. Give finite values that are inside the limits of the input table.
  - `out_of_range`: The answer is outside the range of the law. Give a value inside the range of this method, or use another function for this range.
- **Example:** the first line is f64 and the second line is f32.

```js
console.log(f64.settlingVelocity(LAW.SCHILLER_NAUMANN, 1, 1e-4, 2650, 1000, 1e-3, 9.81)); // 0.007969635822931833
console.log(f32.settlingVelocity(LAW.SCHILLER_NAUMANN, 1, 1e-4, 2650, 1000, 1e-3, 9.81)); // 0.007969635538756847
```

- **Method:** It runs the terminal velocity solver with the drag function of the law.

**More functions.** These 13 functions come from the C library and have the same forms as the sections above: `f64.<name>(...)`, `f32.<name>(...)`, `f64.call('<c_name>', [...])` and the measured form with `{ value, stdDev }` inputs. A bad input throws `FluidParticlesError` with the code `invalid_input` (an input is not finite or is outside its limit) or `out_of_range` (a value is outside the range of the method). Each result is a `number` in the unit that the table gives.

| Function | Inputs (unit) | Result (unit) |
|---|---|---|
| `diFeliceWallFactor` | `re` (1), `wallRatio` (1) | wall factor (1) |
| `francisWallFactor`, `habermanSayreWallFactor`, `munroeWallFactor` | `wallRatio` (1) | wall factor (1) |
| `dimensionlessDiameter` | `diameter` (m), `rhoParticle` (kg/m³), `rhoFluid` (kg/m³), `mu` (Pa·s), `g` (m/s²) | dimensionless diameter (1) |
| `dimensionlessVelocity` | `velocity` (m/s), `rhoParticle`, `rhoFluid`, `mu`, `g` | dimensionless velocity (1) |
| `fergusonChurchDimensionlessVelocity` | `dStar` (1), `c1` (1), `c2` (1) | dimensionless velocity (1) |
| `stokesNumber` | `velocity` (m/s), `diameter` (m), `rhoParticle` (kg/m³), `mu` (Pa·s), `length` (m) | Stokes number (1) |
| `holzerSommerfeldDragCoefficient` | `re` (1), `sphericity` (1), `crosswiseSphericity` (1) | drag coefficient (1) |
| `tranCongDragCoefficient` | `re` (1), `diameterRatio` (1), `circularity` (1) | drag coefficient (1) |
| `hadamardRybczynskiDragCoefficient` | `re` (1), `viscosityRatio` (1) | drag coefficient (1) |
| `hadamardRybczynskiFactor` | `viscosityRatio` (1) | factor (1) |
| `hadamardRybczynskiTerminalVelocity` | `diameter` (m), `rhoParticle`, `rhoFluid` (kg/m³), `mu` (Pa·s), `muParticle` (Pa·s), `g` (m/s²) | terminal velocity (m/s) |

```js
console.log(f64.stokesNumber(1, 1e-5, 1000, 1.8e-5, 0.01)); // 0.030864197530864196
console.log(f64.diFeliceWallFactor(10, 0.1)); // 0.8615753663227014
console.log(f64.hadamardRybczynskiTerminalVelocity(5e-5, 1000, 1.2, 1.8e-5, 0.001, 9.81)); // 0.0760518538647343
```

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-fluid-particles/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-fluid-particles/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

## Errors

A function that fails throws `FluidParticlesError`. It extends `Error`. Its members are:

- `status`: the number of the error.
- `kind`: `status & 255`.
- `code`: the name of the status, for example `out_of_range`.
- `position`: the zero-based position of the input that caused the error, or -1.
- `field`: the name of that input.
- `reason`: a short text.

The `STATUS` object has these kinds: OK 0, INVALID_INPUT 1, OUT_OF_RANGE 2, NO_VALUE 3, NO_CONVERGENCE 4, NULL_POINTER 5, PANIC 6, UNKNOWN_ERROR 7 and BAD_CALL 100.

- `invalid_input`: an input is not finite, or is outside its limit (for example 0 or less when it must be more than 0).
- `out_of_range`: the input is outside the range of the method. The library does not extrapolate.
- `no_value`: the result is too large for the number type.
- `bad_call`: `call` got an unknown function name, a wrong number of arguments or a wrong law code. This is a mistake in the program, not in the data.

A WebAssembly trap is not converted: it stays a trap.

## Uncertainty

See also the guide [Numbers with an uncertainty](https://github.com/ricemath/ricemath-fluid-particles/blob/main/docs/guide/numbers-with-an-uncertainty.md).

Plain calls do not change: a call with only numbers runs the same code path, returns a number, and gives the same bits and the same errors as before. This section is for a measured input, a number with a standard deviation (the usual size of its error).

Pass `{ value, stdDev }` instead of a number, for any input of the functions that take plain real numbers. You can mix numbers and records in one call. A plain number is exact: its standard deviation is zero. The result is an object with `value` (the same bits as the plain call), `stdDev`, `gradient` (the derivative with respect to each input, in the order of the plain arguments), `warnings` and `unavailable`.

```js
const r = f64.stokesDragCoefficient({ value: 0.25, stdDev: 0.00025 });
console.log(r.value, r.stdDev, r.gradient[0]); // 96 0.096 -384
```

Mixed numbers and records work the same way. Here `wallRatio` is a plain number, so it is exact:

```js
const m = f64.richardsonZakiExponent({ value: 0.5, stdDev: 0.0005 }, 0.1);
console.log(m.value.toFixed(4), m.stdDev.toExponential(2)); // 6.2282 1.87e-4
```

**The inputs of a record call are independent.** The module treats the errors of different inputs as not related, so their variances add. If two inputs share an error (for example two values read from one instrument), use `f64.propagate(name, values, stdDevs, correlation)` with a correlation matrix, or use the gradient yourself. The variance of the result is the sum over all pairs of `gradient[i] * gradient[j] * stdDev[i] * stdDev[j] * correlation[i][j]`:

```js
const g = f64.richardsonZakiExponent({ value: 0.5, stdDev: 0.0005 }, { value: 0.1, stdDev: 0.0001 }).gradient;
const u = [0.0005, 0.0001];
const r = 0.5;
const variance = (g[0] * u[0]) ** 2 + (g[1] * u[1]) ** 2 + 2 * r * g[0] * g[1] * u[0] * u[1];
console.log(Math.sqrt(variance).toExponential(3)); // 1.701e-3
```

Near a limit: when the value plus or minus two standard deviations leaves the range of a method, the result has a `near_limit` entry in `warnings` that names the input, and the module also calls `console.warn`. Where a formula changes (a seam), a corner gets the larger standard deviation `u + s`. A jump has no single standard deviation: the call throws an error with code `unavailable`.

```js
const w = f64.stokesDragCoefficient({ value: 0.99, stdDev: 0.01 });
console.log(w.warnings[0].input, w.warnings[0].kind); // re near_limit
```

A standard deviation that is negative, infinite or not a number throws an error with code `bad_std_dev` and field `std_dev`. An object from another RiceMath package (an Uncertain object) is not accepted: pass a number or `{ value, stdDev }`.

## Number types

Plain functions take JavaScript `number` values and return a `number`. The `f64`
object computes with 64-bit floats. The `f32` object rounds inputs and computes
with 32-bit floats. A name ending in `F32` does the same single precision call
on either object: each input and the result pass through `Math.fround`.
A value above the range of single precision throws `FluidParticlesError`.

A name ending in `Ratio` takes a `bigint` or `{ num, den }` for each real input;
you can mix them. Both parts must be bigints in the signed 64-bit range, and
`den` must not be zero. A name ending in `I64` takes only signed 64-bit bigints.
For an exact formula these calls return `{ num, den }` with bigint parts.
Other formulas round each ratio once to double precision and return a `number`,
on either precision object. A bigint that double precision cannot hold exactly,
such as `2n ** 53n + 1n`, is an error in those rounded calls. Inputs and exact
results outside the signed 64-bit range are errors; no integer is silently wrapped.

```js
console.log(f64.stokesDragCoefficient(0.5)); // 48
console.log(f64.stokesDragCoefficientF32(0.5)); // 48
console.log(f64.stokesDragCoefficientI64(1n)); // { num: 24n, den: 1n }
console.log(f64.stokesDragCoefficientRatio({ num: 1n, den: 2n })); // { num: 48n, den: 1n }
console.log(f64.schillerNaumannDragCoefficientRatio(100n)); // 1.0917310910948732
```

The number-form table decides which endings exist. These are the exceptions:

- `drag_coefficient` and `settling_velocity` have `F32`, but no `Ratio` or `I64`:
  their C bindings take a law code and leave out these forms.
- `basset_history_force` has no forms in this wrapper. The C function needs a
  velocity history list, which the fixed scalar call interface cannot pass;
  its ratio and integer forms are not in the C library.
- `particle_trajectory_step` has no forms in this wrapper. The C function needs
  state and fluid structures and a callback; the scalar interface cannot carry them.
- `stokes_drag_coefficient_batch`, `oseen_drag_coefficient_batch` and
  `rouse_drag_coefficient_batch` have no forms here. Their C calls need input and
  output slices; the scalar interface cannot carry them without another buffer API.
- `terminal_reynolds_number` and `terminal_velocity` have `F32`, but the table
  has no ratio or integer form because those functions take a callback.

Law codes are integers from `LAW`. Use one consistent set of units for a call,
for example SI. Use one `load()` result in one thread.

## Accuracy

The results of the module were compared with two outside references: the Python package `fluids` with numpy and scipy in double precision, and mpmath at 70 digits. The comparison has 4684 test rows for the 43 functions, in f64 and in f32. Of these rows, 1351 are error cases.

The report gives the largest error of each function in units of `eps * scale` (the rounding step of the number type, times the size of the result). The largest value over all rows is 39.34 (`khan_richardson_drag_coefficient`, f64). The coefficients of some correlations come from the commonly quoted forms. They are not yet checked against their papers.

The module gives the same bits as the native Rust build on all test rows of the report. A correlation outside its stated range returns an error. It does not extrapolate. The [validation report](https://github.com/ricemath/ricemath-fluid-particles/blob/main/docs/validation-report.json) lists each function.

## Release notes

### 0.1.1 (2026-12-12)

- First release of `@ricemath/fluid-particles` on npm.
- It runs the WebAssembly module and gives the same bits as the native build.
- It has the 36 functions of the library, in f64 and in f32, and the types in `fluid-particles.d.ts`.

The full list of releases is in [CHANGELOG.md](https://github.com/ricemath/ricemath-fluid-particles/blob/main/CHANGELOG.md).

## Help

Report a fault or ask a question on the [issues page](https://github.com/ricemath/ricemath-fluid-particles/issues).

The batch functions and `batch_kernel` are in the Rust library only.
Not in this language: stokes_drag_coefficient_batch, oseen_drag_coefficient_batch, rouse_drag_coefficient_batch, batch_kernel

## Technical notes

This section is for maintainers. The module interface, the build steps and the proof of equal bits are in [docs/wasm.md](https://github.com/ricemath/ricemath-fluid-particles/blob/main/docs/wasm.md).

- The JavaScript wrapper (`fluid-particles.js`) computes nothing. Every number comes from the packaged `fluid-particles.wasm` file.
- The module is built for `wasm32-unknown-unknown` and has no imports.
- `tools/gate.sh` builds the module and runs `wasm/tests/check-types.mjs` (the types match the exports), `wasm/tests/replay.mjs` (replays the native results through the raw exports and compares bits) and `wasm/tests/readme.mjs` (runs each example of this page and compares its output with the comments).
- The example with a `fetch` call is not run, because it needs a web server.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-fluid-particles/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-fluid-particles/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
