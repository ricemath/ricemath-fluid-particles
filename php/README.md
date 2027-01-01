# PHP: ricemath-fluid-particles

**Languages:** [Rust](https://github.com/ricemath/ricemath-fluid-particles/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fluid-particles/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fluid-particles/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-fluid-particles/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-fluid-particles/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-fluid-particles/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-fluid-particles/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-fluid-particles/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-fluid-particles/blob/main/docs/ada.md) | [COBOL](https://github.com/ricemath/ricemath-fluid-particles/blob/main/cobol/README.md) | [Kotlin](https://github.com/ricemath/ricemath-fluid-particles/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-fluid-particles/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-fluid-particles/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-fluid-particles/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-fluid-particles/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-fluid-particles/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-fluid-particles/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-fluid-particles/blob/main/vb/README.md)

## What it does

This package lets a PHP program call the fluid particle functions of the ricemath-fluid-particles
C library. It gives you drag coefficients, Reynolds numbers, settling and terminal velocities,
bed fluidization and pressure drop, bubble and power-law fluid functions. Each function works in
`double` form and in `float` form (`F32` in the method name). Most functions also work with
inputs that have a standard deviation, and then they give a result with a standard deviation.

The package has PHP 8.2 or later, the `ffi` extension and no other package.

## Install

This package is not in a package index. Copy the `php/` folder of this repository into your project.
Then do these steps:

1. Build the C library: `cargo build --release -p ricemath-fluid-particles-capi`. The file is
   `target/release/libricemath_fluid_particles_capi.so` (`.dylib` on macOS, `.dll` on Windows).
2. Put the file in `php/lib/`, or set the variable `RICEMATH_FLUID_PARTICLES_LIB` to its full path.
   The package looks in this order: the variable, then `php/lib/`, then the search of the system.
   When none works, the exception names each place that it tried.
3. Use a Composer path repository in the `composer.json` of your project:

```json
{
    "repositories": [{"type": "path", "url": "../fluidparticles/php"}],
    "require": {"ricemath/fluid-particles": "*"}
}
```

   Then run `composer update` and load `vendor/autoload.php`. Without Composer, load
   `src/autoload.php` of the package.

### Enable FFI

PHP gives the `ffi` extension only a limited use by default. The command line needs the setting
`ffi.enable=1`: run `php -d ffi.enable=1 example.php`.

A web server does not accept `ffi.enable=1` for your own scripts, for safety. Use preloading.
Set `ffi.enable=preload` and `opcache.preload` in `php.ini`. Write a preload file that does
`require '/path/to/php/src/autoload.php';` and calls `RiceMath\FluidParticles\FluidParticles::version();`
one time. The extension then works in all scripts of the server, and a script cannot start
the FFI by itself.

## Complete example

Save this program as `php/example.php` and run it with
`RICEMATH_FLUID_PARTICLES_LIB=/path/to/libricemath_fluid_particles_capi.so php -d ffi.enable=1 php/example.php`.

```php
<?php

declare(strict_types=1);

require __DIR__ . '/src/autoload.php';

use RiceMath\FluidParticles\FluidParticles;
use RiceMath\FluidParticles\FluidParticlesException;
use RiceMath\FluidParticles\Measured;

// A plain call: the drag coefficient of a sphere at Reynolds number 0.5.
$cd = FluidParticles::stokesDragCoefficient(0.5);
echo "Drag coefficient at Re 0.5: {$cd}\n";

// A call with a standard deviation on the input.
$m = FluidParticles::stokesDragCoefficientMeasured(new Measured(0.5, 0.01));
printf("With a standard deviation: %.2f +/- %.2f (note %d)\n", $m->value, $m->stdDev, $m->note);

// A bad input gives one exception with the C error detail.
try {
    FluidParticles::stokesDragCoefficient(-1.0);
} catch (FluidParticlesException $error) {
    echo "Error kind: {$error->kind->name}, input: {$error->field}\n";
    echo "Reason: {$error->reason}\n";
}
```

The program prints this:

```text
Drag coefficient at Re 0.5: 48
With a standard deviation: 48.00 +/- 0.96 (note 0)
Error kind: InvalidInput, input: re
Reason: must be at least 0
```

## How to read an error

A call that cannot give a result throws `FluidParticlesException`. It is the only exception
class of the package. These fields come from the C error detail:

- `kind`: an `ErrorKind` value, for example `InvalidInput`, `OutOfRange`, `NoValue`,
  `NoConvergence`, `BadStdDev`, `BadCorrelation` or `Unavailable`. The value `Load` means
  that the C library did not load.
- `status`: the status number of the C library.
- `position`: the zero-based position of the input that is wrong, or -1 when no input is meant.
- `field`: the name of that input. `reason`: a short text that tells what is wrong.
- `set`, `expected`, `found`, `index`, `expectedValue`, `foundValue`: more numbers of the
  C error detail. They are 0 when the library does not set them.

A function that gets a callback (`Closure`) runs it on the same thread. When your callback
throws an exception, the call stops and the same exception object comes out of the call.

## How to read a result with a standard deviation

A method with the name end `Measured` takes one `Measured` object for each input
(`new Measured($value, $stdDev)`) and returns a `MeasuredResult` with `value`, `stdDev`,
`note` and `noteText`. A method with the name end `Propagate` takes the array of values,
the array of standard deviations, an optional correlation matrix (`null` means that the inputs are
independent) and `true` when you want the gradient. It returns a `Propagation` with the same
fields and `gradient`.

The `note` is 0 when all is normal. A note 1 (`near_limit`) tells you that the interval of the
input reaches a limit of the function, so the standard deviation is less certain. A note 2
(`unavailable`) tells you that value and standard deviation are NaN. `noteText` has the words
of the note. Always read `note` before you use `stdDev`. Error kinds `BadStdDev` and
`BadCorrelation` mean that a standard deviation or the correlation matrix is not valid.

## Functions

All methods are static members of `RiceMath\FluidParticles\FluidParticles`. Use SI units: m, kg/m^3,
Pa s, m/s^2, m/s, s and Pa/m. A unit `1` means a number with no unit. The `law` input of
`dragCoefficient` and `settlingVelocity` is an `int`: 0 Stokes, 1 Oseen, 2 Schiller-Naumann,
3 Clift-Gauvin, 4 Haider-Levenspiel, 5 Morrison, 6 Cheng, 7 Khan-Richardson, 8 Swamee-Ojha,
9 Rouse, 10 Haider-Levenspiel shape and 11 Ganser. Only codes 10 and 11 use `sphericity`.
Every input must be finite and inside the limits of the function. The `F32` forms take and
return `float` values; the table gives one line for each function, and each line covers the
`double`, `F32`, `Measured` and `Propagate` forms.

<!-- functions:begin -->
| Function | Inputs (unit) | Result (unit) | Forms |
|---|---|---|---|
| `errorKind` | `code` | text | one form |
| `errorKindName` | `code` | text | one form |
| `version` | none | text | one form |
| `particleReynoldsNumber` | `velocity` (m/s), `diameter` (m), `rhoFluid` (kg/m^3), `mu` (Pa s) | 1 | `particleReynoldsNumber`, `particleReynoldsNumberF32`, `particleReynoldsNumberPropagate`, `particleReynoldsNumberF32Propagate`, `particleReynoldsNumberMeasured`, `particleReynoldsNumberF32Measured` |
| `packedBedReynoldsNumber` | `velocity` (m/s), `diameter` (m), `rhoFluid` (kg/m^3), `mu` (Pa s), `voidage` (1) | 1 | `packedBedReynoldsNumber`, `packedBedReynoldsNumberF32`, `packedBedReynoldsNumberPropagate`, `packedBedReynoldsNumberF32Propagate`, `packedBedReynoldsNumberMeasured`, `packedBedReynoldsNumberF32Measured` |
| `archimedesNumber` | `diameter` (m), `rhoParticle` (kg/m^3), `rhoFluid` (kg/m^3), `mu` (Pa s), `g` (m/s^2) | 1 | `archimedesNumber`, `archimedesNumberF32`, `archimedesNumberPropagate`, `archimedesNumberF32Propagate`, `archimedesNumberMeasured`, `archimedesNumberF32Measured` |
| `stokesDragCoefficient` | `re` (1) | 1 | `stokesDragCoefficient`, `stokesDragCoefficientF32`, `stokesDragCoefficientPropagate`, `stokesDragCoefficientF32Propagate`, `stokesDragCoefficientMeasured`, `stokesDragCoefficientF32Measured` |
| `oseenDragCoefficient` | `re` (1) | 1 | `oseenDragCoefficient`, `oseenDragCoefficientF32`, `oseenDragCoefficientPropagate`, `oseenDragCoefficientF32Propagate`, `oseenDragCoefficientMeasured`, `oseenDragCoefficientF32Measured` |
| `schillerNaumannDragCoefficient` | `re` (1) | 1 | `schillerNaumannDragCoefficient`, `schillerNaumannDragCoefficientF32`, `schillerNaumannDragCoefficientPropagate`, `schillerNaumannDragCoefficientF32Propagate`, `schillerNaumannDragCoefficientMeasured`, `schillerNaumannDragCoefficientF32Measured` |
| `cliftGauvinDragCoefficient` | `re` (1) | 1 | `cliftGauvinDragCoefficient`, `cliftGauvinDragCoefficientF32`, `cliftGauvinDragCoefficientPropagate`, `cliftGauvinDragCoefficientF32Propagate`, `cliftGauvinDragCoefficientMeasured`, `cliftGauvinDragCoefficientF32Measured` |
| `haiderLevenspielDragCoefficient` | `re` (1) | 1 | `haiderLevenspielDragCoefficient`, `haiderLevenspielDragCoefficientF32`, `haiderLevenspielDragCoefficientPropagate`, `haiderLevenspielDragCoefficientF32Propagate`, `haiderLevenspielDragCoefficientMeasured`, `haiderLevenspielDragCoefficientF32Measured` |
| `morrisonDragCoefficient` | `re` (1) | 1 | `morrisonDragCoefficient`, `morrisonDragCoefficientF32`, `morrisonDragCoefficientPropagate`, `morrisonDragCoefficientF32Propagate`, `morrisonDragCoefficientMeasured`, `morrisonDragCoefficientF32Measured` |
| `almedeijDragCoefficient` | `re` (1) | 1 | `almedeijDragCoefficient`, `almedeijDragCoefficientF32`, `almedeijDragCoefficientPropagate`, `almedeijDragCoefficientF32Propagate`, `almedeijDragCoefficientMeasured`, `almedeijDragCoefficientF32Measured` |
| `ceylanDragCoefficient` | `re` (1) | 1 | `ceylanDragCoefficient`, `ceylanDragCoefficientF32`, `ceylanDragCoefficientPropagate`, `ceylanDragCoefficientF32Propagate`, `ceylanDragCoefficientMeasured`, `ceylanDragCoefficientF32Measured` |
| `chengDragCoefficient` | `re` (1) | 1 | `chengDragCoefficient`, `chengDragCoefficientF32`, `chengDragCoefficientPropagate`, `chengDragCoefficientF32Propagate`, `chengDragCoefficientMeasured`, `chengDragCoefficientF32Measured` |
| `khanRichardsonDragCoefficient` | `re` (1) | 1 | `khanRichardsonDragCoefficient`, `khanRichardsonDragCoefficientF32`, `khanRichardsonDragCoefficientPropagate`, `khanRichardsonDragCoefficientF32Propagate`, `khanRichardsonDragCoefficientMeasured`, `khanRichardsonDragCoefficientF32Measured` |
| `swameeOjhaDragCoefficient` | `re` (1) | 1 | `swameeOjhaDragCoefficient`, `swameeOjhaDragCoefficientF32`, `swameeOjhaDragCoefficientPropagate`, `swameeOjhaDragCoefficientF32Propagate`, `swameeOjhaDragCoefficientMeasured`, `swameeOjhaDragCoefficientF32Measured` |
| `rouseDragCoefficient` | `re` (1) | 1 | `rouseDragCoefficient`, `rouseDragCoefficientF32`, `rouseDragCoefficientPropagate`, `rouseDragCoefficientF32Propagate`, `rouseDragCoefficientMeasured`, `rouseDragCoefficientF32Measured` |
| `engelundHansenDragCoefficient` | `re` (1) | 1 | `engelundHansenDragCoefficient`, `engelundHansenDragCoefficientF32`, `engelundHansenDragCoefficientPropagate`, `engelundHansenDragCoefficientF32Propagate`, `engelundHansenDragCoefficientMeasured`, `engelundHansenDragCoefficientF32Measured` |
| `grafDragCoefficient` | `re` (1) | 1 | `grafDragCoefficient`, `grafDragCoefficientF32`, `grafDragCoefficientPropagate`, `grafDragCoefficientF32Propagate`, `grafDragCoefficientMeasured`, `grafDragCoefficientF32Measured` |
| `mikhailovFreireDragCoefficient` | `re` (1) | 1 | `mikhailovFreireDragCoefficient`, `mikhailovFreireDragCoefficientF32`, `mikhailovFreireDragCoefficientPropagate`, `mikhailovFreireDragCoefficientF32Propagate`, `mikhailovFreireDragCoefficientMeasured`, `mikhailovFreireDragCoefficientF32Measured` |
| `haiderLevenspielShapeDragCoefficient` | `re` (1), `sphericity` (1) | 1 | `haiderLevenspielShapeDragCoefficient`, `haiderLevenspielShapeDragCoefficientF32`, `haiderLevenspielShapeDragCoefficientPropagate`, `haiderLevenspielShapeDragCoefficientF32Propagate`, `haiderLevenspielShapeDragCoefficientMeasured`, `haiderLevenspielShapeDragCoefficientF32Measured` |
| `ganserDragCoefficient` | `re` (1), `sphericity` (1) | 1 | `ganserDragCoefficient`, `ganserDragCoefficientF32`, `ganserDragCoefficientPropagate`, `ganserDragCoefficientF32Propagate`, `ganserDragCoefficientMeasured`, `ganserDragCoefficientF32Measured` |
| `ergunMinimumFluidizationReynolds` | `ar` (1), `voidage` (1), `sphericity` (1) | 1 | `ergunMinimumFluidizationReynolds`, `ergunMinimumFluidizationReynoldsF32`, `ergunMinimumFluidizationReynoldsPropagate`, `ergunMinimumFluidizationReynoldsF32Propagate`, `ergunMinimumFluidizationReynoldsMeasured`, `ergunMinimumFluidizationReynoldsF32Measured` |
| `wenYuMinimumFluidizationReynolds` | `ar` (1) | 1 | `wenYuMinimumFluidizationReynolds`, `wenYuMinimumFluidizationReynoldsF32`, `wenYuMinimumFluidizationReynoldsPropagate`, `wenYuMinimumFluidizationReynoldsF32Propagate`, `wenYuMinimumFluidizationReynoldsMeasured`, `wenYuMinimumFluidizationReynoldsF32Measured` |
| `chitesterMinimumFluidizationReynolds` | `ar` (1) | 1 | `chitesterMinimumFluidizationReynolds`, `chitesterMinimumFluidizationReynoldsF32`, `chitesterMinimumFluidizationReynoldsPropagate`, `chitesterMinimumFluidizationReynoldsF32Propagate`, `chitesterMinimumFluidizationReynoldsMeasured`, `chitesterMinimumFluidizationReynoldsF32Measured` |
| `graceMinimumFluidizationReynolds` | `ar` (1) | 1 | `graceMinimumFluidizationReynolds`, `graceMinimumFluidizationReynoldsF32`, `graceMinimumFluidizationReynoldsPropagate`, `graceMinimumFluidizationReynoldsF32Propagate`, `graceMinimumFluidizationReynoldsMeasured`, `graceMinimumFluidizationReynoldsF32Measured` |
| `wenYuVoidageInertial` | `sphericity` (1) | 1 | `wenYuVoidageInertial`, `wenYuVoidageInertialF32`, `wenYuVoidageInertialPropagate`, `wenYuVoidageInertialF32Propagate`, `wenYuVoidageInertialMeasured`, `wenYuVoidageInertialF32Measured` |
| `wenYuVoidageViscous` | `sphericity` (1) | 1 | `wenYuVoidageViscous`, `wenYuVoidageViscousF32`, `wenYuVoidageViscousPropagate`, `wenYuVoidageViscousF32Propagate`, `wenYuVoidageViscousMeasured`, `wenYuVoidageViscousF32Measured` |
| `richardsonZakiExponent` | `re` (1), `wallRatio` (1) | 1 | `richardsonZakiExponent`, `richardsonZakiExponentF32`, `richardsonZakiExponentPropagate`, `richardsonZakiExponentF32Propagate`, `richardsonZakiExponentMeasured`, `richardsonZakiExponentF32Measured` |
| `garsideAlDibouniExponent` | `re` (1) | 1 | `garsideAlDibouniExponent`, `garsideAlDibouniExponentF32`, `garsideAlDibouniExponentPropagate`, `garsideAlDibouniExponentF32Propagate`, `garsideAlDibouniExponentMeasured`, `garsideAlDibouniExponentF32Measured` |
| `roweExponent` | `re` (1) | 1 | `roweExponent`, `roweExponentF32`, `roweExponentPropagate`, `roweExponentF32Propagate`, `roweExponentMeasured`, `roweExponentF32Measured` |
| `hinderedSettlingVelocity` | `vTerminal` (m/s), `voidage` (1), `n` (1) | m/s | `hinderedSettlingVelocity`, `hinderedSettlingVelocityF32`, `hinderedSettlingVelocityPropagate`, `hinderedSettlingVelocityF32Propagate`, `hinderedSettlingVelocityMeasured`, `hinderedSettlingVelocityF32Measured` |
| `expandedBedVoidage` | `velocity` (m/s), `vTerminal` (m/s), `n` (1) | 1 | `expandedBedVoidage`, `expandedBedVoidageF32`, `expandedBedVoidagePropagate`, `expandedBedVoidageF32Propagate`, `expandedBedVoidageMeasured`, `expandedBedVoidageF32Measured` |
| `ergunPressureGradient` | `diameter` (m), `voidage` (1), `velocity` (m/s), `rhoFluid` (kg/m^3), `mu` (Pa s) | Pa/m | `ergunPressureGradient`, `ergunPressureGradientF32`, `ergunPressureGradientPropagate`, `ergunPressureGradientF32Propagate`, `ergunPressureGradientMeasured`, `ergunPressureGradientF32Measured` |
| `ktaPressureGradient` | `diameter` (m), `voidage` (1), `velocity` (m/s), `rhoFluid` (kg/m^3), `mu` (Pa s) | Pa/m | `ktaPressureGradient`, `ktaPressureGradientF32`, `ktaPressureGradientPropagate`, `ktaPressureGradientF32Propagate`, `ktaPressureGradientMeasured`, `ktaPressureGradientF32Measured` |
| `kozenyCarmanPressureGradient` | `diameter` (m), `voidage` (1), `velocity` (m/s), `rhoFluid` (kg/m^3), `mu` (Pa s) | Pa/m | `kozenyCarmanPressureGradient`, `kozenyCarmanPressureGradientF32`, `kozenyCarmanPressureGradientPropagate`, `kozenyCarmanPressureGradientF32Propagate`, `kozenyCarmanPressureGradientMeasured`, `kozenyCarmanPressureGradientF32Measured` |
| `ergunSuperficialVelocity` | `diameter` (m), `voidage` (1), `gradient` (Pa/m), `rhoFluid` (kg/m^3), `mu` (Pa s) | m/s | `ergunSuperficialVelocity`, `ergunSuperficialVelocityF32`, `ergunSuperficialVelocityPropagate`, `ergunSuperficialVelocityF32Propagate`, `ergunSuperficialVelocityMeasured`, `ergunSuperficialVelocityF32Measured` |
| `stokesRelaxationTime` | `diameter` (m), `rhoParticle` (kg/m^3), `mu` (Pa s) | s | `stokesRelaxationTime`, `stokesRelaxationTimeF32`, `stokesRelaxationTimePropagate`, `stokesRelaxationTimeF32Propagate`, `stokesRelaxationTimeMeasured`, `stokesRelaxationTimeF32Measured` |
| `stokesTransientVelocity` | `time` (s), `tau` (s), `v0` (m/s), `vTerminal` (m/s) | m/s | `stokesTransientVelocity`, `stokesTransientVelocityF32`, `stokesTransientVelocityPropagate`, `stokesTransientVelocityF32Propagate`, `stokesTransientVelocityMeasured`, `stokesTransientVelocityF32Measured` |
| `stokesTransientDistance` | `time` (s), `tau` (s), `v0` (m/s), `vTerminal` (m/s) | m | `stokesTransientDistance`, `stokesTransientDistanceF32`, `stokesTransientDistancePropagate`, `stokesTransientDistanceF32Propagate`, `stokesTransientDistanceMeasured`, `stokesTransientDistanceF32Measured` |
| `stokesTerminalVelocity` | `diameter` (m), `rhoParticle` (kg/m^3), `rhoFluid` (kg/m^3), `mu` (Pa s), `g` (m/s^2) | m/s | `stokesTerminalVelocity`, `stokesTerminalVelocityF32`, `stokesTerminalVelocityPropagate`, `stokesTerminalVelocityF32Propagate`, `stokesTerminalVelocityMeasured`, `stokesTerminalVelocityF32Measured` |
| `fluidizedBedPressureDrop` | `height` (m), `voidage` (1), `rhoParticle` (kg/m^3), `rhoFluid` (kg/m^3), `g` (m/s^2) | 1 | `fluidizedBedPressureDrop`, `fluidizedBedPressureDropF32`, `fluidizedBedPressureDropPropagate`, `fluidizedBedPressureDropF32Propagate`, `fluidizedBedPressureDropMeasured`, `fluidizedBedPressureDropF32Measured` |
| `bedHeightAtVoidage` | `height0` (m), `voidage0` (1), `voidage` (1) | 1 | `bedHeightAtVoidage`, `bedHeightAtVoidageF32`, `bedHeightAtVoidagePropagate`, `bedHeightAtVoidageF32Propagate`, `bedHeightAtVoidageMeasured`, `bedHeightAtVoidageF32Measured` |
| `richardsonMinimumFluidizationReynolds` | `ar` (1) | 1 | `richardsonMinimumFluidizationReynolds`, `richardsonMinimumFluidizationReynoldsF32`, `richardsonMinimumFluidizationReynoldsPropagate`, `richardsonMinimumFluidizationReynoldsF32Propagate`, `richardsonMinimumFluidizationReynoldsMeasured`, `richardsonMinimumFluidizationReynoldsF32Measured` |
| `saxenaVogelMinimumFluidizationReynolds` | `ar` (1) | 1 | `saxenaVogelMinimumFluidizationReynolds`, `saxenaVogelMinimumFluidizationReynoldsF32`, `saxenaVogelMinimumFluidizationReynoldsPropagate`, `saxenaVogelMinimumFluidizationReynoldsF32Propagate`, `saxenaVogelMinimumFluidizationReynoldsMeasured`, `saxenaVogelMinimumFluidizationReynoldsF32Measured` |
| `babuMinimumFluidizationReynolds` | `ar` (1) | 1 | `babuMinimumFluidizationReynolds`, `babuMinimumFluidizationReynoldsF32`, `babuMinimumFluidizationReynoldsPropagate`, `babuMinimumFluidizationReynoldsF32Propagate`, `babuMinimumFluidizationReynoldsMeasured`, `babuMinimumFluidizationReynoldsF32Measured` |
| `thonglimpMinimumFluidizationReynolds` | `ar` (1) | 1 | `thonglimpMinimumFluidizationReynolds`, `thonglimpMinimumFluidizationReynoldsF32`, `thonglimpMinimumFluidizationReynoldsPropagate`, `thonglimpMinimumFluidizationReynoldsF32Propagate`, `thonglimpMinimumFluidizationReynoldsMeasured`, `thonglimpMinimumFluidizationReynoldsF32Measured` |
| `dragCoefficient` | `law` (law code), `sphericity` (1), `re` (1) | 1 | `dragCoefficient`, `dragCoefficientF32` |
| `settlingVelocity` | `law` (law code), `sphericity` (1), `diameter` (m), `rhoParticle` (kg/m^3), `rhoFluid` (kg/m^3), `mu` (Pa s), `g` (m/s^2) | m/s | `settlingVelocity`, `settlingVelocityF32` |
| `terminalReynoldsNumber` | `drag` (callback), `ar` (1), `reMax` (1) | 1 | `terminalReynoldsNumber`, `terminalReynoldsNumberF32` |
| `terminalVelocity` | `drag` (callback), `diameter` (m), `rhoParticle` (kg/m^3), `rhoFluid` (kg/m^3), `mu` (Pa s), `g` (m/s^2), `reMax` (1) | m/s | `terminalVelocity`, `terminalVelocityF32` |
| `francisWallFactor` | `wallRatio` (1) | 1 | `francisWallFactor`, `francisWallFactorF32`, `francisWallFactorPropagate`, `francisWallFactorF32Propagate`, `francisWallFactorMeasured`, `francisWallFactorF32Measured` |
| `habermanSayreWallFactor` | `wallRatio` (1) | 1 | `habermanSayreWallFactor`, `habermanSayreWallFactorF32`, `habermanSayreWallFactorPropagate`, `habermanSayreWallFactorF32Propagate`, `habermanSayreWallFactorMeasured`, `habermanSayreWallFactorF32Measured` |
| `munroeWallFactor` | `wallRatio` (1) | 1 | `munroeWallFactor`, `munroeWallFactorF32`, `munroeWallFactorPropagate`, `munroeWallFactorF32Propagate`, `munroeWallFactorMeasured`, `munroeWallFactorF32Measured` |
| `diFeliceWallFactor` | `re` (1), `wallRatio` (1) | 1 | `diFeliceWallFactor`, `diFeliceWallFactorF32`, `diFeliceWallFactorPropagate`, `diFeliceWallFactorF32Propagate`, `diFeliceWallFactorMeasured`, `diFeliceWallFactorF32Measured` |
| `dimensionlessDiameter` | `diameter` (m), `rhoParticle` (kg/m^3), `rhoFluid` (kg/m^3), `mu` (Pa s), `g` (m/s^2) | 1 | `dimensionlessDiameter`, `dimensionlessDiameterF32`, `dimensionlessDiameterPropagate`, `dimensionlessDiameterF32Propagate`, `dimensionlessDiameterMeasured`, `dimensionlessDiameterF32Measured` |
| `dimensionlessVelocity` | `velocity` (m/s), `rhoParticle` (kg/m^3), `rhoFluid` (kg/m^3), `mu` (Pa s), `g` (m/s^2) | 1 | `dimensionlessVelocity`, `dimensionlessVelocityF32`, `dimensionlessVelocityPropagate`, `dimensionlessVelocityF32Propagate`, `dimensionlessVelocityMeasured`, `dimensionlessVelocityF32Measured` |
| `stokesNumber` | `velocity` (m/s), `diameter` (m), `rhoParticle` (kg/m^3), `mu` (Pa s), `length` (m) | 1 | `stokesNumber`, `stokesNumberF32`, `stokesNumberPropagate`, `stokesNumberF32Propagate`, `stokesNumberMeasured`, `stokesNumberF32Measured` |
| `fergusonChurchDimensionlessVelocity` | `dStar` (1), `c1` (1), `c2` (1) | 1 | `fergusonChurchDimensionlessVelocity`, `fergusonChurchDimensionlessVelocityF32`, `fergusonChurchDimensionlessVelocityPropagate`, `fergusonChurchDimensionlessVelocityF32Propagate`, `fergusonChurchDimensionlessVelocityMeasured`, `fergusonChurchDimensionlessVelocityF32Measured` |
| `hadamardRybczynskiFactor` | `viscosityRatio` (1) | 1 | `hadamardRybczynskiFactor`, `hadamardRybczynskiFactorF32`, `hadamardRybczynskiFactorPropagate`, `hadamardRybczynskiFactorF32Propagate`, `hadamardRybczynskiFactorMeasured`, `hadamardRybczynskiFactorF32Measured` |
| `hadamardRybczynskiDragCoefficient` | `re` (1), `viscosityRatio` (1) | 1 | `hadamardRybczynskiDragCoefficient`, `hadamardRybczynskiDragCoefficientF32`, `hadamardRybczynskiDragCoefficientPropagate`, `hadamardRybczynskiDragCoefficientF32Propagate`, `hadamardRybczynskiDragCoefficientMeasured`, `hadamardRybczynskiDragCoefficientF32Measured` |
| `hadamardRybczynskiTerminalVelocity` | `diameter` (m), `rhoParticle` (kg/m^3), `rhoFluid` (kg/m^3), `mu` (Pa s), `muParticle` (Pa s), `g` (m/s^2) | m/s | `hadamardRybczynskiTerminalVelocity`, `hadamardRybczynskiTerminalVelocityF32`, `hadamardRybczynskiTerminalVelocityPropagate`, `hadamardRybczynskiTerminalVelocityF32Propagate`, `hadamardRybczynskiTerminalVelocityMeasured`, `hadamardRybczynskiTerminalVelocityF32Measured` |
| `holzerSommerfeldDragCoefficient` | `re` (1), `sphericity` (1), `crosswiseSphericity` (1) | 1 | `holzerSommerfeldDragCoefficient`, `holzerSommerfeldDragCoefficientF32`, `holzerSommerfeldDragCoefficientPropagate`, `holzerSommerfeldDragCoefficientF32Propagate`, `holzerSommerfeldDragCoefficientMeasured`, `holzerSommerfeldDragCoefficientF32Measured` |
| `tranCongDragCoefficient` | `re` (1), `diameterRatio` (1), `circularity` (1) | 1 | `tranCongDragCoefficient`, `tranCongDragCoefficientF32`, `tranCongDragCoefficientPropagate`, `tranCongDragCoefficientF32Propagate`, `tranCongDragCoefficientMeasured`, `tranCongDragCoefficientF32Measured` |
| `bassetHistoryForce` | `relativeVelocity` (m/s), `dt` (s), `diameter` (m), `rhoFluid` (kg/m^3), `mu` (Pa s) | N | `bassetHistoryForce`, `bassetHistoryForceF32` |
| `particleTrajectoryStep` | `drag` (callback), `state` (m, m, m/s, m/s), `diameter` (m), `rhoParticle` (kg/m^3), `rhoFluid` (kg/m^3), `mu` (Pa s), `g` (m/s^2), `fluidVelocity` (m/s), `dt` (s) | m, m, m/s, m/s | `particleTrajectoryStep`, `particleTrajectoryStepF32` |
| `powerLawParticleReynoldsNumber` | `velocity` (m/s), `diameter` (m), `rhoFluid` (kg/m^3), `consistency` (Pa s^n), `flowIndex` (1) | 1 | `powerLawParticleReynoldsNumber`, `powerLawParticleReynoldsNumberF32`, `powerLawParticleReynoldsNumberPropagate`, `powerLawParticleReynoldsNumberF32Propagate`, `powerLawParticleReynoldsNumberMeasured`, `powerLawParticleReynoldsNumberF32Measured` |
| `powerLawDragCoefficientAmu` | `re` (1), `flowIndex` (1) | AMU form | `powerLawDragCoefficientAmu`, `powerLawDragCoefficientAmuF32`, `powerLawDragCoefficientAmuPropagate`, `powerLawDragCoefficientAmuF32Propagate`, `powerLawDragCoefficientAmuMeasured`, `powerLawDragCoefficientAmuF32Measured` |
| `powerLawDragCoefficientKmy` | `re` (1), `flowIndex` (1) | KMY form | `powerLawDragCoefficientKmy`, `powerLawDragCoefficientKmyF32`, `powerLawDragCoefficientKmyPropagate`, `powerLawDragCoefficientKmyF32Propagate`, `powerLawDragCoefficientKmyMeasured`, `powerLawDragCoefficientKmyF32Measured` |
| `powerLawTerminalVelocityAmu` | `diameter` (m), `rhoParticle` (kg/m^3), `rhoFluid` (kg/m^3), `consistency` (Pa s^n), `flowIndex` (1), `g` (m/s^2) | AMU form | `powerLawTerminalVelocityAmu`, `powerLawTerminalVelocityAmuF32`, `powerLawTerminalVelocityAmuPropagate`, `powerLawTerminalVelocityAmuF32Propagate`, `powerLawTerminalVelocityAmuMeasured`, `powerLawTerminalVelocityAmuF32Measured` |
| `powerLawTerminalVelocityKmy` | `diameter` (m), `rhoParticle` (kg/m^3), `rhoFluid` (kg/m^3), `consistency` (Pa s^n), `flowIndex` (1), `g` (m/s^2) | KMY form | `powerLawTerminalVelocityKmy`, `powerLawTerminalVelocityKmyF32`, `powerLawTerminalVelocityKmyPropagate`, `powerLawTerminalVelocityKmyF32Propagate`, `powerLawTerminalVelocityKmyMeasured`, `powerLawTerminalVelocityKmyF32Measured` |
| `gravityYieldNumber` | `yieldStress` (Pa), `diameter` (m), `rhoParticle` (kg/m^3), `rhoFluid` (kg/m^3), `g` (m/s^2) | 1 | `gravityYieldNumber`, `gravityYieldNumberF32`, `gravityYieldNumberPropagate`, `gravityYieldNumberF32Propagate`, `gravityYieldNumberMeasured`, `gravityYieldNumberF32Measured` |
| `eotvosNumber` | `diameter` (m), `rhoParticle` (kg/m^3), `rhoFluid` (kg/m^3), `surfaceTension` (N/m), `g` (m/s^2) | 1 | `eotvosNumber`, `eotvosNumberF32`, `eotvosNumberPropagate`, `eotvosNumberF32Propagate`, `eotvosNumberMeasured`, `eotvosNumberF32Measured` |
| `mortonNumber` | `rhoParticle` (kg/m^3), `rhoFluid` (kg/m^3), `mu` (Pa s), `surfaceTension` (N/m), `g` (m/s^2) | 1 | `mortonNumber`, `mortonNumberF32`, `mortonNumberPropagate`, `mortonNumberF32Propagate`, `mortonNumberMeasured`, `mortonNumberF32Measured` |
| `mendelsonBubbleVelocity` | `diameter` (m), `rhoFluid` (kg/m^3), `surfaceTension` (N/m), `g` (m/s^2) | 1 | `mendelsonBubbleVelocity`, `mendelsonBubbleVelocityF32`, `mendelsonBubbleVelocityPropagate`, `mendelsonBubbleVelocityF32Propagate`, `mendelsonBubbleVelocityMeasured`, `mendelsonBubbleVelocityF32Measured` |
| `daviesTaylorBubbleVelocity` | `curvatureRadius` (m), `g` (m/s^2) | 1 | `daviesTaylorBubbleVelocity`, `daviesTaylorBubbleVelocityF32`, `daviesTaylorBubbleVelocityPropagate`, `daviesTaylorBubbleVelocityF32Propagate`, `daviesTaylorBubbleVelocityMeasured`, `daviesTaylorBubbleVelocityF32Measured` |
| `bubbleDragCoefficientTomiyamaClean` | `re` (1), `eotvos` (1) | 1 | `bubbleDragCoefficientTomiyamaClean`, `bubbleDragCoefficientTomiyamaCleanF32`, `bubbleDragCoefficientTomiyamaCleanPropagate`, `bubbleDragCoefficientTomiyamaCleanF32Propagate`, `bubbleDragCoefficientTomiyamaCleanMeasured`, `bubbleDragCoefficientTomiyamaCleanF32Measured` |
| `bubbleDragCoefficientTomiyamaContaminated` | `re` (1), `eotvos` (1) | 1 | `bubbleDragCoefficientTomiyamaContaminated`, `bubbleDragCoefficientTomiyamaContaminatedF32`, `bubbleDragCoefficientTomiyamaContaminatedPropagate`, `bubbleDragCoefficientTomiyamaContaminatedF32Propagate`, `bubbleDragCoefficientTomiyamaContaminatedMeasured`, `bubbleDragCoefficientTomiyamaContaminatedF32Measured` |
| `distortedDragCoefficientIshiiZuber` | `eotvos` (1) | 1 | `distortedDragCoefficientIshiiZuber`, `distortedDragCoefficientIshiiZuberF32`, `distortedDragCoefficientIshiiZuberPropagate`, `distortedDragCoefficientIshiiZuberF32Propagate`, `distortedDragCoefficientIshiiZuberMeasured`, `distortedDragCoefficientIshiiZuberF32Measured` |
| `graceTerminalVelocity` | `diameter` (m), `rhoParticle` (kg/m^3), `rhoFluid` (kg/m^3), `mu` (Pa s), `surfaceTension` (N/m), `g` (m/s^2) | 1 | `graceTerminalVelocity`, `graceTerminalVelocityF32`, `graceTerminalVelocityPropagate`, `graceTerminalVelocityF32Propagate`, `graceTerminalVelocityMeasured`, `graceTerminalVelocityF32Measured` |
| `randomBedVoidageJeschar` | `diameterRatio` (1) | 1 | `randomBedVoidageJeschar`, `randomBedVoidageJescharF32`, `randomBedVoidageJescharPropagate`, `randomBedVoidageJescharF32Propagate`, `randomBedVoidageJescharMeasured`, `randomBedVoidageJescharF32Measured` |
| `randomBedVoidageDixon` | `diameterRatio` (1) | 1 | `randomBedVoidageDixon`, `randomBedVoidageDixonF32`, `randomBedVoidageDixonPropagate`, `randomBedVoidageDixonF32Propagate`, `randomBedVoidageDixonMeasured`, `randomBedVoidageDixonF32Measured` |
| `particleReynoldsNumberRatio` | `velocity` (m/s), `diameter` (m), `rhoFluid` (kg/m^3), `mu` (Pa s) | 1 | `particleReynoldsNumberRatio` |
| `particleReynoldsNumberI64` | `velocity` (m/s), `diameter` (m), `rhoFluid` (kg/m^3), `mu` (Pa s) | 1 | `particleReynoldsNumberI64` |
| `packedBedReynoldsNumberRatio` | `velocity` (m/s), `diameter` (m), `rhoFluid` (kg/m^3), `mu` (Pa s), `voidage` (1) | 1 | `packedBedReynoldsNumberRatio` |
| `packedBedReynoldsNumberI64` | `velocity` (m/s), `diameter` (m), `rhoFluid` (kg/m^3), `mu` (Pa s), `voidage` (1) | 1 | `packedBedReynoldsNumberI64` |
| `archimedesNumberRatio` | `diameter` (m), `rhoParticle` (kg/m^3), `rhoFluid` (kg/m^3), `mu` (Pa s), `g` (m/s^2) | 1 | `archimedesNumberRatio` |
| `archimedesNumberI64` | `diameter` (m), `rhoParticle` (kg/m^3), `rhoFluid` (kg/m^3), `mu` (Pa s), `g` (m/s^2) | 1 | `archimedesNumberI64` |
| `stokesDragCoefficientRatio` | `re` (1) | 1 | `stokesDragCoefficientRatio` |
| `stokesDragCoefficientI64` | `re` (1) | 1 | `stokesDragCoefficientI64` |
| `oseenDragCoefficientRatio` | `re` (1) | 1 | `oseenDragCoefficientRatio` |
| `oseenDragCoefficientI64` | `re` (1) | 1 | `oseenDragCoefficientI64` |
| `schillerNaumannDragCoefficientRatio` | `re` (1) | 1 | `schillerNaumannDragCoefficientRatio` |
| `schillerNaumannDragCoefficientI64` | `re` (1) | 1 | `schillerNaumannDragCoefficientI64` |
| `cliftGauvinDragCoefficientRatio` | `re` (1) | 1 | `cliftGauvinDragCoefficientRatio` |
| `cliftGauvinDragCoefficientI64` | `re` (1) | 1 | `cliftGauvinDragCoefficientI64` |
| `haiderLevenspielDragCoefficientRatio` | `re` (1) | 1 | `haiderLevenspielDragCoefficientRatio` |
| `haiderLevenspielDragCoefficientI64` | `re` (1) | 1 | `haiderLevenspielDragCoefficientI64` |
| `morrisonDragCoefficientRatio` | `re` (1) | 1 | `morrisonDragCoefficientRatio` |
| `morrisonDragCoefficientI64` | `re` (1) | 1 | `morrisonDragCoefficientI64` |
| `almedeijDragCoefficientRatio` | `re` (1) | 1 | `almedeijDragCoefficientRatio` |
| `almedeijDragCoefficientI64` | `re` (1) | 1 | `almedeijDragCoefficientI64` |
| `ceylanDragCoefficientRatio` | `re` (1) | 1 | `ceylanDragCoefficientRatio` |
| `ceylanDragCoefficientI64` | `re` (1) | 1 | `ceylanDragCoefficientI64` |
| `chengDragCoefficientRatio` | `re` (1) | 1 | `chengDragCoefficientRatio` |
| `chengDragCoefficientI64` | `re` (1) | 1 | `chengDragCoefficientI64` |
| `khanRichardsonDragCoefficientRatio` | `re` (1) | 1 | `khanRichardsonDragCoefficientRatio` |
| `khanRichardsonDragCoefficientI64` | `re` (1) | 1 | `khanRichardsonDragCoefficientI64` |
| `swameeOjhaDragCoefficientRatio` | `re` (1) | 1 | `swameeOjhaDragCoefficientRatio` |
| `swameeOjhaDragCoefficientI64` | `re` (1) | 1 | `swameeOjhaDragCoefficientI64` |
| `rouseDragCoefficientRatio` | `re` (1) | 1 | `rouseDragCoefficientRatio` |
| `rouseDragCoefficientI64` | `re` (1) | 1 | `rouseDragCoefficientI64` |
| `engelundHansenDragCoefficientRatio` | `re` (1) | 1 | `engelundHansenDragCoefficientRatio` |
| `engelundHansenDragCoefficientI64` | `re` (1) | 1 | `engelundHansenDragCoefficientI64` |
| `grafDragCoefficientRatio` | `re` (1) | 1 | `grafDragCoefficientRatio` |
| `grafDragCoefficientI64` | `re` (1) | 1 | `grafDragCoefficientI64` |
| `mikhailovFreireDragCoefficientRatio` | `re` (1) | 1 | `mikhailovFreireDragCoefficientRatio` |
| `mikhailovFreireDragCoefficientI64` | `re` (1) | 1 | `mikhailovFreireDragCoefficientI64` |
| `haiderLevenspielShapeDragCoefficientRatio` | `re` (1), `sphericity` (1) | 1 | `haiderLevenspielShapeDragCoefficientRatio` |
| `haiderLevenspielShapeDragCoefficientI64` | `re` (1), `sphericity` (1) | 1 | `haiderLevenspielShapeDragCoefficientI64` |
| `ganserDragCoefficientRatio` | `re` (1), `sphericity` (1) | 1 | `ganserDragCoefficientRatio` |
| `ganserDragCoefficientI64` | `re` (1), `sphericity` (1) | 1 | `ganserDragCoefficientI64` |
| `ergunMinimumFluidizationReynoldsRatio` | `ar` (1), `voidage` (1), `sphericity` (1) | 1 | `ergunMinimumFluidizationReynoldsRatio` |
| `ergunMinimumFluidizationReynoldsI64` | `ar` (1), `voidage` (1), `sphericity` (1) | 1 | `ergunMinimumFluidizationReynoldsI64` |
| `wenYuMinimumFluidizationReynoldsRatio` | `ar` (1) | 1 | `wenYuMinimumFluidizationReynoldsRatio` |
| `wenYuMinimumFluidizationReynoldsI64` | `ar` (1) | 1 | `wenYuMinimumFluidizationReynoldsI64` |
| `chitesterMinimumFluidizationReynoldsRatio` | `ar` (1) | 1 | `chitesterMinimumFluidizationReynoldsRatio` |
| `chitesterMinimumFluidizationReynoldsI64` | `ar` (1) | 1 | `chitesterMinimumFluidizationReynoldsI64` |
| `graceMinimumFluidizationReynoldsRatio` | `ar` (1) | 1 | `graceMinimumFluidizationReynoldsRatio` |
| `graceMinimumFluidizationReynoldsI64` | `ar` (1) | 1 | `graceMinimumFluidizationReynoldsI64` |
| `wenYuVoidageInertialRatio` | `sphericity` (1) | 1 | `wenYuVoidageInertialRatio` |
| `wenYuVoidageInertialI64` | `sphericity` (1) | 1 | `wenYuVoidageInertialI64` |
| `wenYuVoidageViscousRatio` | `sphericity` (1) | 1 | `wenYuVoidageViscousRatio` |
| `wenYuVoidageViscousI64` | `sphericity` (1) | 1 | `wenYuVoidageViscousI64` |
| `richardsonZakiExponentRatio` | `re` (1), `wallRatio` (1) | 1 | `richardsonZakiExponentRatio` |
| `richardsonZakiExponentI64` | `re` (1), `wallRatio` (1) | 1 | `richardsonZakiExponentI64` |
| `garsideAlDibouniExponentRatio` | `re` (1) | 1 | `garsideAlDibouniExponentRatio` |
| `garsideAlDibouniExponentI64` | `re` (1) | 1 | `garsideAlDibouniExponentI64` |
| `roweExponentRatio` | `re` (1) | 1 | `roweExponentRatio` |
| `roweExponentI64` | `re` (1) | 1 | `roweExponentI64` |
| `hinderedSettlingVelocityRatio` | `vTerminal` (m/s), `voidage` (1), `n` (1) | 1 | `hinderedSettlingVelocityRatio` |
| `hinderedSettlingVelocityI64` | `vTerminal` (m/s), `voidage` (1), `n` (1) | 1 | `hinderedSettlingVelocityI64` |
| `expandedBedVoidageRatio` | `velocity` (m/s), `vTerminal` (m/s), `n` (1) | 1 | `expandedBedVoidageRatio` |
| `expandedBedVoidageI64` | `velocity` (m/s), `vTerminal` (m/s), `n` (1) | 1 | `expandedBedVoidageI64` |
| `ergunPressureGradientRatio` | `diameter` (m), `voidage` (1), `velocity` (m/s), `rhoFluid` (kg/m^3), `mu` (Pa s) | 1 | `ergunPressureGradientRatio` |
| `ergunPressureGradientI64` | `diameter` (m), `voidage` (1), `velocity` (m/s), `rhoFluid` (kg/m^3), `mu` (Pa s) | 1 | `ergunPressureGradientI64` |
| `ktaPressureGradientRatio` | `diameter` (m), `voidage` (1), `velocity` (m/s), `rhoFluid` (kg/m^3), `mu` (Pa s) | 1 | `ktaPressureGradientRatio` |
| `ktaPressureGradientI64` | `diameter` (m), `voidage` (1), `velocity` (m/s), `rhoFluid` (kg/m^3), `mu` (Pa s) | 1 | `ktaPressureGradientI64` |
| `kozenyCarmanPressureGradientRatio` | `diameter` (m), `voidage` (1), `velocity` (m/s), `rhoFluid` (kg/m^3), `mu` (Pa s) | 1 | `kozenyCarmanPressureGradientRatio` |
| `kozenyCarmanPressureGradientI64` | `diameter` (m), `voidage` (1), `velocity` (m/s), `rhoFluid` (kg/m^3), `mu` (Pa s) | 1 | `kozenyCarmanPressureGradientI64` |
| `ergunSuperficialVelocityRatio` | `diameter` (m), `voidage` (1), `gradient` (Pa/m), `rhoFluid` (kg/m^3), `mu` (Pa s) | 1 | `ergunSuperficialVelocityRatio` |
| `ergunSuperficialVelocityI64` | `diameter` (m), `voidage` (1), `gradient` (Pa/m), `rhoFluid` (kg/m^3), `mu` (Pa s) | 1 | `ergunSuperficialVelocityI64` |
| `stokesRelaxationTimeRatio` | `diameter` (m), `rhoParticle` (kg/m^3), `mu` (Pa s) | 1 | `stokesRelaxationTimeRatio` |
| `stokesRelaxationTimeI64` | `diameter` (m), `rhoParticle` (kg/m^3), `mu` (Pa s) | 1 | `stokesRelaxationTimeI64` |
| `stokesTransientVelocityRatio` | `time` (s), `tau` (s), `v0` (m/s), `vTerminal` (m/s) | 1 | `stokesTransientVelocityRatio` |
| `stokesTransientVelocityI64` | `time` (s), `tau` (s), `v0` (m/s), `vTerminal` (m/s) | 1 | `stokesTransientVelocityI64` |
| `stokesTransientDistanceRatio` | `time` (s), `tau` (s), `v0` (m/s), `vTerminal` (m/s) | 1 | `stokesTransientDistanceRatio` |
| `stokesTransientDistanceI64` | `time` (s), `tau` (s), `v0` (m/s), `vTerminal` (m/s) | 1 | `stokesTransientDistanceI64` |
| `stokesTerminalVelocityRatio` | `diameter` (m), `rhoParticle` (kg/m^3), `rhoFluid` (kg/m^3), `mu` (Pa s), `g` (m/s^2) | 1 | `stokesTerminalVelocityRatio` |
| `stokesTerminalVelocityI64` | `diameter` (m), `rhoParticle` (kg/m^3), `rhoFluid` (kg/m^3), `mu` (Pa s), `g` (m/s^2) | 1 | `stokesTerminalVelocityI64` |
| `fluidizedBedPressureDropRatio` | `height` (m), `voidage` (1), `rhoParticle` (kg/m^3), `rhoFluid` (kg/m^3), `g` (m/s^2) | 1 | `fluidizedBedPressureDropRatio` |
| `fluidizedBedPressureDropI64` | `height` (m), `voidage` (1), `rhoParticle` (kg/m^3), `rhoFluid` (kg/m^3), `g` (m/s^2) | 1 | `fluidizedBedPressureDropI64` |
| `bedHeightAtVoidageRatio` | `height0` (m), `voidage0` (1), `voidage` (1) | 1 | `bedHeightAtVoidageRatio` |
| `bedHeightAtVoidageI64` | `height0` (m), `voidage0` (1), `voidage` (1) | 1 | `bedHeightAtVoidageI64` |
| `richardsonMinimumFluidizationReynoldsRatio` | `ar` (1) | 1 | `richardsonMinimumFluidizationReynoldsRatio` |
| `richardsonMinimumFluidizationReynoldsI64` | `ar` (1) | 1 | `richardsonMinimumFluidizationReynoldsI64` |
| `saxenaVogelMinimumFluidizationReynoldsRatio` | `ar` (1) | 1 | `saxenaVogelMinimumFluidizationReynoldsRatio` |
| `saxenaVogelMinimumFluidizationReynoldsI64` | `ar` (1) | 1 | `saxenaVogelMinimumFluidizationReynoldsI64` |
| `babuMinimumFluidizationReynoldsRatio` | `ar` (1) | 1 | `babuMinimumFluidizationReynoldsRatio` |
| `babuMinimumFluidizationReynoldsI64` | `ar` (1) | 1 | `babuMinimumFluidizationReynoldsI64` |
| `thonglimpMinimumFluidizationReynoldsRatio` | `ar` (1) | 1 | `thonglimpMinimumFluidizationReynoldsRatio` |
| `thonglimpMinimumFluidizationReynoldsI64` | `ar` (1) | 1 | `thonglimpMinimumFluidizationReynoldsI64` |
| `francisWallFactorRatio` | `wallRatio` (1) | 1 | `francisWallFactorRatio` |
| `francisWallFactorI64` | `wallRatio` (1) | 1 | `francisWallFactorI64` |
| `habermanSayreWallFactorRatio` | `wallRatio` (1) | 1 | `habermanSayreWallFactorRatio` |
| `habermanSayreWallFactorI64` | `wallRatio` (1) | 1 | `habermanSayreWallFactorI64` |
| `munroeWallFactorRatio` | `wallRatio` (1) | 1 | `munroeWallFactorRatio` |
| `munroeWallFactorI64` | `wallRatio` (1) | 1 | `munroeWallFactorI64` |
| `diFeliceWallFactorRatio` | `re` (1), `wallRatio` (1) | 1 | `diFeliceWallFactorRatio` |
| `diFeliceWallFactorI64` | `re` (1), `wallRatio` (1) | 1 | `diFeliceWallFactorI64` |
| `dimensionlessDiameterRatio` | `diameter` (m), `rhoParticle` (kg/m^3), `rhoFluid` (kg/m^3), `mu` (Pa s), `g` (m/s^2) | 1 | `dimensionlessDiameterRatio` |
| `dimensionlessDiameterI64` | `diameter` (m), `rhoParticle` (kg/m^3), `rhoFluid` (kg/m^3), `mu` (Pa s), `g` (m/s^2) | 1 | `dimensionlessDiameterI64` |
| `dimensionlessVelocityRatio` | `velocity` (m/s), `rhoParticle` (kg/m^3), `rhoFluid` (kg/m^3), `mu` (Pa s), `g` (m/s^2) | 1 | `dimensionlessVelocityRatio` |
| `dimensionlessVelocityI64` | `velocity` (m/s), `rhoParticle` (kg/m^3), `rhoFluid` (kg/m^3), `mu` (Pa s), `g` (m/s^2) | 1 | `dimensionlessVelocityI64` |
| `stokesNumberRatio` | `velocity` (m/s), `diameter` (m), `rhoParticle` (kg/m^3), `mu` (Pa s), `length` (m) | 1 | `stokesNumberRatio` |
| `stokesNumberI64` | `velocity` (m/s), `diameter` (m), `rhoParticle` (kg/m^3), `mu` (Pa s), `length` (m) | 1 | `stokesNumberI64` |
| `fergusonChurchDimensionlessVelocityRatio` | `dStar` (1), `c1` (1), `c2` (1) | 1 | `fergusonChurchDimensionlessVelocityRatio` |
| `fergusonChurchDimensionlessVelocityI64` | `dStar` (1), `c1` (1), `c2` (1) | 1 | `fergusonChurchDimensionlessVelocityI64` |
| `hadamardRybczynskiFactorRatio` | `viscosityRatio` (1) | 1 | `hadamardRybczynskiFactorRatio` |
| `hadamardRybczynskiFactorI64` | `viscosityRatio` (1) | 1 | `hadamardRybczynskiFactorI64` |
| `hadamardRybczynskiDragCoefficientRatio` | `re` (1), `viscosityRatio` (1) | 1 | `hadamardRybczynskiDragCoefficientRatio` |
| `hadamardRybczynskiDragCoefficientI64` | `re` (1), `viscosityRatio` (1) | 1 | `hadamardRybczynskiDragCoefficientI64` |
| `hadamardRybczynskiTerminalVelocityRatio` | `diameter` (m), `rhoParticle` (kg/m^3), `rhoFluid` (kg/m^3), `mu` (Pa s), `muParticle` (Pa s), `g` (m/s^2) | 1 | `hadamardRybczynskiTerminalVelocityRatio` |
| `hadamardRybczynskiTerminalVelocityI64` | `diameter` (m), `rhoParticle` (kg/m^3), `rhoFluid` (kg/m^3), `mu` (Pa s), `muParticle` (Pa s), `g` (m/s^2) | 1 | `hadamardRybczynskiTerminalVelocityI64` |
| `holzerSommerfeldDragCoefficientRatio` | `re` (1), `sphericity` (1), `crosswiseSphericity` (1) | 1 | `holzerSommerfeldDragCoefficientRatio` |
| `holzerSommerfeldDragCoefficientI64` | `re` (1), `sphericity` (1), `crosswiseSphericity` (1) | 1 | `holzerSommerfeldDragCoefficientI64` |
| `tranCongDragCoefficientRatio` | `re` (1), `diameterRatio` (1), `circularity` (1) | 1 | `tranCongDragCoefficientRatio` |
| `tranCongDragCoefficientI64` | `re` (1), `diameterRatio` (1), `circularity` (1) | 1 | `tranCongDragCoefficientI64` |
| `powerLawParticleReynoldsNumberRatio` | `velocity` (m/s), `diameter` (m), `rhoFluid` (kg/m^3), `consistency` (Pa s^n), `flowIndex` (1) | 1 | `powerLawParticleReynoldsNumberRatio` |
| `powerLawParticleReynoldsNumberI64` | `velocity` (m/s), `diameter` (m), `rhoFluid` (kg/m^3), `consistency` (Pa s^n), `flowIndex` (1) | 1 | `powerLawParticleReynoldsNumberI64` |
| `powerLawDragCoefficientAmuRatio` | `re` (1), `flowIndex` (1) | 1 | `powerLawDragCoefficientAmuRatio` |
| `powerLawDragCoefficientAmuI64` | `re` (1), `flowIndex` (1) | 1 | `powerLawDragCoefficientAmuI64` |
| `powerLawDragCoefficientKmyRatio` | `re` (1), `flowIndex` (1) | 1 | `powerLawDragCoefficientKmyRatio` |
| `powerLawDragCoefficientKmyI64` | `re` (1), `flowIndex` (1) | 1 | `powerLawDragCoefficientKmyI64` |
| `powerLawTerminalVelocityAmuRatio` | `diameter` (m), `rhoParticle` (kg/m^3), `rhoFluid` (kg/m^3), `consistency` (Pa s^n), `flowIndex` (1), `g` (m/s^2) | 1 | `powerLawTerminalVelocityAmuRatio` |
| `powerLawTerminalVelocityAmuI64` | `diameter` (m), `rhoParticle` (kg/m^3), `rhoFluid` (kg/m^3), `consistency` (Pa s^n), `flowIndex` (1), `g` (m/s^2) | 1 | `powerLawTerminalVelocityAmuI64` |
| `powerLawTerminalVelocityKmyRatio` | `diameter` (m), `rhoParticle` (kg/m^3), `rhoFluid` (kg/m^3), `consistency` (Pa s^n), `flowIndex` (1), `g` (m/s^2) | 1 | `powerLawTerminalVelocityKmyRatio` |
| `powerLawTerminalVelocityKmyI64` | `diameter` (m), `rhoParticle` (kg/m^3), `rhoFluid` (kg/m^3), `consistency` (Pa s^n), `flowIndex` (1), `g` (m/s^2) | 1 | `powerLawTerminalVelocityKmyI64` |
| `gravityYieldNumberRatio` | `yieldStress` (Pa), `diameter` (m), `rhoParticle` (kg/m^3), `rhoFluid` (kg/m^3), `g` (m/s^2) | 1 | `gravityYieldNumberRatio` |
| `gravityYieldNumberI64` | `yieldStress` (Pa), `diameter` (m), `rhoParticle` (kg/m^3), `rhoFluid` (kg/m^3), `g` (m/s^2) | 1 | `gravityYieldNumberI64` |
| `eotvosNumberRatio` | `diameter` (m), `rhoParticle` (kg/m^3), `rhoFluid` (kg/m^3), `surfaceTension` (N/m), `g` (m/s^2) | 1 | `eotvosNumberRatio` |
| `eotvosNumberI64` | `diameter` (m), `rhoParticle` (kg/m^3), `rhoFluid` (kg/m^3), `surfaceTension` (N/m), `g` (m/s^2) | 1 | `eotvosNumberI64` |
| `mortonNumberRatio` | `rhoParticle` (kg/m^3), `rhoFluid` (kg/m^3), `mu` (Pa s), `surfaceTension` (N/m), `g` (m/s^2) | 1 | `mortonNumberRatio` |
| `mortonNumberI64` | `rhoParticle` (kg/m^3), `rhoFluid` (kg/m^3), `mu` (Pa s), `surfaceTension` (N/m), `g` (m/s^2) | 1 | `mortonNumberI64` |
| `mendelsonBubbleVelocityRatio` | `diameter` (m), `rhoFluid` (kg/m^3), `surfaceTension` (N/m), `g` (m/s^2) | 1 | `mendelsonBubbleVelocityRatio` |
| `mendelsonBubbleVelocityI64` | `diameter` (m), `rhoFluid` (kg/m^3), `surfaceTension` (N/m), `g` (m/s^2) | 1 | `mendelsonBubbleVelocityI64` |
| `daviesTaylorBubbleVelocityRatio` | `curvatureRadius` (m), `g` (m/s^2) | 1 | `daviesTaylorBubbleVelocityRatio` |
| `daviesTaylorBubbleVelocityI64` | `curvatureRadius` (m), `g` (m/s^2) | 1 | `daviesTaylorBubbleVelocityI64` |
| `bubbleDragCoefficientTomiyamaCleanRatio` | `re` (1), `eotvos` (1) | 1 | `bubbleDragCoefficientTomiyamaCleanRatio` |
| `bubbleDragCoefficientTomiyamaCleanI64` | `re` (1), `eotvos` (1) | 1 | `bubbleDragCoefficientTomiyamaCleanI64` |
| `bubbleDragCoefficientTomiyamaContaminatedRatio` | `re` (1), `eotvos` (1) | 1 | `bubbleDragCoefficientTomiyamaContaminatedRatio` |
| `bubbleDragCoefficientTomiyamaContaminatedI64` | `re` (1), `eotvos` (1) | 1 | `bubbleDragCoefficientTomiyamaContaminatedI64` |
| `distortedDragCoefficientIshiiZuberRatio` | `eotvos` (1) | 1 | `distortedDragCoefficientIshiiZuberRatio` |
| `distortedDragCoefficientIshiiZuberI64` | `eotvos` (1) | 1 | `distortedDragCoefficientIshiiZuberI64` |
| `graceTerminalVelocityRatio` | `diameter` (m), `rhoParticle` (kg/m^3), `rhoFluid` (kg/m^3), `mu` (Pa s), `surfaceTension` (N/m), `g` (m/s^2) | 1 | `graceTerminalVelocityRatio` |
| `graceTerminalVelocityI64` | `diameter` (m), `rhoParticle` (kg/m^3), `rhoFluid` (kg/m^3), `mu` (Pa s), `surfaceTension` (N/m), `g` (m/s^2) | 1 | `graceTerminalVelocityI64` |
| `randomBedVoidageJescharRatio` | `diameterRatio` (1) | 1 | `randomBedVoidageJescharRatio` |
| `randomBedVoidageJescharI64` | `diameterRatio` (1) | 1 | `randomBedVoidageJescharI64` |
| `randomBedVoidageDixonRatio` | `diameterRatio` (1) | 1 | `randomBedVoidageDixonRatio` |
| `randomBedVoidageDixonI64` | `diameterRatio` (1) | 1 | `randomBedVoidageDixonI64` |
| `noteText` | `note` | text | one form |

Not in this language: stokes_drag_coefficient_batch, oseen_drag_coefficient_batch, rouse_drag_coefficient_batch, batch_kernel.

These Rust helpers have no C entry point. Call the scalar methods in a loop.

### `errorKind`

**In plain words:** Generated by python3 -I tools/gen_capi.py. Do not edit by hand.

**Result:** 1.

**Methods:** `errorKind`.

### `errorKindName`

**In plain words:** Returns text.

**Result:** 1.

**Methods:** `errorKindName`.

### `version`

**In plain words:** Returns text.

**Result:** 1.

**Methods:** `version`.

### `particleReynoldsNumber`

**In plain words:** Tells you if the flow around a moving particle is smooth or turbulent. You need it before you pick a drag law.

**Inputs:**
- `velocity`: m/s
- `diameter`: m
- `rhoFluid`: kg/m^3
- `mu`: Pa s

**Result:** 1.

**Methods:** `particleReynoldsNumber`, `particleReynoldsNumberF32`, `particleReynoldsNumberPropagate`, `particleReynoldsNumberF32Propagate`, `particleReynoldsNumberMeasured`, `particleReynoldsNumberF32Measured`.

### `packedBedReynoldsNumber`

**In plain words:** Tells you if the flow between the grains of a packed bed is smooth or turbulent. Use it for a bed of particles, not for one particle.

**Inputs:**
- `velocity`: m/s
- `diameter`: m
- `rhoFluid`: kg/m^3
- `mu`: Pa s
- `voidage`: 1

**Result:** 1.

**Methods:** `packedBedReynoldsNumber`, `packedBedReynoldsNumberF32`, `packedBedReynoldsNumberPropagate`, `packedBedReynoldsNumberF32Propagate`, `packedBedReynoldsNumberMeasured`, `packedBedReynoldsNumberF32Measured`.

### `archimedesNumber`

**In plain words:** Tells you how strongly gravity drives a particle through a fluid, compared with the drag of the fluid. You need it to find the terminal speed.

**Inputs:**
- `diameter`: m
- `rhoParticle`: kg/m^3
- `rhoFluid`: kg/m^3
- `mu`: Pa s
- `g`: m/s^2

**Result:** 1.

**Methods:** `archimedesNumber`, `archimedesNumberF32`, `archimedesNumberPropagate`, `archimedesNumberF32Propagate`, `archimedesNumberMeasured`, `archimedesNumberF32Measured`.

### `stokesDragCoefficient`

**In plain words:** Gives the drag on a sphere when the flow is very slow and smooth. Use it for tiny particles in a thick fluid.

**Inputs:**
- `re`: 1

**Result:** 1.

**Methods:** `stokesDragCoefficient`, `stokesDragCoefficientF32`, `stokesDragCoefficientPropagate`, `stokesDragCoefficientF32Propagate`, `stokesDragCoefficientMeasured`, `stokesDragCoefficientF32Measured`.

### `oseenDragCoefficient`

**In plain words:** Gives the drag on a sphere for slow flow, a little more exact than the Stokes value.

**Inputs:**
- `re`: 1

**Result:** 1.

**Methods:** `oseenDragCoefficient`, `oseenDragCoefficientF32`, `oseenDragCoefficientPropagate`, `oseenDragCoefficientF32Propagate`, `oseenDragCoefficientMeasured`, `oseenDragCoefficientF32Measured`.

### `schillerNaumannDragCoefficient`

**In plain words:** Gives the drag on a sphere for flow from slow up to fast but not yet chaotic. It is a good default for many sand and droplet jobs.

**Inputs:**
- `re`: 1

**Result:** 1.

**Methods:** `schillerNaumannDragCoefficient`, `schillerNaumannDragCoefficientF32`, `schillerNaumannDragCoefficientPropagate`, `schillerNaumannDragCoefficientF32Propagate`, `schillerNaumannDragCoefficientMeasured`, `schillerNaumannDragCoefficientF32Measured`.

### `cliftGauvinDragCoefficient`

**In plain words:** Gives the drag on a sphere over a very wide range of flow speed. Use it when the flow can be fast.

**Inputs:**
- `re`: 1

**Result:** 1.

**Methods:** `cliftGauvinDragCoefficient`, `cliftGauvinDragCoefficientF32`, `cliftGauvinDragCoefficientPropagate`, `cliftGauvinDragCoefficientF32Propagate`, `cliftGauvinDragCoefficientMeasured`, `cliftGauvinDragCoefficientF32Measured`.

### `haiderLevenspielDragCoefficient`

**In plain words:** Gives the drag on a sphere with the sphere form of the Haider and Levenspiel fit.

**Inputs:**
- `re`: 1

**Result:** 1.

**Methods:** `haiderLevenspielDragCoefficient`, `haiderLevenspielDragCoefficientF32`, `haiderLevenspielDragCoefficientPropagate`, `haiderLevenspielDragCoefficientF32Propagate`, `haiderLevenspielDragCoefficientMeasured`, `haiderLevenspielDragCoefficientF32Measured`.

### `morrisonDragCoefficient`

**In plain words:** Gives the drag on a sphere for the widest range of the sphere fits of this library.

**Inputs:**
- `re`: 1

**Result:** 1.

**Methods:** `morrisonDragCoefficient`, `morrisonDragCoefficientF32`, `morrisonDragCoefficientPropagate`, `morrisonDragCoefficientF32Propagate`, `morrisonDragCoefficientMeasured`, `morrisonDragCoefficientF32Measured`.

### `almedeijDragCoefficient`

**In plain words:** Computes the Almedeij dimensionless result (1).

**Inputs:**
- `re`: 1

**Result:** 1.

**Methods:** `almedeijDragCoefficient`, `almedeijDragCoefficientF32`, `almedeijDragCoefficientPropagate`, `almedeijDragCoefficientF32Propagate`, `almedeijDragCoefficientMeasured`, `almedeijDragCoefficientF32Measured`.

### `ceylanDragCoefficient`

**In plain words:** Computes the Ceylan dimensionless result (1).

**Inputs:**
- `re`: 1

**Result:** 1.

**Methods:** `ceylanDragCoefficient`, `ceylanDragCoefficientF32`, `ceylanDragCoefficientPropagate`, `ceylanDragCoefficientF32Propagate`, `ceylanDragCoefficientMeasured`, `ceylanDragCoefficientF32Measured`.

### `chengDragCoefficient`

**In plain words:** Gives the drag on a sphere with a short formula by Cheng. Use it when you want a simple explicit formula.

**Inputs:**
- `re`: 1

**Result:** 1.

**Methods:** `chengDragCoefficient`, `chengDragCoefficientF32`, `chengDragCoefficientPropagate`, `chengDragCoefficientF32Propagate`, `chengDragCoefficientMeasured`, `chengDragCoefficientF32Measured`.

### `khanRichardsonDragCoefficient`

**In plain words:** Gives the drag on a sphere with a short formula by Khan and Richardson.

**Inputs:**
- `re`: 1

**Result:** 1.

**Methods:** `khanRichardsonDragCoefficient`, `khanRichardsonDragCoefficientF32`, `khanRichardsonDragCoefficientPropagate`, `khanRichardsonDragCoefficientF32Propagate`, `khanRichardsonDragCoefficientMeasured`, `khanRichardsonDragCoefficientF32Measured`.

### `swameeOjhaDragCoefficient`

**In plain words:** Gives the drag on a sphere with a short formula by Swamee and Ojha.

**Inputs:**
- `re`: 1

**Result:** 1.

**Methods:** `swameeOjhaDragCoefficient`, `swameeOjhaDragCoefficientF32`, `swameeOjhaDragCoefficientPropagate`, `swameeOjhaDragCoefficientF32Propagate`, `swameeOjhaDragCoefficientMeasured`, `swameeOjhaDragCoefficientF32Measured`.

### `rouseDragCoefficient`

**In plain words:** Gives the drag on a sphere with the simple formula that Rouse proposed.

**Inputs:**
- `re`: 1

**Result:** 1.

**Methods:** `rouseDragCoefficient`, `rouseDragCoefficientF32`, `rouseDragCoefficientPropagate`, `rouseDragCoefficientF32Propagate`, `rouseDragCoefficientMeasured`, `rouseDragCoefficientF32Measured`.

### `engelundHansenDragCoefficient`

**In plain words:** Computes the Engelund hansen dimensionless result (1).

**Inputs:**
- `re`: 1

**Result:** 1.

**Methods:** `engelundHansenDragCoefficient`, `engelundHansenDragCoefficientF32`, `engelundHansenDragCoefficientPropagate`, `engelundHansenDragCoefficientF32Propagate`, `engelundHansenDragCoefficientMeasured`, `engelundHansenDragCoefficientF32Measured`.

### `grafDragCoefficient`

**In plain words:** Computes the Graf dimensionless result (1).

**Inputs:**
- `re`: 1

**Result:** 1.

**Methods:** `grafDragCoefficient`, `grafDragCoefficientF32`, `grafDragCoefficientPropagate`, `grafDragCoefficientF32Propagate`, `grafDragCoefficientMeasured`, `grafDragCoefficientF32Measured`.

### `mikhailovFreireDragCoefficient`

**In plain words:** Computes the Mikhailov freire dimensionless result (1).

**Inputs:**
- `re`: 1

**Result:** 1.

**Methods:** `mikhailovFreireDragCoefficient`, `mikhailovFreireDragCoefficientF32`, `mikhailovFreireDragCoefficientPropagate`, `mikhailovFreireDragCoefficientF32Propagate`, `mikhailovFreireDragCoefficientMeasured`, `mikhailovFreireDragCoefficientF32Measured`.

### `haiderLevenspielShapeDragCoefficient`

**In plain words:** Gives the drag on a grain that is not round, when you know its sphericity.

**Inputs:**
- `re`: 1
- `sphericity`: 1

**Result:** 1.

**Methods:** `haiderLevenspielShapeDragCoefficient`, `haiderLevenspielShapeDragCoefficientF32`, `haiderLevenspielShapeDragCoefficientPropagate`, `haiderLevenspielShapeDragCoefficientF32Propagate`, `haiderLevenspielShapeDragCoefficientMeasured`, `haiderLevenspielShapeDragCoefficientF32Measured`.

### `ganserDragCoefficient`

**In plain words:** Gives the drag on a grain of about equal size in all directions (such as a cube or a rounded stone), when you know its sphericity.

**Inputs:**
- `re`: 1
- `sphericity`: 1

**Result:** 1.

**Methods:** `ganserDragCoefficient`, `ganserDragCoefficientF32`, `ganserDragCoefficientPropagate`, `ganserDragCoefficientF32Propagate`, `ganserDragCoefficientMeasured`, `ganserDragCoefficientF32Measured`.

### `ergunMinimumFluidizationReynolds`

**In plain words:** Tells you at which flow the bed starts to float, when you know the grain shape and the bed voidage.

**Inputs:**
- `ar`: 1
- `voidage`: 1
- `sphericity`: 1

**Result:** 1.

**Methods:** `ergunMinimumFluidizationReynolds`, `ergunMinimumFluidizationReynoldsF32`, `ergunMinimumFluidizationReynoldsPropagate`, `ergunMinimumFluidizationReynoldsF32Propagate`, `ergunMinimumFluidizationReynoldsMeasured`, `ergunMinimumFluidizationReynoldsF32Measured`.

### `wenYuMinimumFluidizationReynolds`

**In plain words:** Tells you at which flow the bed starts to float, with the fit of Wen and Yu. You only need the Archimedes number.

**Inputs:**
- `ar`: 1

**Result:** 1.

**Methods:** `wenYuMinimumFluidizationReynolds`, `wenYuMinimumFluidizationReynoldsF32`, `wenYuMinimumFluidizationReynoldsPropagate`, `wenYuMinimumFluidizationReynoldsF32Propagate`, `wenYuMinimumFluidizationReynoldsMeasured`, `wenYuMinimumFluidizationReynoldsF32Measured`.

### `chitesterMinimumFluidizationReynolds`

**In plain words:** Tells you at which flow the bed starts to float, with the fit of Chitester and others. You only need the Archimedes number.

**Inputs:**
- `ar`: 1

**Result:** 1.

**Methods:** `chitesterMinimumFluidizationReynolds`, `chitesterMinimumFluidizationReynoldsF32`, `chitesterMinimumFluidizationReynoldsPropagate`, `chitesterMinimumFluidizationReynoldsF32Propagate`, `chitesterMinimumFluidizationReynoldsMeasured`, `chitesterMinimumFluidizationReynoldsF32Measured`.

### `graceMinimumFluidizationReynolds`

**In plain words:** Tells you at which flow the bed starts to float, with the fit of Grace. You only need the Archimedes number.

**Inputs:**
- `ar`: 1

**Result:** 1.

**Methods:** `graceMinimumFluidizationReynolds`, `graceMinimumFluidizationReynoldsF32`, `graceMinimumFluidizationReynoldsPropagate`, `graceMinimumFluidizationReynoldsF32Propagate`, `graceMinimumFluidizationReynoldsMeasured`, `graceMinimumFluidizationReynoldsF32Measured`.

### `wenYuVoidageInertial`

**In plain words:** Computes the Wen yu voidage inertial dimensionless result (1).

**Inputs:**
- `sphericity`: 1

**Result:** 1.

**Methods:** `wenYuVoidageInertial`, `wenYuVoidageInertialF32`, `wenYuVoidageInertialPropagate`, `wenYuVoidageInertialF32Propagate`, `wenYuVoidageInertialMeasured`, `wenYuVoidageInertialF32Measured`.

### `wenYuVoidageViscous`

**In plain words:** Computes the Wen yu voidage viscous dimensionless result (1).

**Inputs:**
- `sphericity`: 1

**Result:** 1.

**Methods:** `wenYuVoidageViscous`, `wenYuVoidageViscousF32`, `wenYuVoidageViscousPropagate`, `wenYuVoidageViscousF32Propagate`, `wenYuVoidageViscousMeasured`, `wenYuVoidageViscousF32Measured`.

### `richardsonZakiExponent`

**In plain words:** Gives the exponent that tells how strongly a crowd of particles slows the settling. It also counts the effect of the tube wall.

**Inputs:**
- `re`: 1
- `wallRatio`: 1

**Result:** 1.

**Methods:** `richardsonZakiExponent`, `richardsonZakiExponentF32`, `richardsonZakiExponentPropagate`, `richardsonZakiExponentF32Propagate`, `richardsonZakiExponentMeasured`, `richardsonZakiExponentF32Measured`.

### `garsideAlDibouniExponent`

**In plain words:** Gives the exponent for the slowdown of a crowd of particles, with the method of Garside and Al-Dibouni.

**Inputs:**
- `re`: 1

**Result:** 1.

**Methods:** `garsideAlDibouniExponent`, `garsideAlDibouniExponentF32`, `garsideAlDibouniExponentPropagate`, `garsideAlDibouniExponentF32Propagate`, `garsideAlDibouniExponentMeasured`, `garsideAlDibouniExponentF32Measured`.

### `roweExponent`

**In plain words:** Gives the exponent for the slowdown of a crowd of particles, with the method of Rowe.

**Inputs:**
- `re`: 1

**Result:** 1.

**Methods:** `roweExponent`, `roweExponentF32`, `roweExponentPropagate`, `roweExponentF32Propagate`, `roweExponentMeasured`, `roweExponentF32Measured`.

### `hinderedSettlingVelocity`

**In plain words:** Tells you how fast a particle settles in a crowd, when you know how fast it settles alone.

**Inputs:**
- `vTerminal`: m/s
- `voidage`: 1
- `n`: 1

**Result:** m/s.

**Methods:** `hinderedSettlingVelocity`, `hinderedSettlingVelocityF32`, `hinderedSettlingVelocityPropagate`, `hinderedSettlingVelocityF32Propagate`, `hinderedSettlingVelocityMeasured`, `hinderedSettlingVelocityF32Measured`.

### `expandedBedVoidage`

**In plain words:** Tells you how open a bed of particles becomes when fluid flows up through it at a given speed.

**Inputs:**
- `velocity`: m/s
- `vTerminal`: m/s
- `n`: 1

**Result:** 1.

**Methods:** `expandedBedVoidage`, `expandedBedVoidageF32`, `expandedBedVoidagePropagate`, `expandedBedVoidageF32Propagate`, `expandedBedVoidageMeasured`, `expandedBedVoidageF32Measured`.

### `ergunPressureGradient`

**In plain words:** Tells you how much pressure you lose for each metre of a packed bed. Use it to size a pump or a column.

**Inputs:**
- `diameter`: m
- `voidage`: 1
- `velocity`: m/s
- `rhoFluid`: kg/m^3
- `mu`: Pa s

**Result:** Pa/m.

**Methods:** `ergunPressureGradient`, `ergunPressureGradientF32`, `ergunPressureGradientPropagate`, `ergunPressureGradientF32Propagate`, `ergunPressureGradientMeasured`, `ergunPressureGradientF32Measured`.

### `ktaPressureGradient`

**In plain words:** Tells you the pressure loss for each metre of a packed bed, with the KTA rule. Use it for beds with a voidage in a narrow band.

**Inputs:**
- `diameter`: m
- `voidage`: 1
- `velocity`: m/s
- `rhoFluid`: kg/m^3
- `mu`: Pa s

**Result:** Pa/m.

**Methods:** `ktaPressureGradient`, `ktaPressureGradientF32`, `ktaPressureGradientPropagate`, `ktaPressureGradientF32Propagate`, `ktaPressureGradientMeasured`, `ktaPressureGradientF32Measured`.

### `kozenyCarmanPressureGradient`

**In plain words:** Tells you the pressure loss for each metre of a packed bed when the flow is slow.

**Inputs:**
- `diameter`: m
- `voidage`: 1
- `velocity`: m/s
- `rhoFluid`: kg/m^3
- `mu`: Pa s

**Result:** Pa/m.

**Methods:** `kozenyCarmanPressureGradient`, `kozenyCarmanPressureGradientF32`, `kozenyCarmanPressureGradientPropagate`, `kozenyCarmanPressureGradientF32Propagate`, `kozenyCarmanPressureGradientMeasured`, `kozenyCarmanPressureGradientF32Measured`.

### `ergunSuperficialVelocity`

**In plain words:** Tells you how fast the fluid can flow through a packed bed for a pressure loss that you allow.

**Inputs:**
- `diameter`: m
- `voidage`: 1
- `gradient`: Pa/m
- `rhoFluid`: kg/m^3
- `mu`: Pa s

**Result:** m/s.

**Methods:** `ergunSuperficialVelocity`, `ergunSuperficialVelocityF32`, `ergunSuperficialVelocityPropagate`, `ergunSuperficialVelocityF32Propagate`, `ergunSuperficialVelocityMeasured`, `ergunSuperficialVelocityF32Measured`.

### `stokesRelaxationTime`

**In plain words:** Tells you how long a particle needs to adjust to a new fluid speed. A short time means that it follows the fluid fast.

**Inputs:**
- `diameter`: m
- `rhoParticle`: kg/m^3
- `mu`: Pa s

**Result:** s.

**Methods:** `stokesRelaxationTime`, `stokesRelaxationTimeF32`, `stokesRelaxationTimePropagate`, `stokesRelaxationTimeF32Propagate`, `stokesRelaxationTimeMeasured`, `stokesRelaxationTimeF32Measured`.

### `stokesTransientVelocity`

**In plain words:** Tells you how fast a particle moves some time after it starts to fall or to slow down.

**Inputs:**
- `time`: s
- `tau`: s
- `v0`: m/s
- `vTerminal`: m/s

**Result:** m/s.

**Methods:** `stokesTransientVelocity`, `stokesTransientVelocityF32`, `stokesTransientVelocityPropagate`, `stokesTransientVelocityF32Propagate`, `stokesTransientVelocityMeasured`, `stokesTransientVelocityF32Measured`.

### `stokesTransientDistance`

**In plain words:** Tells you how far a particle has moved some time after it starts to fall or to slow down.

**Inputs:**
- `time`: s
- `tau`: s
- `v0`: m/s
- `vTerminal`: m/s

**Result:** m.

**Methods:** `stokesTransientDistance`, `stokesTransientDistanceF32`, `stokesTransientDistancePropagate`, `stokesTransientDistanceF32Propagate`, `stokesTransientDistanceMeasured`, `stokesTransientDistanceF32Measured`.

### `stokesTerminalVelocity`

**In plain words:** Tells you how fast a small particle falls in a thick fluid. It is the quick closed formula for slow flow.

**Inputs:**
- `diameter`: m
- `rhoParticle`: kg/m^3
- `rhoFluid`: kg/m^3
- `mu`: Pa s
- `g`: m/s^2

**Result:** m/s.

**Methods:** `stokesTerminalVelocity`, `stokesTerminalVelocityF32`, `stokesTerminalVelocityPropagate`, `stokesTerminalVelocityF32Propagate`, `stokesTerminalVelocityMeasured`, `stokesTerminalVelocityF32Measured`.

### `fluidizedBedPressureDrop`

**In plain words:** Computes the pressure drop across a fluidized bed.

**Inputs:**
- `height`: m
- `voidage`: 1
- `rhoParticle`: kg/m^3
- `rhoFluid`: kg/m^3
- `g`: m/s^2

**Result:** 1.

**Methods:** `fluidizedBedPressureDrop`, `fluidizedBedPressureDropF32`, `fluidizedBedPressureDropPropagate`, `fluidizedBedPressureDropF32Propagate`, `fluidizedBedPressureDropMeasured`, `fluidizedBedPressureDropF32Measured`.

### `bedHeightAtVoidage`

**In plain words:** Computes the bed height after expansion.

**Inputs:**
- `height0`: m
- `voidage0`: 1
- `voidage`: 1

**Result:** 1.

**Methods:** `bedHeightAtVoidage`, `bedHeightAtVoidageF32`, `bedHeightAtVoidagePropagate`, `bedHeightAtVoidageF32Propagate`, `bedHeightAtVoidageMeasured`, `bedHeightAtVoidageF32Measured`.

### `richardsonMinimumFluidizationReynolds`

**In plain words:** Computes the Richardson dimensionless minimum fluidization Reynolds number.

**Inputs:**
- `ar`: 1

**Result:** 1.

**Methods:** `richardsonMinimumFluidizationReynolds`, `richardsonMinimumFluidizationReynoldsF32`, `richardsonMinimumFluidizationReynoldsPropagate`, `richardsonMinimumFluidizationReynoldsF32Propagate`, `richardsonMinimumFluidizationReynoldsMeasured`, `richardsonMinimumFluidizationReynoldsF32Measured`.

### `saxenaVogelMinimumFluidizationReynolds`

**In plain words:** Computes the Saxena Vogel dimensionless minimum fluidization Reynolds number.

**Inputs:**
- `ar`: 1

**Result:** 1.

**Methods:** `saxenaVogelMinimumFluidizationReynolds`, `saxenaVogelMinimumFluidizationReynoldsF32`, `saxenaVogelMinimumFluidizationReynoldsPropagate`, `saxenaVogelMinimumFluidizationReynoldsF32Propagate`, `saxenaVogelMinimumFluidizationReynoldsMeasured`, `saxenaVogelMinimumFluidizationReynoldsF32Measured`.

### `babuMinimumFluidizationReynolds`

**In plain words:** Computes the Babu dimensionless minimum fluidization Reynolds number.

**Inputs:**
- `ar`: 1

**Result:** 1.

**Methods:** `babuMinimumFluidizationReynolds`, `babuMinimumFluidizationReynoldsF32`, `babuMinimumFluidizationReynoldsPropagate`, `babuMinimumFluidizationReynoldsF32Propagate`, `babuMinimumFluidizationReynoldsMeasured`, `babuMinimumFluidizationReynoldsF32Measured`.

### `thonglimpMinimumFluidizationReynolds`

**In plain words:** Computes the Thonglimp dimensionless minimum fluidization Reynolds number.

**Inputs:**
- `ar`: 1

**Result:** 1.

**Methods:** `thonglimpMinimumFluidizationReynolds`, `thonglimpMinimumFluidizationReynoldsF32`, `thonglimpMinimumFluidizationReynoldsPropagate`, `thonglimpMinimumFluidizationReynoldsF32Propagate`, `thonglimpMinimumFluidizationReynoldsMeasured`, `thonglimpMinimumFluidizationReynoldsF32Measured`.

### `dragCoefficient`

**In plain words:** Gives the drag coefficient with the law that you choose. Use it when the law is a setting of your program.

**Inputs:**
- `law`: law code
- `sphericity`: 1
- `re`: 1

**Result:** 1.

**Methods:** `dragCoefficient`, `dragCoefficientF32`.

### `settlingVelocity`

**In plain words:** Tells you how fast a particle falls at a steady speed, with the drag law that you choose.

**Inputs:**
- `law`: law code
- `sphericity`: 1
- `diameter`: m
- `rhoParticle`: kg/m^3
- `rhoFluid`: kg/m^3
- `mu`: Pa s
- `g`: m/s^2

**Result:** m/s.

**Methods:** `settlingVelocity`, `settlingVelocityF32`.

### `terminalReynoldsNumber`

**In plain words:** Finds the Reynolds number of a particle that falls at its steady speed. Use it when you pick the drag law yourself.

**Inputs:**
- `drag`: 1
- `ar`: 1
- `reMax`: 1

**Result:** 1.

**Methods:** `terminalReynoldsNumber`, `terminalReynoldsNumberF32`.

### `terminalVelocity`

**In plain words:** Tells you how fast a particle falls at a steady speed in a fluid, with the drag law that you give. Use it for sand in water, dust in air and similar jobs.

**Inputs:**
- `drag`: 1
- `diameter`: m
- `rhoParticle`: kg/m^3
- `rhoFluid`: kg/m^3
- `mu`: Pa s
- `g`: m/s^2
- `reMax`: 1

**Result:** m/s.

**Methods:** `terminalVelocity`, `terminalVelocityF32`.

### `francisWallFactor`

**In plain words:** Computes the Francis wall factor (1).

**Inputs:**
- `wallRatio`: 1

**Result:** 1.

**Methods:** `francisWallFactor`, `francisWallFactorF32`, `francisWallFactorPropagate`, `francisWallFactorF32Propagate`, `francisWallFactorMeasured`, `francisWallFactorF32Measured`.

### `habermanSayreWallFactor`

**In plain words:** Computes the Haberman-Sayre wall factor (1).

**Inputs:**
- `wallRatio`: 1

**Result:** 1.

**Methods:** `habermanSayreWallFactor`, `habermanSayreWallFactorF32`, `habermanSayreWallFactorPropagate`, `habermanSayreWallFactorF32Propagate`, `habermanSayreWallFactorMeasured`, `habermanSayreWallFactorF32Measured`.

### `munroeWallFactor`

**In plain words:** Computes the Munroe wall factor (1).

**Inputs:**
- `wallRatio`: 1

**Result:** 1.

**Methods:** `munroeWallFactor`, `munroeWallFactorF32`, `munroeWallFactorPropagate`, `munroeWallFactorF32Propagate`, `munroeWallFactorMeasured`, `munroeWallFactorF32Measured`.

### `diFeliceWallFactor`

**In plain words:** Computes the Di Felice wall factor (1).

**Inputs:**
- `re`: 1
- `wallRatio`: 1

**Result:** 1.

**Methods:** `diFeliceWallFactor`, `diFeliceWallFactorF32`, `diFeliceWallFactorPropagate`, `diFeliceWallFactorF32Propagate`, `diFeliceWallFactorMeasured`, `diFeliceWallFactorF32Measured`.

### `dimensionlessDiameter`

**In plain words:** Turns a particle diameter into the dimensionless diameter `d*` that settling laws use.

**Inputs:**
- `diameter`: m
- `rhoParticle`: kg/m^3
- `rhoFluid`: kg/m^3
- `mu`: Pa s
- `g`: m/s^2

**Result:** 1.

**Methods:** `dimensionlessDiameter`, `dimensionlessDiameterF32`, `dimensionlessDiameterPropagate`, `dimensionlessDiameterF32Propagate`, `dimensionlessDiameterMeasured`, `dimensionlessDiameterF32Measured`.

### `dimensionlessVelocity`

**In plain words:** Turns a particle speed into the dimensionless velocity `v*` that settling laws use. The sign of the speed does not matter.

**Inputs:**
- `velocity`: m/s
- `rhoParticle`: kg/m^3
- `rhoFluid`: kg/m^3
- `mu`: Pa s
- `g`: m/s^2

**Result:** 1.

**Methods:** `dimensionlessVelocity`, `dimensionlessVelocityF32`, `dimensionlessVelocityPropagate`, `dimensionlessVelocityF32Propagate`, `dimensionlessVelocityMeasured`, `dimensionlessVelocityF32Measured`.

### `stokesNumber`

**In plain words:** Tells you how well a particle follows the flow: the ratio of its stopping time to a flow time.

**Inputs:**
- `velocity`: m/s
- `diameter`: m
- `rhoParticle`: kg/m^3
- `mu`: Pa s
- `length`: m

**Result:** 1.

**Methods:** `stokesNumber`, `stokesNumberF32`, `stokesNumberPropagate`, `stokesNumberF32Propagate`, `stokesNumberMeasured`, `stokesNumberF32Measured`.

### `fergusonChurchDimensionlessVelocity`

**In plain words:** Gives the dimensionless settling velocity of a grain from its dimensionless diameter, with the law of Ferguson and Church.

**Inputs:**
- `dStar`: 1
- `c1`: 1
- `c2`: 1

**Result:** 1.

**Methods:** `fergusonChurchDimensionlessVelocity`, `fergusonChurchDimensionlessVelocityF32`, `fergusonChurchDimensionlessVelocityPropagate`, `fergusonChurchDimensionlessVelocityF32Propagate`, `fergusonChurchDimensionlessVelocityMeasured`, `fergusonChurchDimensionlessVelocityF32Measured`.

### `hadamardRybczynskiFactor`

**In plain words:** Tells how much a drop or bubble with a fluid inside drags less than a solid sphere of the same size.

**Inputs:**
- `viscosityRatio`: 1

**Result:** 1.

**Methods:** `hadamardRybczynskiFactor`, `hadamardRybczynskiFactorF32`, `hadamardRybczynskiFactorPropagate`, `hadamardRybczynskiFactorF32Propagate`, `hadamardRybczynskiFactorMeasured`, `hadamardRybczynskiFactorF32Measured`.

### `hadamardRybczynskiDragCoefficient`

**In plain words:** Gives the drag coefficient of a drop or bubble in slow flow.

**Inputs:**
- `re`: 1
- `viscosityRatio`: 1

**Result:** 1.

**Methods:** `hadamardRybczynskiDragCoefficient`, `hadamardRybczynskiDragCoefficientF32`, `hadamardRybczynskiDragCoefficientPropagate`, `hadamardRybczynskiDragCoefficientF32Propagate`, `hadamardRybczynskiDragCoefficientMeasured`, `hadamardRybczynskiDragCoefficientF32Measured`.

### `hadamardRybczynskiTerminalVelocity`

**In plain words:** Tells you how fast a drop or bubble rises or falls at its steady speed in slow flow.

**Inputs:**
- `diameter`: m
- `rhoParticle`: kg/m^3
- `rhoFluid`: kg/m^3
- `mu`: Pa s
- `muParticle`: Pa s
- `g`: m/s^2

**Result:** m/s.

**Methods:** `hadamardRybczynskiTerminalVelocity`, `hadamardRybczynskiTerminalVelocityF32`, `hadamardRybczynskiTerminalVelocityPropagate`, `hadamardRybczynskiTerminalVelocityF32Propagate`, `hadamardRybczynskiTerminalVelocityMeasured`, `hadamardRybczynskiTerminalVelocityF32Measured`.

### `holzerSommerfeldDragCoefficient`

**In plain words:** Computes the Holzer-Sommerfeld drag coefficient (1).

**Inputs:**
- `re`: 1
- `sphericity`: 1
- `crosswiseSphericity`: 1

**Result:** 1.

**Methods:** `holzerSommerfeldDragCoefficient`, `holzerSommerfeldDragCoefficientF32`, `holzerSommerfeldDragCoefficientPropagate`, `holzerSommerfeldDragCoefficientF32Propagate`, `holzerSommerfeldDragCoefficientMeasured`, `holzerSommerfeldDragCoefficientF32Measured`.

### `tranCongDragCoefficient`

**In plain words:** Computes the Tran-Cong drag coefficient (1).

**Inputs:**
- `re`: 1
- `diameterRatio`: 1
- `circularity`: 1

**Result:** 1.

**Methods:** `tranCongDragCoefficient`, `tranCongDragCoefficientF32`, `tranCongDragCoefficientPropagate`, `tranCongDragCoefficientF32Propagate`, `tranCongDragCoefficientMeasured`, `tranCongDragCoefficientF32Measured`.

### `bassetHistoryForce`

**In plain words:** Computes the Basset history force (N); relative_velocity has n samples.

**Inputs:**
- `relativeVelocity`: m/s
- `dt`: s
- `diameter`: m
- `rhoFluid`: kg/m^3
- `mu`: Pa s

**Result:** N.

**Methods:** `bassetHistoryForce`, `bassetHistoryForceF32`.

### `particleTrajectoryStep`

**In plain words:** Advances state [x, y, vx, vy] by one step with a drag callback; fluid_velocity has 2 values, out has 4.

**Inputs:**
- `drag`: 1
- `state`: m, m, m/s, m/s
- `diameter`: m
- `rhoParticle`: kg/m^3
- `rhoFluid`: kg/m^3
- `mu`: Pa s
- `g`: m/s^2
- `fluidVelocity`: m/s
- `dt`: s

**Result:** m, m, m/s, m/s.

**Methods:** `particleTrajectoryStep`, `particleTrajectoryStepF32`.

### `powerLawParticleReynoldsNumber`

**In plain words:** Computes the power-law particle Reynolds number.

**Inputs:**
- `velocity`: m/s
- `diameter`: m
- `rhoFluid`: kg/m^3
- `consistency`: Pa s^n
- `flowIndex`: 1

**Result:** 1.

**Methods:** `powerLawParticleReynoldsNumber`, `powerLawParticleReynoldsNumberF32`, `powerLawParticleReynoldsNumberPropagate`, `powerLawParticleReynoldsNumberF32Propagate`, `powerLawParticleReynoldsNumberMeasured`, `powerLawParticleReynoldsNumberF32Measured`.

### `powerLawDragCoefficientAmu`

**In plain words:** Computes the power-law drag coefficient (AMU form).

**Inputs:**
- `re`: 1
- `flowIndex`: 1

**Result:** AMU form.

**Methods:** `powerLawDragCoefficientAmu`, `powerLawDragCoefficientAmuF32`, `powerLawDragCoefficientAmuPropagate`, `powerLawDragCoefficientAmuF32Propagate`, `powerLawDragCoefficientAmuMeasured`, `powerLawDragCoefficientAmuF32Measured`.

### `powerLawDragCoefficientKmy`

**In plain words:** Computes the power-law drag coefficient (KMY form).

**Inputs:**
- `re`: 1
- `flowIndex`: 1

**Result:** KMY form.

**Methods:** `powerLawDragCoefficientKmy`, `powerLawDragCoefficientKmyF32`, `powerLawDragCoefficientKmyPropagate`, `powerLawDragCoefficientKmyF32Propagate`, `powerLawDragCoefficientKmyMeasured`, `powerLawDragCoefficientKmyF32Measured`.

### `powerLawTerminalVelocityAmu`

**In plain words:** Computes the power-law terminal velocity (AMU form).

**Inputs:**
- `diameter`: m
- `rhoParticle`: kg/m^3
- `rhoFluid`: kg/m^3
- `consistency`: Pa s^n
- `flowIndex`: 1
- `g`: m/s^2

**Result:** AMU form.

**Methods:** `powerLawTerminalVelocityAmu`, `powerLawTerminalVelocityAmuF32`, `powerLawTerminalVelocityAmuPropagate`, `powerLawTerminalVelocityAmuF32Propagate`, `powerLawTerminalVelocityAmuMeasured`, `powerLawTerminalVelocityAmuF32Measured`.

### `powerLawTerminalVelocityKmy`

**In plain words:** Computes the power-law terminal velocity (KMY form).

**Inputs:**
- `diameter`: m
- `rhoParticle`: kg/m^3
- `rhoFluid`: kg/m^3
- `consistency`: Pa s^n
- `flowIndex`: 1
- `g`: m/s^2

**Result:** KMY form.

**Methods:** `powerLawTerminalVelocityKmy`, `powerLawTerminalVelocityKmyF32`, `powerLawTerminalVelocityKmyPropagate`, `powerLawTerminalVelocityKmyF32Propagate`, `powerLawTerminalVelocityKmyMeasured`, `powerLawTerminalVelocityKmyF32Measured`.

### `gravityYieldNumber`

**In plain words:** Computes the dimensionless gravity yield number.

**Inputs:**
- `yieldStress`: Pa
- `diameter`: m
- `rhoParticle`: kg/m^3
- `rhoFluid`: kg/m^3
- `g`: m/s^2

**Result:** 1.

**Methods:** `gravityYieldNumber`, `gravityYieldNumberF32`, `gravityYieldNumberPropagate`, `gravityYieldNumberF32Propagate`, `gravityYieldNumberMeasured`, `gravityYieldNumberF32Measured`.

### `eotvosNumber`

**In plain words:** Computes the dimensionless Eotvos number.

**Inputs:**
- `diameter`: m
- `rhoParticle`: kg/m^3
- `rhoFluid`: kg/m^3
- `surfaceTension`: N/m
- `g`: m/s^2

**Result:** 1.

**Methods:** `eotvosNumber`, `eotvosNumberF32`, `eotvosNumberPropagate`, `eotvosNumberF32Propagate`, `eotvosNumberMeasured`, `eotvosNumberF32Measured`.

### `mortonNumber`

**In plain words:** Computes the dimensionless Morton number.

**Inputs:**
- `rhoParticle`: kg/m^3
- `rhoFluid`: kg/m^3
- `mu`: Pa s
- `surfaceTension`: N/m
- `g`: m/s^2

**Result:** 1.

**Methods:** `mortonNumber`, `mortonNumberF32`, `mortonNumberPropagate`, `mortonNumberF32Propagate`, `mortonNumberMeasured`, `mortonNumberF32Measured`.

### `mendelsonBubbleVelocity`

**In plain words:** Computes the Mendelson bubble rise velocity.

**Inputs:**
- `diameter`: m
- `rhoFluid`: kg/m^3
- `surfaceTension`: N/m
- `g`: m/s^2

**Result:** 1.

**Methods:** `mendelsonBubbleVelocity`, `mendelsonBubbleVelocityF32`, `mendelsonBubbleVelocityPropagate`, `mendelsonBubbleVelocityF32Propagate`, `mendelsonBubbleVelocityMeasured`, `mendelsonBubbleVelocityF32Measured`.

### `daviesTaylorBubbleVelocity`

**In plain words:** Computes the Davies-Taylor bubble rise velocity.

**Inputs:**
- `curvatureRadius`: m
- `g`: m/s^2

**Result:** 1.

**Methods:** `daviesTaylorBubbleVelocity`, `daviesTaylorBubbleVelocityF32`, `daviesTaylorBubbleVelocityPropagate`, `daviesTaylorBubbleVelocityF32Propagate`, `daviesTaylorBubbleVelocityMeasured`, `daviesTaylorBubbleVelocityF32Measured`.

### `bubbleDragCoefficientTomiyamaClean`

**In plain words:** Computes the Tomiyama bubble drag coefficient, clean liquid.

**Inputs:**
- `re`: 1
- `eotvos`: 1

**Result:** 1.

**Methods:** `bubbleDragCoefficientTomiyamaClean`, `bubbleDragCoefficientTomiyamaCleanF32`, `bubbleDragCoefficientTomiyamaCleanPropagate`, `bubbleDragCoefficientTomiyamaCleanF32Propagate`, `bubbleDragCoefficientTomiyamaCleanMeasured`, `bubbleDragCoefficientTomiyamaCleanF32Measured`.

### `bubbleDragCoefficientTomiyamaContaminated`

**In plain words:** Computes the Tomiyama bubble drag coefficient, contaminated liquid.

**Inputs:**
- `re`: 1
- `eotvos`: 1

**Result:** 1.

**Methods:** `bubbleDragCoefficientTomiyamaContaminated`, `bubbleDragCoefficientTomiyamaContaminatedF32`, `bubbleDragCoefficientTomiyamaContaminatedPropagate`, `bubbleDragCoefficientTomiyamaContaminatedF32Propagate`, `bubbleDragCoefficientTomiyamaContaminatedMeasured`, `bubbleDragCoefficientTomiyamaContaminatedF32Measured`.

### `distortedDragCoefficientIshiiZuber`

**In plain words:** Computes the Ishii-Zuber distorted-bubble drag coefficient.

**Inputs:**
- `eotvos`: 1

**Result:** 1.

**Methods:** `distortedDragCoefficientIshiiZuber`, `distortedDragCoefficientIshiiZuberF32`, `distortedDragCoefficientIshiiZuberPropagate`, `distortedDragCoefficientIshiiZuberF32Propagate`, `distortedDragCoefficientIshiiZuberMeasured`, `distortedDragCoefficientIshiiZuberF32Measured`.

### `graceTerminalVelocity`

**In plain words:** Computes the Grace terminal velocity of a bubble or drop.

**Inputs:**
- `diameter`: m
- `rhoParticle`: kg/m^3
- `rhoFluid`: kg/m^3
- `mu`: Pa s
- `surfaceTension`: N/m
- `g`: m/s^2

**Result:** 1.

**Methods:** `graceTerminalVelocity`, `graceTerminalVelocityF32`, `graceTerminalVelocityPropagate`, `graceTerminalVelocityF32Propagate`, `graceTerminalVelocityMeasured`, `graceTerminalVelocityF32Measured`.

### `randomBedVoidageJeschar`

**In plain words:** Computes the Jeschar random-bed voidage.

**Inputs:**
- `diameterRatio`: 1

**Result:** 1.

**Methods:** `randomBedVoidageJeschar`, `randomBedVoidageJescharF32`, `randomBedVoidageJescharPropagate`, `randomBedVoidageJescharF32Propagate`, `randomBedVoidageJescharMeasured`, `randomBedVoidageJescharF32Measured`.

### `randomBedVoidageDixon`

**In plain words:** Computes the Dixon random-bed voidage.

**Inputs:**
- `diameterRatio`: 1

**Result:** 1.

**Methods:** `randomBedVoidageDixon`, `randomBedVoidageDixonF32`, `randomBedVoidageDixonPropagate`, `randomBedVoidageDixonF32Propagate`, `randomBedVoidageDixonMeasured`, `randomBedVoidageDixonF32Measured`.

### `particleReynoldsNumberRatio`

**In plain words:** The forms for integers and exact ratios.

**Inputs:**
- `velocity`: m/s
- `diameter`: m
- `rhoFluid`: kg/m^3
- `mu`: Pa s

**Result:** 1.

**Methods:** `particleReynoldsNumberRatio`.

### `particleReynoldsNumberI64`

**In plain words:** Returns text.

**Inputs:**
- `velocity`: m/s
- `diameter`: m
- `rhoFluid`: kg/m^3
- `mu`: Pa s

**Result:** 1.

**Methods:** `particleReynoldsNumberI64`.

### `packedBedReynoldsNumberRatio`

**In plain words:** Returns text.

**Inputs:**
- `velocity`: m/s
- `diameter`: m
- `rhoFluid`: kg/m^3
- `mu`: Pa s
- `voidage`: 1

**Result:** 1.

**Methods:** `packedBedReynoldsNumberRatio`.

### `packedBedReynoldsNumberI64`

**In plain words:** Returns text.

**Inputs:**
- `velocity`: m/s
- `diameter`: m
- `rhoFluid`: kg/m^3
- `mu`: Pa s
- `voidage`: 1

**Result:** 1.

**Methods:** `packedBedReynoldsNumberI64`.

### `archimedesNumberRatio`

**In plain words:** Returns text.

**Inputs:**
- `diameter`: m
- `rhoParticle`: kg/m^3
- `rhoFluid`: kg/m^3
- `mu`: Pa s
- `g`: m/s^2

**Result:** 1.

**Methods:** `archimedesNumberRatio`.

### `archimedesNumberI64`

**In plain words:** Returns text.

**Inputs:**
- `diameter`: m
- `rhoParticle`: kg/m^3
- `rhoFluid`: kg/m^3
- `mu`: Pa s
- `g`: m/s^2

**Result:** 1.

**Methods:** `archimedesNumberI64`.

### `stokesDragCoefficientRatio`

**In plain words:** Returns text.

**Inputs:**
- `re`: 1

**Result:** 1.

**Methods:** `stokesDragCoefficientRatio`.

### `stokesDragCoefficientI64`

**In plain words:** Returns text.

**Inputs:**
- `re`: 1

**Result:** 1.

**Methods:** `stokesDragCoefficientI64`.

### `oseenDragCoefficientRatio`

**In plain words:** Returns text.

**Inputs:**
- `re`: 1

**Result:** 1.

**Methods:** `oseenDragCoefficientRatio`.

### `oseenDragCoefficientI64`

**In plain words:** Returns text.

**Inputs:**
- `re`: 1

**Result:** 1.

**Methods:** `oseenDragCoefficientI64`.

### `schillerNaumannDragCoefficientRatio`

**In plain words:** Returns text.

**Inputs:**
- `re`: 1

**Result:** 1.

**Methods:** `schillerNaumannDragCoefficientRatio`.

### `schillerNaumannDragCoefficientI64`

**In plain words:** Returns text.

**Inputs:**
- `re`: 1

**Result:** 1.

**Methods:** `schillerNaumannDragCoefficientI64`.

### `cliftGauvinDragCoefficientRatio`

**In plain words:** Returns text.

**Inputs:**
- `re`: 1

**Result:** 1.

**Methods:** `cliftGauvinDragCoefficientRatio`.

### `cliftGauvinDragCoefficientI64`

**In plain words:** Returns text.

**Inputs:**
- `re`: 1

**Result:** 1.

**Methods:** `cliftGauvinDragCoefficientI64`.

### `haiderLevenspielDragCoefficientRatio`

**In plain words:** Returns text.

**Inputs:**
- `re`: 1

**Result:** 1.

**Methods:** `haiderLevenspielDragCoefficientRatio`.

### `haiderLevenspielDragCoefficientI64`

**In plain words:** Returns text.

**Inputs:**
- `re`: 1

**Result:** 1.

**Methods:** `haiderLevenspielDragCoefficientI64`.

### `morrisonDragCoefficientRatio`

**In plain words:** Returns text.

**Inputs:**
- `re`: 1

**Result:** 1.

**Methods:** `morrisonDragCoefficientRatio`.

### `morrisonDragCoefficientI64`

**In plain words:** Returns text.

**Inputs:**
- `re`: 1

**Result:** 1.

**Methods:** `morrisonDragCoefficientI64`.

### `almedeijDragCoefficientRatio`

**In plain words:** Returns text.

**Inputs:**
- `re`: 1

**Result:** 1.

**Methods:** `almedeijDragCoefficientRatio`.

### `almedeijDragCoefficientI64`

**In plain words:** Returns text.

**Inputs:**
- `re`: 1

**Result:** 1.

**Methods:** `almedeijDragCoefficientI64`.

### `ceylanDragCoefficientRatio`

**In plain words:** Returns text.

**Inputs:**
- `re`: 1

**Result:** 1.

**Methods:** `ceylanDragCoefficientRatio`.

### `ceylanDragCoefficientI64`

**In plain words:** Returns text.

**Inputs:**
- `re`: 1

**Result:** 1.

**Methods:** `ceylanDragCoefficientI64`.

### `chengDragCoefficientRatio`

**In plain words:** Returns text.

**Inputs:**
- `re`: 1

**Result:** 1.

**Methods:** `chengDragCoefficientRatio`.

### `chengDragCoefficientI64`

**In plain words:** Returns text.

**Inputs:**
- `re`: 1

**Result:** 1.

**Methods:** `chengDragCoefficientI64`.

### `khanRichardsonDragCoefficientRatio`

**In plain words:** Returns text.

**Inputs:**
- `re`: 1

**Result:** 1.

**Methods:** `khanRichardsonDragCoefficientRatio`.

### `khanRichardsonDragCoefficientI64`

**In plain words:** Returns text.

**Inputs:**
- `re`: 1

**Result:** 1.

**Methods:** `khanRichardsonDragCoefficientI64`.

### `swameeOjhaDragCoefficientRatio`

**In plain words:** Returns text.

**Inputs:**
- `re`: 1

**Result:** 1.

**Methods:** `swameeOjhaDragCoefficientRatio`.

### `swameeOjhaDragCoefficientI64`

**In plain words:** Returns text.

**Inputs:**
- `re`: 1

**Result:** 1.

**Methods:** `swameeOjhaDragCoefficientI64`.

### `rouseDragCoefficientRatio`

**In plain words:** Returns text.

**Inputs:**
- `re`: 1

**Result:** 1.

**Methods:** `rouseDragCoefficientRatio`.

### `rouseDragCoefficientI64`

**In plain words:** Returns text.

**Inputs:**
- `re`: 1

**Result:** 1.

**Methods:** `rouseDragCoefficientI64`.

### `engelundHansenDragCoefficientRatio`

**In plain words:** Returns text.

**Inputs:**
- `re`: 1

**Result:** 1.

**Methods:** `engelundHansenDragCoefficientRatio`.

### `engelundHansenDragCoefficientI64`

**In plain words:** Returns text.

**Inputs:**
- `re`: 1

**Result:** 1.

**Methods:** `engelundHansenDragCoefficientI64`.

### `grafDragCoefficientRatio`

**In plain words:** Returns text.

**Inputs:**
- `re`: 1

**Result:** 1.

**Methods:** `grafDragCoefficientRatio`.

### `grafDragCoefficientI64`

**In plain words:** Returns text.

**Inputs:**
- `re`: 1

**Result:** 1.

**Methods:** `grafDragCoefficientI64`.

### `mikhailovFreireDragCoefficientRatio`

**In plain words:** Returns text.

**Inputs:**
- `re`: 1

**Result:** 1.

**Methods:** `mikhailovFreireDragCoefficientRatio`.

### `mikhailovFreireDragCoefficientI64`

**In plain words:** Returns text.

**Inputs:**
- `re`: 1

**Result:** 1.

**Methods:** `mikhailovFreireDragCoefficientI64`.

### `haiderLevenspielShapeDragCoefficientRatio`

**In plain words:** Returns text.

**Inputs:**
- `re`: 1
- `sphericity`: 1

**Result:** 1.

**Methods:** `haiderLevenspielShapeDragCoefficientRatio`.

### `haiderLevenspielShapeDragCoefficientI64`

**In plain words:** Returns text.

**Inputs:**
- `re`: 1
- `sphericity`: 1

**Result:** 1.

**Methods:** `haiderLevenspielShapeDragCoefficientI64`.

### `ganserDragCoefficientRatio`

**In plain words:** Returns text.

**Inputs:**
- `re`: 1
- `sphericity`: 1

**Result:** 1.

**Methods:** `ganserDragCoefficientRatio`.

### `ganserDragCoefficientI64`

**In plain words:** Returns text.

**Inputs:**
- `re`: 1
- `sphericity`: 1

**Result:** 1.

**Methods:** `ganserDragCoefficientI64`.

### `ergunMinimumFluidizationReynoldsRatio`

**In plain words:** Returns text.

**Inputs:**
- `ar`: 1
- `voidage`: 1
- `sphericity`: 1

**Result:** 1.

**Methods:** `ergunMinimumFluidizationReynoldsRatio`.

### `ergunMinimumFluidizationReynoldsI64`

**In plain words:** Returns text.

**Inputs:**
- `ar`: 1
- `voidage`: 1
- `sphericity`: 1

**Result:** 1.

**Methods:** `ergunMinimumFluidizationReynoldsI64`.

### `wenYuMinimumFluidizationReynoldsRatio`

**In plain words:** Returns text.

**Inputs:**
- `ar`: 1

**Result:** 1.

**Methods:** `wenYuMinimumFluidizationReynoldsRatio`.

### `wenYuMinimumFluidizationReynoldsI64`

**In plain words:** Returns text.

**Inputs:**
- `ar`: 1

**Result:** 1.

**Methods:** `wenYuMinimumFluidizationReynoldsI64`.

### `chitesterMinimumFluidizationReynoldsRatio`

**In plain words:** Returns text.

**Inputs:**
- `ar`: 1

**Result:** 1.

**Methods:** `chitesterMinimumFluidizationReynoldsRatio`.

### `chitesterMinimumFluidizationReynoldsI64`

**In plain words:** Returns text.

**Inputs:**
- `ar`: 1

**Result:** 1.

**Methods:** `chitesterMinimumFluidizationReynoldsI64`.

### `graceMinimumFluidizationReynoldsRatio`

**In plain words:** Returns text.

**Inputs:**
- `ar`: 1

**Result:** 1.

**Methods:** `graceMinimumFluidizationReynoldsRatio`.

### `graceMinimumFluidizationReynoldsI64`

**In plain words:** Returns text.

**Inputs:**
- `ar`: 1

**Result:** 1.

**Methods:** `graceMinimumFluidizationReynoldsI64`.

### `wenYuVoidageInertialRatio`

**In plain words:** Returns text.

**Inputs:**
- `sphericity`: 1

**Result:** 1.

**Methods:** `wenYuVoidageInertialRatio`.

### `wenYuVoidageInertialI64`

**In plain words:** Returns text.

**Inputs:**
- `sphericity`: 1

**Result:** 1.

**Methods:** `wenYuVoidageInertialI64`.

### `wenYuVoidageViscousRatio`

**In plain words:** Returns text.

**Inputs:**
- `sphericity`: 1

**Result:** 1.

**Methods:** `wenYuVoidageViscousRatio`.

### `wenYuVoidageViscousI64`

**In plain words:** Returns text.

**Inputs:**
- `sphericity`: 1

**Result:** 1.

**Methods:** `wenYuVoidageViscousI64`.

### `richardsonZakiExponentRatio`

**In plain words:** Returns text.

**Inputs:**
- `re`: 1
- `wallRatio`: 1

**Result:** 1.

**Methods:** `richardsonZakiExponentRatio`.

### `richardsonZakiExponentI64`

**In plain words:** Returns text.

**Inputs:**
- `re`: 1
- `wallRatio`: 1

**Result:** 1.

**Methods:** `richardsonZakiExponentI64`.

### `garsideAlDibouniExponentRatio`

**In plain words:** Returns text.

**Inputs:**
- `re`: 1

**Result:** 1.

**Methods:** `garsideAlDibouniExponentRatio`.

### `garsideAlDibouniExponentI64`

**In plain words:** Returns text.

**Inputs:**
- `re`: 1

**Result:** 1.

**Methods:** `garsideAlDibouniExponentI64`.

### `roweExponentRatio`

**In plain words:** Returns text.

**Inputs:**
- `re`: 1

**Result:** 1.

**Methods:** `roweExponentRatio`.

### `roweExponentI64`

**In plain words:** Returns text.

**Inputs:**
- `re`: 1

**Result:** 1.

**Methods:** `roweExponentI64`.

### `hinderedSettlingVelocityRatio`

**In plain words:** Returns text.

**Inputs:**
- `vTerminal`: m/s
- `voidage`: 1
- `n`: 1

**Result:** 1.

**Methods:** `hinderedSettlingVelocityRatio`.

### `hinderedSettlingVelocityI64`

**In plain words:** Returns text.

**Inputs:**
- `vTerminal`: m/s
- `voidage`: 1
- `n`: 1

**Result:** 1.

**Methods:** `hinderedSettlingVelocityI64`.

### `expandedBedVoidageRatio`

**In plain words:** Returns text.

**Inputs:**
- `velocity`: m/s
- `vTerminal`: m/s
- `n`: 1

**Result:** 1.

**Methods:** `expandedBedVoidageRatio`.

### `expandedBedVoidageI64`

**In plain words:** Returns text.

**Inputs:**
- `velocity`: m/s
- `vTerminal`: m/s
- `n`: 1

**Result:** 1.

**Methods:** `expandedBedVoidageI64`.

### `ergunPressureGradientRatio`

**In plain words:** Returns text.

**Inputs:**
- `diameter`: m
- `voidage`: 1
- `velocity`: m/s
- `rhoFluid`: kg/m^3
- `mu`: Pa s

**Result:** 1.

**Methods:** `ergunPressureGradientRatio`.

### `ergunPressureGradientI64`

**In plain words:** Returns text.

**Inputs:**
- `diameter`: m
- `voidage`: 1
- `velocity`: m/s
- `rhoFluid`: kg/m^3
- `mu`: Pa s

**Result:** 1.

**Methods:** `ergunPressureGradientI64`.

### `ktaPressureGradientRatio`

**In plain words:** Returns text.

**Inputs:**
- `diameter`: m
- `voidage`: 1
- `velocity`: m/s
- `rhoFluid`: kg/m^3
- `mu`: Pa s

**Result:** 1.

**Methods:** `ktaPressureGradientRatio`.

### `ktaPressureGradientI64`

**In plain words:** Returns text.

**Inputs:**
- `diameter`: m
- `voidage`: 1
- `velocity`: m/s
- `rhoFluid`: kg/m^3
- `mu`: Pa s

**Result:** 1.

**Methods:** `ktaPressureGradientI64`.

### `kozenyCarmanPressureGradientRatio`

**In plain words:** Returns text.

**Inputs:**
- `diameter`: m
- `voidage`: 1
- `velocity`: m/s
- `rhoFluid`: kg/m^3
- `mu`: Pa s

**Result:** 1.

**Methods:** `kozenyCarmanPressureGradientRatio`.

### `kozenyCarmanPressureGradientI64`

**In plain words:** Returns text.

**Inputs:**
- `diameter`: m
- `voidage`: 1
- `velocity`: m/s
- `rhoFluid`: kg/m^3
- `mu`: Pa s

**Result:** 1.

**Methods:** `kozenyCarmanPressureGradientI64`.

### `ergunSuperficialVelocityRatio`

**In plain words:** Returns text.

**Inputs:**
- `diameter`: m
- `voidage`: 1
- `gradient`: Pa/m
- `rhoFluid`: kg/m^3
- `mu`: Pa s

**Result:** 1.

**Methods:** `ergunSuperficialVelocityRatio`.

### `ergunSuperficialVelocityI64`

**In plain words:** Returns text.

**Inputs:**
- `diameter`: m
- `voidage`: 1
- `gradient`: Pa/m
- `rhoFluid`: kg/m^3
- `mu`: Pa s

**Result:** 1.

**Methods:** `ergunSuperficialVelocityI64`.

### `stokesRelaxationTimeRatio`

**In plain words:** Returns text.

**Inputs:**
- `diameter`: m
- `rhoParticle`: kg/m^3
- `mu`: Pa s

**Result:** 1.

**Methods:** `stokesRelaxationTimeRatio`.

### `stokesRelaxationTimeI64`

**In plain words:** Returns text.

**Inputs:**
- `diameter`: m
- `rhoParticle`: kg/m^3
- `mu`: Pa s

**Result:** 1.

**Methods:** `stokesRelaxationTimeI64`.

### `stokesTransientVelocityRatio`

**In plain words:** Returns text.

**Inputs:**
- `time`: s
- `tau`: s
- `v0`: m/s
- `vTerminal`: m/s

**Result:** 1.

**Methods:** `stokesTransientVelocityRatio`.

### `stokesTransientVelocityI64`

**In plain words:** Returns text.

**Inputs:**
- `time`: s
- `tau`: s
- `v0`: m/s
- `vTerminal`: m/s

**Result:** 1.

**Methods:** `stokesTransientVelocityI64`.

### `stokesTransientDistanceRatio`

**In plain words:** Returns text.

**Inputs:**
- `time`: s
- `tau`: s
- `v0`: m/s
- `vTerminal`: m/s

**Result:** 1.

**Methods:** `stokesTransientDistanceRatio`.

### `stokesTransientDistanceI64`

**In plain words:** Returns text.

**Inputs:**
- `time`: s
- `tau`: s
- `v0`: m/s
- `vTerminal`: m/s

**Result:** 1.

**Methods:** `stokesTransientDistanceI64`.

### `stokesTerminalVelocityRatio`

**In plain words:** Returns text.

**Inputs:**
- `diameter`: m
- `rhoParticle`: kg/m^3
- `rhoFluid`: kg/m^3
- `mu`: Pa s
- `g`: m/s^2

**Result:** 1.

**Methods:** `stokesTerminalVelocityRatio`.

### `stokesTerminalVelocityI64`

**In plain words:** Returns text.

**Inputs:**
- `diameter`: m
- `rhoParticle`: kg/m^3
- `rhoFluid`: kg/m^3
- `mu`: Pa s
- `g`: m/s^2

**Result:** 1.

**Methods:** `stokesTerminalVelocityI64`.

### `fluidizedBedPressureDropRatio`

**In plain words:** Returns text.

**Inputs:**
- `height`: m
- `voidage`: 1
- `rhoParticle`: kg/m^3
- `rhoFluid`: kg/m^3
- `g`: m/s^2

**Result:** 1.

**Methods:** `fluidizedBedPressureDropRatio`.

### `fluidizedBedPressureDropI64`

**In plain words:** Returns text.

**Inputs:**
- `height`: m
- `voidage`: 1
- `rhoParticle`: kg/m^3
- `rhoFluid`: kg/m^3
- `g`: m/s^2

**Result:** 1.

**Methods:** `fluidizedBedPressureDropI64`.

### `bedHeightAtVoidageRatio`

**In plain words:** Returns text.

**Inputs:**
- `height0`: m
- `voidage0`: 1
- `voidage`: 1

**Result:** 1.

**Methods:** `bedHeightAtVoidageRatio`.

### `bedHeightAtVoidageI64`

**In plain words:** Returns text.

**Inputs:**
- `height0`: m
- `voidage0`: 1
- `voidage`: 1

**Result:** 1.

**Methods:** `bedHeightAtVoidageI64`.

### `richardsonMinimumFluidizationReynoldsRatio`

**In plain words:** Returns text.

**Inputs:**
- `ar`: 1

**Result:** 1.

**Methods:** `richardsonMinimumFluidizationReynoldsRatio`.

### `richardsonMinimumFluidizationReynoldsI64`

**In plain words:** Returns text.

**Inputs:**
- `ar`: 1

**Result:** 1.

**Methods:** `richardsonMinimumFluidizationReynoldsI64`.

### `saxenaVogelMinimumFluidizationReynoldsRatio`

**In plain words:** Returns text.

**Inputs:**
- `ar`: 1

**Result:** 1.

**Methods:** `saxenaVogelMinimumFluidizationReynoldsRatio`.

### `saxenaVogelMinimumFluidizationReynoldsI64`

**In plain words:** Returns text.

**Inputs:**
- `ar`: 1

**Result:** 1.

**Methods:** `saxenaVogelMinimumFluidizationReynoldsI64`.

### `babuMinimumFluidizationReynoldsRatio`

**In plain words:** Returns text.

**Inputs:**
- `ar`: 1

**Result:** 1.

**Methods:** `babuMinimumFluidizationReynoldsRatio`.

### `babuMinimumFluidizationReynoldsI64`

**In plain words:** Returns text.

**Inputs:**
- `ar`: 1

**Result:** 1.

**Methods:** `babuMinimumFluidizationReynoldsI64`.

### `thonglimpMinimumFluidizationReynoldsRatio`

**In plain words:** Returns text.

**Inputs:**
- `ar`: 1

**Result:** 1.

**Methods:** `thonglimpMinimumFluidizationReynoldsRatio`.

### `thonglimpMinimumFluidizationReynoldsI64`

**In plain words:** Returns text.

**Inputs:**
- `ar`: 1

**Result:** 1.

**Methods:** `thonglimpMinimumFluidizationReynoldsI64`.

### `francisWallFactorRatio`

**In plain words:** Returns text.

**Inputs:**
- `wallRatio`: 1

**Result:** 1.

**Methods:** `francisWallFactorRatio`.

### `francisWallFactorI64`

**In plain words:** Returns text.

**Inputs:**
- `wallRatio`: 1

**Result:** 1.

**Methods:** `francisWallFactorI64`.

### `habermanSayreWallFactorRatio`

**In plain words:** Returns text.

**Inputs:**
- `wallRatio`: 1

**Result:** 1.

**Methods:** `habermanSayreWallFactorRatio`.

### `habermanSayreWallFactorI64`

**In plain words:** Returns text.

**Inputs:**
- `wallRatio`: 1

**Result:** 1.

**Methods:** `habermanSayreWallFactorI64`.

### `munroeWallFactorRatio`

**In plain words:** Returns text.

**Inputs:**
- `wallRatio`: 1

**Result:** 1.

**Methods:** `munroeWallFactorRatio`.

### `munroeWallFactorI64`

**In plain words:** Returns text.

**Inputs:**
- `wallRatio`: 1

**Result:** 1.

**Methods:** `munroeWallFactorI64`.

### `diFeliceWallFactorRatio`

**In plain words:** Returns text.

**Inputs:**
- `re`: 1
- `wallRatio`: 1

**Result:** 1.

**Methods:** `diFeliceWallFactorRatio`.

### `diFeliceWallFactorI64`

**In plain words:** Returns text.

**Inputs:**
- `re`: 1
- `wallRatio`: 1

**Result:** 1.

**Methods:** `diFeliceWallFactorI64`.

### `dimensionlessDiameterRatio`

**In plain words:** Returns text.

**Inputs:**
- `diameter`: m
- `rhoParticle`: kg/m^3
- `rhoFluid`: kg/m^3
- `mu`: Pa s
- `g`: m/s^2

**Result:** 1.

**Methods:** `dimensionlessDiameterRatio`.

### `dimensionlessDiameterI64`

**In plain words:** Returns text.

**Inputs:**
- `diameter`: m
- `rhoParticle`: kg/m^3
- `rhoFluid`: kg/m^3
- `mu`: Pa s
- `g`: m/s^2

**Result:** 1.

**Methods:** `dimensionlessDiameterI64`.

### `dimensionlessVelocityRatio`

**In plain words:** Returns text.

**Inputs:**
- `velocity`: m/s
- `rhoParticle`: kg/m^3
- `rhoFluid`: kg/m^3
- `mu`: Pa s
- `g`: m/s^2

**Result:** 1.

**Methods:** `dimensionlessVelocityRatio`.

### `dimensionlessVelocityI64`

**In plain words:** Returns text.

**Inputs:**
- `velocity`: m/s
- `rhoParticle`: kg/m^3
- `rhoFluid`: kg/m^3
- `mu`: Pa s
- `g`: m/s^2

**Result:** 1.

**Methods:** `dimensionlessVelocityI64`.

### `stokesNumberRatio`

**In plain words:** Returns text.

**Inputs:**
- `velocity`: m/s
- `diameter`: m
- `rhoParticle`: kg/m^3
- `mu`: Pa s
- `length`: m

**Result:** 1.

**Methods:** `stokesNumberRatio`.

### `stokesNumberI64`

**In plain words:** Returns text.

**Inputs:**
- `velocity`: m/s
- `diameter`: m
- `rhoParticle`: kg/m^3
- `mu`: Pa s
- `length`: m

**Result:** 1.

**Methods:** `stokesNumberI64`.

### `fergusonChurchDimensionlessVelocityRatio`

**In plain words:** Returns text.

**Inputs:**
- `dStar`: 1
- `c1`: 1
- `c2`: 1

**Result:** 1.

**Methods:** `fergusonChurchDimensionlessVelocityRatio`.

### `fergusonChurchDimensionlessVelocityI64`

**In plain words:** Returns text.

**Inputs:**
- `dStar`: 1
- `c1`: 1
- `c2`: 1

**Result:** 1.

**Methods:** `fergusonChurchDimensionlessVelocityI64`.

### `hadamardRybczynskiFactorRatio`

**In plain words:** Returns text.

**Inputs:**
- `viscosityRatio`: 1

**Result:** 1.

**Methods:** `hadamardRybczynskiFactorRatio`.

### `hadamardRybczynskiFactorI64`

**In plain words:** Returns text.

**Inputs:**
- `viscosityRatio`: 1

**Result:** 1.

**Methods:** `hadamardRybczynskiFactorI64`.

### `hadamardRybczynskiDragCoefficientRatio`

**In plain words:** Returns text.

**Inputs:**
- `re`: 1
- `viscosityRatio`: 1

**Result:** 1.

**Methods:** `hadamardRybczynskiDragCoefficientRatio`.

### `hadamardRybczynskiDragCoefficientI64`

**In plain words:** Returns text.

**Inputs:**
- `re`: 1
- `viscosityRatio`: 1

**Result:** 1.

**Methods:** `hadamardRybczynskiDragCoefficientI64`.

### `hadamardRybczynskiTerminalVelocityRatio`

**In plain words:** Returns text.

**Inputs:**
- `diameter`: m
- `rhoParticle`: kg/m^3
- `rhoFluid`: kg/m^3
- `mu`: Pa s
- `muParticle`: Pa s
- `g`: m/s^2

**Result:** 1.

**Methods:** `hadamardRybczynskiTerminalVelocityRatio`.

### `hadamardRybczynskiTerminalVelocityI64`

**In plain words:** Returns text.

**Inputs:**
- `diameter`: m
- `rhoParticle`: kg/m^3
- `rhoFluid`: kg/m^3
- `mu`: Pa s
- `muParticle`: Pa s
- `g`: m/s^2

**Result:** 1.

**Methods:** `hadamardRybczynskiTerminalVelocityI64`.

### `holzerSommerfeldDragCoefficientRatio`

**In plain words:** Returns text.

**Inputs:**
- `re`: 1
- `sphericity`: 1
- `crosswiseSphericity`: 1

**Result:** 1.

**Methods:** `holzerSommerfeldDragCoefficientRatio`.

### `holzerSommerfeldDragCoefficientI64`

**In plain words:** Returns text.

**Inputs:**
- `re`: 1
- `sphericity`: 1
- `crosswiseSphericity`: 1

**Result:** 1.

**Methods:** `holzerSommerfeldDragCoefficientI64`.

### `tranCongDragCoefficientRatio`

**In plain words:** Returns text.

**Inputs:**
- `re`: 1
- `diameterRatio`: 1
- `circularity`: 1

**Result:** 1.

**Methods:** `tranCongDragCoefficientRatio`.

### `tranCongDragCoefficientI64`

**In plain words:** Returns text.

**Inputs:**
- `re`: 1
- `diameterRatio`: 1
- `circularity`: 1

**Result:** 1.

**Methods:** `tranCongDragCoefficientI64`.

### `powerLawParticleReynoldsNumberRatio`

**In plain words:** Returns text.

**Inputs:**
- `velocity`: m/s
- `diameter`: m
- `rhoFluid`: kg/m^3
- `consistency`: Pa s^n
- `flowIndex`: 1

**Result:** 1.

**Methods:** `powerLawParticleReynoldsNumberRatio`.

### `powerLawParticleReynoldsNumberI64`

**In plain words:** Returns text.

**Inputs:**
- `velocity`: m/s
- `diameter`: m
- `rhoFluid`: kg/m^3
- `consistency`: Pa s^n
- `flowIndex`: 1

**Result:** 1.

**Methods:** `powerLawParticleReynoldsNumberI64`.

### `powerLawDragCoefficientAmuRatio`

**In plain words:** Returns text.

**Inputs:**
- `re`: 1
- `flowIndex`: 1

**Result:** 1.

**Methods:** `powerLawDragCoefficientAmuRatio`.

### `powerLawDragCoefficientAmuI64`

**In plain words:** Returns text.

**Inputs:**
- `re`: 1
- `flowIndex`: 1

**Result:** 1.

**Methods:** `powerLawDragCoefficientAmuI64`.

### `powerLawDragCoefficientKmyRatio`

**In plain words:** Returns text.

**Inputs:**
- `re`: 1
- `flowIndex`: 1

**Result:** 1.

**Methods:** `powerLawDragCoefficientKmyRatio`.

### `powerLawDragCoefficientKmyI64`

**In plain words:** Returns text.

**Inputs:**
- `re`: 1
- `flowIndex`: 1

**Result:** 1.

**Methods:** `powerLawDragCoefficientKmyI64`.

### `powerLawTerminalVelocityAmuRatio`

**In plain words:** Returns text.

**Inputs:**
- `diameter`: m
- `rhoParticle`: kg/m^3
- `rhoFluid`: kg/m^3
- `consistency`: Pa s^n
- `flowIndex`: 1
- `g`: m/s^2

**Result:** 1.

**Methods:** `powerLawTerminalVelocityAmuRatio`.

### `powerLawTerminalVelocityAmuI64`

**In plain words:** Returns text.

**Inputs:**
- `diameter`: m
- `rhoParticle`: kg/m^3
- `rhoFluid`: kg/m^3
- `consistency`: Pa s^n
- `flowIndex`: 1
- `g`: m/s^2

**Result:** 1.

**Methods:** `powerLawTerminalVelocityAmuI64`.

### `powerLawTerminalVelocityKmyRatio`

**In plain words:** Returns text.

**Inputs:**
- `diameter`: m
- `rhoParticle`: kg/m^3
- `rhoFluid`: kg/m^3
- `consistency`: Pa s^n
- `flowIndex`: 1
- `g`: m/s^2

**Result:** 1.

**Methods:** `powerLawTerminalVelocityKmyRatio`.

### `powerLawTerminalVelocityKmyI64`

**In plain words:** Returns text.

**Inputs:**
- `diameter`: m
- `rhoParticle`: kg/m^3
- `rhoFluid`: kg/m^3
- `consistency`: Pa s^n
- `flowIndex`: 1
- `g`: m/s^2

**Result:** 1.

**Methods:** `powerLawTerminalVelocityKmyI64`.

### `gravityYieldNumberRatio`

**In plain words:** Returns text.

**Inputs:**
- `yieldStress`: Pa
- `diameter`: m
- `rhoParticle`: kg/m^3
- `rhoFluid`: kg/m^3
- `g`: m/s^2

**Result:** 1.

**Methods:** `gravityYieldNumberRatio`.

### `gravityYieldNumberI64`

**In plain words:** Returns text.

**Inputs:**
- `yieldStress`: Pa
- `diameter`: m
- `rhoParticle`: kg/m^3
- `rhoFluid`: kg/m^3
- `g`: m/s^2

**Result:** 1.

**Methods:** `gravityYieldNumberI64`.

### `eotvosNumberRatio`

**In plain words:** Returns text.

**Inputs:**
- `diameter`: m
- `rhoParticle`: kg/m^3
- `rhoFluid`: kg/m^3
- `surfaceTension`: N/m
- `g`: m/s^2

**Result:** 1.

**Methods:** `eotvosNumberRatio`.

### `eotvosNumberI64`

**In plain words:** Returns text.

**Inputs:**
- `diameter`: m
- `rhoParticle`: kg/m^3
- `rhoFluid`: kg/m^3
- `surfaceTension`: N/m
- `g`: m/s^2

**Result:** 1.

**Methods:** `eotvosNumberI64`.

### `mortonNumberRatio`

**In plain words:** Returns text.

**Inputs:**
- `rhoParticle`: kg/m^3
- `rhoFluid`: kg/m^3
- `mu`: Pa s
- `surfaceTension`: N/m
- `g`: m/s^2

**Result:** 1.

**Methods:** `mortonNumberRatio`.

### `mortonNumberI64`

**In plain words:** Returns text.

**Inputs:**
- `rhoParticle`: kg/m^3
- `rhoFluid`: kg/m^3
- `mu`: Pa s
- `surfaceTension`: N/m
- `g`: m/s^2

**Result:** 1.

**Methods:** `mortonNumberI64`.

### `mendelsonBubbleVelocityRatio`

**In plain words:** Returns text.

**Inputs:**
- `diameter`: m
- `rhoFluid`: kg/m^3
- `surfaceTension`: N/m
- `g`: m/s^2

**Result:** 1.

**Methods:** `mendelsonBubbleVelocityRatio`.

### `mendelsonBubbleVelocityI64`

**In plain words:** Returns text.

**Inputs:**
- `diameter`: m
- `rhoFluid`: kg/m^3
- `surfaceTension`: N/m
- `g`: m/s^2

**Result:** 1.

**Methods:** `mendelsonBubbleVelocityI64`.

### `daviesTaylorBubbleVelocityRatio`

**In plain words:** Returns text.

**Inputs:**
- `curvatureRadius`: m
- `g`: m/s^2

**Result:** 1.

**Methods:** `daviesTaylorBubbleVelocityRatio`.

### `daviesTaylorBubbleVelocityI64`

**In plain words:** Returns text.

**Inputs:**
- `curvatureRadius`: m
- `g`: m/s^2

**Result:** 1.

**Methods:** `daviesTaylorBubbleVelocityI64`.

### `bubbleDragCoefficientTomiyamaCleanRatio`

**In plain words:** Returns text.

**Inputs:**
- `re`: 1
- `eotvos`: 1

**Result:** 1.

**Methods:** `bubbleDragCoefficientTomiyamaCleanRatio`.

### `bubbleDragCoefficientTomiyamaCleanI64`

**In plain words:** Returns text.

**Inputs:**
- `re`: 1
- `eotvos`: 1

**Result:** 1.

**Methods:** `bubbleDragCoefficientTomiyamaCleanI64`.

### `bubbleDragCoefficientTomiyamaContaminatedRatio`

**In plain words:** Returns text.

**Inputs:**
- `re`: 1
- `eotvos`: 1

**Result:** 1.

**Methods:** `bubbleDragCoefficientTomiyamaContaminatedRatio`.

### `bubbleDragCoefficientTomiyamaContaminatedI64`

**In plain words:** Returns text.

**Inputs:**
- `re`: 1
- `eotvos`: 1

**Result:** 1.

**Methods:** `bubbleDragCoefficientTomiyamaContaminatedI64`.

### `distortedDragCoefficientIshiiZuberRatio`

**In plain words:** Returns text.

**Inputs:**
- `eotvos`: 1

**Result:** 1.

**Methods:** `distortedDragCoefficientIshiiZuberRatio`.

### `distortedDragCoefficientIshiiZuberI64`

**In plain words:** Returns text.

**Inputs:**
- `eotvos`: 1

**Result:** 1.

**Methods:** `distortedDragCoefficientIshiiZuberI64`.

### `graceTerminalVelocityRatio`

**In plain words:** Returns text.

**Inputs:**
- `diameter`: m
- `rhoParticle`: kg/m^3
- `rhoFluid`: kg/m^3
- `mu`: Pa s
- `surfaceTension`: N/m
- `g`: m/s^2

**Result:** 1.

**Methods:** `graceTerminalVelocityRatio`.

### `graceTerminalVelocityI64`

**In plain words:** Returns text.

**Inputs:**
- `diameter`: m
- `rhoParticle`: kg/m^3
- `rhoFluid`: kg/m^3
- `mu`: Pa s
- `surfaceTension`: N/m
- `g`: m/s^2

**Result:** 1.

**Methods:** `graceTerminalVelocityI64`.

### `randomBedVoidageJescharRatio`

**In plain words:** Returns text.

**Inputs:**
- `diameterRatio`: 1

**Result:** 1.

**Methods:** `randomBedVoidageJescharRatio`.

### `randomBedVoidageJescharI64`

**In plain words:** Returns text.

**Inputs:**
- `diameterRatio`: 1

**Result:** 1.

**Methods:** `randomBedVoidageJescharI64`.

### `randomBedVoidageDixonRatio`

**In plain words:** Returns text.

**Inputs:**
- `diameterRatio`: 1

**Result:** 1.

**Methods:** `randomBedVoidageDixonRatio`.

### `randomBedVoidageDixonI64`

**In plain words:** Returns text.

**Inputs:**
- `diameterRatio`: 1

**Result:** 1.

**Methods:** `randomBedVoidageDixonI64`.

### `noteText`

**In plain words:** Generated by python3 -I tools/gen_capi_uncertain.py. Do not edit by hand.

**Result:** 1.

**Methods:** `noteText`.

<!-- functions:end -->

## Release notes

Version 0.1.2 adds the PHP package: all functions of the C library with FFI, the `double` and
`float` forms, results with a standard deviation, copied error details and library loading.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-fluid-particles/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-fluid-particles/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
