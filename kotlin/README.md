# Kotlin: ricemath-fluid-particles

**Languages:** [Rust](https://github.com/ricemath/ricemath-fluid-particles/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fluid-particles/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fluid-particles/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-fluid-particles/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-fluid-particles/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-fluid-particles/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-fluid-particles/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-fluid-particles/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-fluid-particles/blob/main/docs/ada.md) | [COBOL](https://github.com/ricemath/ricemath-fluid-particles/blob/main/cobol/README.md) | [Kotlin](https://github.com/ricemath/ricemath-fluid-particles/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-fluid-particles/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-fluid-particles/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-fluid-particles/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-fluid-particles/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-fluid-particles/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-fluid-particles/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-fluid-particles/blob/main/vb/README.md)

This library calculates particle drag, settling speed and pressure loss in packed beds.
The Kotlin package is a thin layer over the Java package. It calls the C library and gives the same
results in `Double` and `Float` precision. It uses named arguments, and it gives each result with
field names. It runs on the desktop and server JVM with Java 22 or later. It does not run on Android.

## Install

Build the Kotlin wrapper from the source folder with `javac` and `kotlinc`:

1. Build the C library: `cargo build --release -p ricemath-fluid-particles-capi`.
2. Compile the Java files: `javac --release 22 -d out/java $(find java/src/main/java -name '*.java')`.
3. Compile the Kotlin files:
   `kotlinc -jvm-target 22 -cp out/java -d out/kotlin $(find kotlin/src/main/kotlin -name '*.kt')`.
4. Run your program with `kotlin-stdlib.jar`, `out/kotlin` and `out/java` in the class path. Enable
   native access, and name the C library on each run:
   `java --enable-native-access=ALL-UNNAMED -Dricemath.fluid-particles.lib=/absolute/path/to/library`.

## Complete example

Save this as `Example.kt`:

```kotlin
import com.ricemath.fluidparticles.kotlin.FluidParticlesException
import com.ricemath.fluidparticles.kotlin.Measured
import com.ricemath.fluidparticles.kotlin.stokesDragCoefficient

/** Run a plain call, a failed call and a call with a measured input. */
fun main() {
    println(stokesDragCoefficient(re = 0.5))
    try {
        stokesDragCoefficient(re = -1.0)
    } catch (error: FluidParticlesException) {
        println("${error.kind()}: ${error.detail().field()}")
    }
    val result = stokesDragCoefficient(re = Measured(0.5, 0.25))
    println("${result.value} +/- ${result.stdDev}, warnings: ${result.warnings}")
}
```

Compile it with `kotlinc -cp out/kotlin:out/java Example.kt -d out/example`, then run class
`ExampleKt` as described above.

Output:

```text
48.0
INVALID_INPUT: re
48.0 +/- 24.0, warnings: [UncertainWarning(kind=near_limit, at=re)]
```

## Errors

A failed call throws `FluidParticlesException`. Read `kind()` for the category (`ErrorKind`),
`position()` for the zero-based C argument position (or -1), and `detail()` for the C error fields:
`code`, `set`, `expected`, `found`, `index`, `expectedValue`, `foundValue`, `field` and `reason`.
The example catches an invalid Reynolds number. The error kinds are `INVALID_INPUT`, `OUT_OF_RANGE`,
`NO_VALUE`, `NO_CONVERGENCE`, `NULL_POINTER`, `PANIC`, `UNKNOWN_ERROR`, `BAD_STD_DEV`,
`BAD_CORRELATION` and `UNAVAILABLE`. A drag function that you give to a solver can throw: the solver
stops, and the same exception comes out of the call.

## Measured inputs

See also the guide [Numbers with an uncertainty](https://github.com/ricemath/ricemath-fluid-particles/blob/main/docs/guide/numbers-with-an-uncertainty.md).

Each calculation function also takes one `Measured(value, stdDev)` for each plain argument, in the
same order. The call gives an `UncertainResult` with these fields: `name`, `value`, `stdDev`,
`gradient`, `warnings` and `reason`. The standard deviation uses the unit of the input.
`Measured.exact(x)` in Java is an input with no uncertainty: in Kotlin use `Measured(x, 0.0)`.
The inputs are independent. For correlated inputs, call the function with the name ending in
`Propagate`, and give `values`, `stdDevs` and a correlation matrix (`null` for independent inputs).

The call writes one `near_limit` line to the Java logger, as the example shows on the error output.
A `warnings` entry is a note. The note `near_limit` says that an input is near the end of the range
of the method, and its `at` field names the input. When `reason` is not null, the output has no
value: `value` and `stdDev` are NaN, and `isAvailable` is false.

## Functions

All functions are top-level functions of the package `com.ricemath.fluidparticles.kotlin`. Use all
`Double` arguments for a `Double` result, or all `Float` arguments for a `Float` result. A drag
function is a lambda: `(Double) -> Double` or `(Float) -> Float`. The `law` input stays an `Int`.
Its codes are 0 Stokes, 1 Oseen, 2 Schiller-Naumann, 3 Clift-Gauvin, 4 Haider-Levenspiel,
5 Morrison, 6 Cheng, 7 Khan-Richardson, 8 Swamee-Ojha, 9 Rouse, 10 Haider-Levenspiel shape and
11 Ganser. Only codes 10 and 11 use `sphericity`; its default is NaN. Use one consistent unit system
for each call. The units below are SI.

Every numeric input must be finite and must meet the limits of its function. An input outside its
domain throws `INVALID_INPUT`. A result too large for its number type throws `NO_VALUE`.

Not in this language: batch_kernel, stokes_drag_coefficient_batch, oseen_drag_coefficient_batch, rouse_drag_coefficient_batch.

These four Rust batch helpers have no C function. Call the scalar function in a loop. The C functions
that the Kotlin package does not have are in the file `kotlin/not-in-this-package.tsv`.

<!-- function-table:begin -->

| Function | Forms | Inputs with units | Result with unit |
|---|---|---|---|
| `version` | `plain` | none | Returns the C library version as a string. It has no inputs. |
| `errorKind` | `plain` | none | Takes an encoded C error code (`int`) and returns `FluidParticlesException.Kind`. |
| `errorKindName` | `plain` | none | Takes an encoded C error code (`int`) and returns its category name as a string. |
| `particleReynoldsNumber` | `Double`, `Float`, `Measured` | `velocity` (m/s), `diameter` (m), `rhoFluid` (kg/m^3), `mu` (Pa s) | The Reynolds number `Re` (no unit). |
| `packedBedReynoldsNumber` | `Double`, `Float`, `Measured` | `velocity` (m/s), `diameter` (m), `rhoFluid` (kg/m^3), `mu` (Pa s), `voidage` (no unit) | The bed Reynolds number `Re'` (no unit). |
| `archimedesNumber` | `Double`, `Float`, `Measured` | `diameter` (m), `rhoParticle` (kg/m^3), `rhoFluid` (kg/m^3), `mu` (Pa s), `g` (m/s^2) | The Archimedes number `Ar` (no unit). |
| `stokesDragCoefficient` | `Double`, `Float`, `Measured` | `re` (no unit) | The drag coefficient `Cd` (no unit). |
| `oseenDragCoefficient` | `Double`, `Float`, `Measured` | `re` (no unit) | The drag coefficient `Cd` (no unit). |
| `schillerNaumannDragCoefficient` | `Double`, `Float`, `Measured` | `re` (no unit) | The drag coefficient `Cd` (no unit). |
| `cliftGauvinDragCoefficient` | `Double`, `Float`, `Measured` | `re` (no unit) | The drag coefficient `Cd` (no unit). |
| `haiderLevenspielDragCoefficient` | `Double`, `Float`, `Measured` | `re` (no unit) | The drag coefficient `Cd` (no unit). |
| `morrisonDragCoefficient` | `Double`, `Float`, `Measured` | `re` (no unit) | The drag coefficient `Cd` (no unit). |
| `almedeijDragCoefficient` | `Double`, `Float`, `Measured` | `re` (no unit) | A single or double precision value with no unit. Invalid inputs, out-of-range inputs and non-finite results raise `FluidParticlesException`. |
| `ceylanDragCoefficient` | `Double`, `Float`, `Measured` | `re` (no unit) | A single or double precision value with no unit. Invalid inputs, out-of-range inputs and non-finite results raise `FluidParticlesException`. |
| `chengDragCoefficient` | `Double`, `Float`, `Measured` | `re` (no unit) | The drag coefficient `Cd` (no unit). |
| `khanRichardsonDragCoefficient` | `Double`, `Float`, `Measured` | `re` (no unit) | The drag coefficient `Cd` (no unit). |
| `swameeOjhaDragCoefficient` | `Double`, `Float`, `Measured` | `re` (no unit) | The drag coefficient `Cd` (no unit). |
| `rouseDragCoefficient` | `Double`, `Float`, `Measured` | `re` (no unit) | The drag coefficient `Cd` (no unit). |
| `engelundHansenDragCoefficient` | `Double`, `Float`, `Measured` | `re` (no unit) | A single or double precision value with no unit. Invalid inputs, out-of-range inputs and non-finite results raise `FluidParticlesException`. |
| `grafDragCoefficient` | `Double`, `Float`, `Measured` | `re` (no unit) | A single or double precision value with no unit. Invalid inputs, out-of-range inputs and non-finite results raise `FluidParticlesException`. |
| `mikhailovFreireDragCoefficient` | `Double`, `Float`, `Measured` | `re` (no unit) | A single or double precision value with no unit. Invalid inputs, out-of-range inputs and non-finite results raise `FluidParticlesException`. |
| `haiderLevenspielShapeDragCoefficient` | `Double`, `Float`, `Measured` | `re` (no unit), `sphericity` (no unit) | The drag coefficient `Cd` (no unit). |
| `ganserDragCoefficient` | `Double`, `Float`, `Measured` | `re` (no unit), `sphericity` (no unit) | The drag coefficient `Cd` (no unit). |
| `ergunMinimumFluidizationReynolds` | `Double`, `Float`, `Measured` | `ar` (no unit), `voidage` (no unit), `sphericity` (no unit) | The Reynolds number at minimum fluidization (no unit). |
| `wenYuMinimumFluidizationReynolds` | `Double`, `Float`, `Measured` | `ar` (no unit) | The Reynolds number at minimum fluidization (no unit). |
| `chitesterMinimumFluidizationReynolds` | `Double`, `Float`, `Measured` | `ar` (no unit) | The Reynolds number at minimum fluidization (no unit). |
| `graceMinimumFluidizationReynolds` | `Double`, `Float`, `Measured` | `ar` (no unit) | The Reynolds number at minimum fluidization (no unit). |
| `wenYuVoidageInertial` | `Double`, `Float`, `Measured` | `sphericity` (no unit) | A single or double precision value with no unit. Invalid inputs, out-of-range inputs and non-finite results raise `FluidParticlesException`. |
| `wenYuVoidageViscous` | `Double`, `Float`, `Measured` | `sphericity` (no unit) | A single or double precision value with no unit. Invalid inputs, out-of-range inputs and non-finite results raise `FluidParticlesException`. |
| `richardsonZakiExponent` | `Double`, `Float`, `Measured` | `re` (no unit), `wallRatio` (no unit) | The exponent `n` (no unit). |
| `garsideAlDibouniExponent` | `Double`, `Float`, `Measured` | `re` (no unit) | The exponent `n` (no unit). |
| `roweExponent` | `Double`, `Float`, `Measured` | `re` (no unit) | The exponent `n` (no unit). |
| `hinderedSettlingVelocity` | `Double`, `Float`, `Measured` | `vTerminal` (m/s), `voidage` (no unit), `n` (no unit) | The hindered speed, in m/s. |
| `expandedBedVoidage` | `Double`, `Float`, `Measured` | `velocity` (m/s), `vTerminal` (m/s), `n` (no unit) | The voidage (no unit). |
| `ergunPressureGradient` | `Double`, `Float`, `Measured` | `diameter` (m), `voidage` (no unit), `velocity` (m/s), `rhoFluid` (kg/m^3), `mu` (Pa s) | The pressure drop for each metre of bed, in Pa/m. |
| `ktaPressureGradient` | `Double`, `Float`, `Measured` | `diameter` (m), `voidage` (no unit), `velocity` (m/s), `rhoFluid` (kg/m^3), `mu` (Pa s) | The pressure drop for each metre of bed, in Pa/m. |
| `kozenyCarmanPressureGradient` | `Double`, `Float`, `Measured` | `diameter` (m), `voidage` (no unit), `velocity` (m/s), `rhoFluid` (kg/m^3), `mu` (Pa s) | The pressure drop for each metre of bed, in Pa/m. |
| `ergunSuperficialVelocity` | `Double`, `Float`, `Measured` | `diameter` (m), `voidage` (no unit), `gradient` (Pa/m), `rhoFluid` (kg/m^3), `mu` (Pa s) | The speed of the fluid if the bed were empty, in m/s. |
| `stokesRelaxationTime` | `Double`, `Float`, `Measured` | `diameter` (m), `rhoParticle` (kg/m^3), `mu` (Pa s) | The relaxation time `tau`, in s. |
| `stokesTransientVelocity` | `Double`, `Float`, `Measured` | `time` (s), `tau` (s), `v0` (m/s), `vTerminal` (m/s) | The speed at `time`, in m/s. |
| `stokesTransientDistance` | `Double`, `Float`, `Measured` | `time` (s), `tau` (s), `v0` (m/s), `vTerminal` (m/s) | The distance moved, in m. |
| `stokesTerminalVelocity` | `Double`, `Float`, `Measured` | `diameter` (m), `rhoParticle` (kg/m^3), `rhoFluid` (kg/m^3), `mu` (Pa s), `g` (m/s^2) | The steady speed, in m/s. |
| `fluidizedBedPressureDrop` | `Double`, `Float`, `Measured` | `height` (m), `voidage` (no unit), `rhoParticle` (kg/m^3), `rhoFluid` (kg/m^3), `g` (m/s^2) | A single or double precision value in Pa. Invalid inputs, out-of-range inputs and non-finite results raise `FluidParticlesException`. |
| `bedHeightAtVoidage` | `Double`, `Float`, `Measured` | `height0` (m), `voidage0` (no unit), `voidage` (no unit) | A single or double precision value in m. Invalid inputs, out-of-range inputs and non-finite results raise `FluidParticlesException`. |
| `richardsonMinimumFluidizationReynolds` | `Double`, `Float`, `Measured` | `ar` (no unit) | A single or double precision value with no unit. Invalid inputs, out-of-range inputs and non-finite results raise `FluidParticlesException`. |
| `saxenaVogelMinimumFluidizationReynolds` | `Double`, `Float`, `Measured` | `ar` (no unit) | A single or double precision value with no unit. Invalid inputs, out-of-range inputs and non-finite results raise `FluidParticlesException`. |
| `babuMinimumFluidizationReynolds` | `Double`, `Float`, `Measured` | `ar` (no unit) | A single or double precision value with no unit. Invalid inputs, out-of-range inputs and non-finite results raise `FluidParticlesException`. |
| `thonglimpMinimumFluidizationReynolds` | `Double`, `Float`, `Measured` | `ar` (no unit) | A single or double precision value with no unit. Invalid inputs, out-of-range inputs and non-finite results raise `FluidParticlesException`. |
| `dragCoefficient` | `Double`, `Float` | `law` (no unit), `sphericity` (no unit), `re` (no unit) | The drag coefficient `Cd` (no unit). |
| `settlingVelocity` | `Double`, `Float` | `law` (no unit), `sphericity` (no unit), `diameter` (m), `rhoParticle` (kg/m^3), `rhoFluid` (kg/m^3), `mu` (Pa s), `g` (m/s^2) | The steady speed, in m/s. |
| `terminalReynoldsNumber` | `Double`, `Float` | `ar` (no unit), `reMax` (no unit), `drag` (no unit) | The Reynolds number at the steady speed (no unit). |
| `terminalVelocity` | `Double`, `Float` | `diameter` (m), `rhoParticle` (kg/m^3), `rhoFluid` (kg/m^3), `mu` (Pa s), `g` (m/s^2), `reMax` (no unit), `drag` (no unit) | The steady speed, in m/s. |
| `francisWallFactor` | `Double`, `Float`, `Measured` | `wallRatio` (no unit) | A single or double precision value with no unit. Invalid inputs, out-of-range inputs and non-finite results raise `FluidParticlesException`. |
| `habermanSayreWallFactor` | `Double`, `Float`, `Measured` | `wallRatio` (no unit) | A single or double precision value with no unit. Invalid inputs, out-of-range inputs and non-finite results raise `FluidParticlesException`. |
| `munroeWallFactor` | `Double`, `Float`, `Measured` | `wallRatio` (no unit) | A single or double precision value with no unit. Invalid inputs, out-of-range inputs and non-finite results raise `FluidParticlesException`. |
| `diFeliceWallFactor` | `Double`, `Float`, `Measured` | `re` (no unit), `wallRatio` (no unit) | A single or double precision value with no unit. Invalid inputs, out-of-range inputs and non-finite results raise `FluidParticlesException`. |
| `dimensionlessDiameter` | `Double`, `Float`, `Measured` | `diameter` (m), `rhoParticle` (kg/m^3), `rhoFluid` (kg/m^3), `mu` (Pa s), `g` (m/s^2) | A single or double precision value with no unit. Invalid inputs, out-of-range inputs and non-finite results raise `FluidParticlesException`. |
| `dimensionlessVelocity` | `Double`, `Float`, `Measured` | `velocity` (m/s), `rhoParticle` (kg/m^3), `rhoFluid` (kg/m^3), `mu` (Pa s), `g` (m/s^2) | A single or double precision value with no unit. Invalid inputs, out-of-range inputs and non-finite results raise `FluidParticlesException`. |
| `stokesNumber` | `Double`, `Float`, `Measured` | `velocity` (m/s), `diameter` (m), `rhoParticle` (kg/m^3), `mu` (Pa s), `length` (m) | A single or double precision value with no unit. Invalid inputs, out-of-range inputs and non-finite results raise `FluidParticlesException`. |
| `fergusonChurchDimensionlessVelocity` | `Double`, `Float`, `Measured` | `dStar` (no unit), `c1` (no unit), `c2` (no unit) | A single or double precision value with no unit. Invalid inputs, out-of-range inputs and non-finite results raise `FluidParticlesException`. |
| `hadamardRybczynskiFactor` | `Double`, `Float`, `Measured` | `viscosityRatio` (no unit) | A single or double precision value with no unit. Invalid inputs, out-of-range inputs and non-finite results raise `FluidParticlesException`. |
| `hadamardRybczynskiDragCoefficient` | `Double`, `Float`, `Measured` | `re` (no unit), `viscosityRatio` (no unit) | A single or double precision value with no unit. Invalid inputs, out-of-range inputs and non-finite results raise `FluidParticlesException`. |
| `hadamardRybczynskiTerminalVelocity` | `Double`, `Float`, `Measured` | `diameter` (m), `rhoParticle` (kg/m^3), `rhoFluid` (kg/m^3), `mu` (Pa s), `muParticle` (Pa s), `g` (m/s^2) | A single or double precision value in m/s. Invalid inputs, out-of-range inputs and non-finite results raise `FluidParticlesException`. |
| `holzerSommerfeldDragCoefficient` | `Double`, `Float`, `Measured` | `re` (no unit), `sphericity` (no unit), `crosswiseSphericity` (no unit) | A single or double precision value with no unit. Invalid inputs, out-of-range inputs and non-finite results raise `FluidParticlesException`. |
| `tranCongDragCoefficient` | `Double`, `Float`, `Measured` | `re` (no unit), `diameterRatio` (no unit), `circularity` (no unit) | A single or double precision value with no unit. Invalid inputs, out-of-range inputs and non-finite results raise `FluidParticlesException`. |
| `powerLawParticleReynoldsNumber` | `Double`, `Float`, `Measured` | `velocity` (m/s), `diameter` (m), `rhoFluid` (kg/m^3), `consistency` (Pa s^flowIndex), `flowIndex` (no unit) | A single or double precision value with no unit. Invalid inputs, out-of-range inputs and non-finite results raise `FluidParticlesException`. |
| `powerLawDragCoefficientAmu` | `Double`, `Float`, `Measured` | `re` (no unit), `flowIndex` (no unit) | A single or double precision value with no unit. Invalid inputs, out-of-range inputs and non-finite results raise `FluidParticlesException`. |
| `powerLawDragCoefficientKmy` | `Double`, `Float`, `Measured` | `re` (no unit), `flowIndex` (no unit) | A single or double precision value with no unit. Invalid inputs, out-of-range inputs and non-finite results raise `FluidParticlesException`. |
| `powerLawTerminalVelocityAmu` | `Double`, `Float`, `Measured` | `diameter` (m), `rhoParticle` (kg/m^3), `rhoFluid` (kg/m^3), `consistency` (Pa s^flowIndex), `flowIndex` (no unit), `g` (m/s^2) | A single or double precision value in m/s. Invalid inputs, out-of-range inputs and non-finite results raise `FluidParticlesException`. |
| `powerLawTerminalVelocityKmy` | `Double`, `Float`, `Measured` | `diameter` (m), `rhoParticle` (kg/m^3), `rhoFluid` (kg/m^3), `consistency` (Pa s^flowIndex), `flowIndex` (no unit), `g` (m/s^2) | A single or double precision value in m/s. Invalid inputs, out-of-range inputs and non-finite results raise `FluidParticlesException`. |
| `gravityYieldNumber` | `Double`, `Float`, `Measured` | `yieldStress` (Pa), `diameter` (m), `rhoParticle` (kg/m^3), `rhoFluid` (kg/m^3), `g` (m/s^2) | A single or double precision value with no unit. Invalid inputs, out-of-range inputs and non-finite results raise `FluidParticlesException`. |
| `eotvosNumber` | `Double`, `Float`, `Measured` | `diameter` (m), `rhoParticle` (kg/m^3), `rhoFluid` (kg/m^3), `surfaceTension` (N/m), `g` (m/s^2) | A single or double precision value with no unit. Invalid inputs, out-of-range inputs and non-finite results raise `FluidParticlesException`. |
| `mortonNumber` | `Double`, `Float`, `Measured` | `rhoParticle` (kg/m^3), `rhoFluid` (kg/m^3), `mu` (Pa s), `surfaceTension` (N/m), `g` (m/s^2) | A single or double precision value with no unit. Invalid inputs, out-of-range inputs and non-finite results raise `FluidParticlesException`. |
| `mendelsonBubbleVelocity` | `Double`, `Float`, `Measured` | `diameter` (m), `rhoFluid` (kg/m^3), `surfaceTension` (N/m), `g` (m/s^2) | A single or double precision value in m/s. Invalid inputs, out-of-range inputs and non-finite results raise `FluidParticlesException`. |
| `daviesTaylorBubbleVelocity` | `Double`, `Float`, `Measured` | `curvatureRadius` (m), `g` (m/s^2) | A single or double precision value in m/s. Invalid inputs, out-of-range inputs and non-finite results raise `FluidParticlesException`. |
| `bubbleDragCoefficientTomiyamaClean` | `Double`, `Float`, `Measured` | `re` (no unit), `eotvos` (no unit) | A single or double precision value with no unit. Invalid inputs, out-of-range inputs and non-finite results raise `FluidParticlesException`. |
| `bubbleDragCoefficientTomiyamaContaminated` | `Double`, `Float`, `Measured` | `re` (no unit), `eotvos` (no unit) | A single or double precision value with no unit. Invalid inputs, out-of-range inputs and non-finite results raise `FluidParticlesException`. |
| `distortedDragCoefficientIshiiZuber` | `Double`, `Float`, `Measured` | `eotvos` (no unit) | A single or double precision value with no unit. Invalid inputs, out-of-range inputs and non-finite results raise `FluidParticlesException`. |
| `graceTerminalVelocity` | `Double`, `Float`, `Measured` | `diameter` (m), `rhoParticle` (kg/m^3), `rhoFluid` (kg/m^3), `mu` (Pa s), `surfaceTension` (N/m), `g` (m/s^2) | A single or double precision value in m/s. Invalid inputs, out-of-range inputs and non-finite results raise `FluidParticlesException`. |
| `randomBedVoidageJeschar` | `Double`, `Float`, `Measured` | `diameterRatio` (no unit) | A single or double precision value with no unit. Invalid inputs, out-of-range inputs and non-finite results raise `FluidParticlesException`. |
| `randomBedVoidageDixon` | `Double`, `Float`, `Measured` | `diameterRatio` (no unit) | A single or double precision value with no unit. Invalid inputs, out-of-range inputs and non-finite results raise `FluidParticlesException`. |
| `bassetHistoryForce` | `Double`, `Float` | none | `bassetHistoryForce(relativeVelocity, dt, diameter, rhoFluid, mu)` returns the history |
| `particleTrajectoryStep` | `Double`, `Float` | none | `particleTrajectoryStep(drag, state, diameter, rhoParticle, rhoFluid, mu, g, fluidVelocity, dt)` |
| `particleReynoldsNumberPropagate` | `DoubleArray` | arrays `values` and `stdDevs` in this order: `velocity` (m/s), `diameter` (m), `rhoFluid` (kg/m^3), `mu` (Pa s) | an `UncertainResult` with the unit of the plain result |
| `packedBedReynoldsNumberPropagate` | `DoubleArray` | arrays `values` and `stdDevs` in this order: `velocity` (m/s), `diameter` (m), `rhoFluid` (kg/m^3), `mu` (Pa s), `voidage` (no unit) | an `UncertainResult` with the unit of the plain result |
| `archimedesNumberPropagate` | `DoubleArray` | arrays `values` and `stdDevs` in this order: `diameter` (m), `rhoParticle` (kg/m^3), `rhoFluid` (kg/m^3), `mu` (Pa s), `g` (m/s^2) | an `UncertainResult` with the unit of the plain result |
| `stokesDragCoefficientPropagate` | `DoubleArray` | arrays `values` and `stdDevs` in this order: `re` (no unit) | an `UncertainResult` with the unit of the plain result |
| `oseenDragCoefficientPropagate` | `DoubleArray` | arrays `values` and `stdDevs` in this order: `re` (no unit) | an `UncertainResult` with the unit of the plain result |
| `schillerNaumannDragCoefficientPropagate` | `DoubleArray` | arrays `values` and `stdDevs` in this order: `re` (no unit) | an `UncertainResult` with the unit of the plain result |
| `cliftGauvinDragCoefficientPropagate` | `DoubleArray` | arrays `values` and `stdDevs` in this order: `re` (no unit) | an `UncertainResult` with the unit of the plain result |
| `haiderLevenspielDragCoefficientPropagate` | `DoubleArray` | arrays `values` and `stdDevs` in this order: `re` (no unit) | an `UncertainResult` with the unit of the plain result |
| `morrisonDragCoefficientPropagate` | `DoubleArray` | arrays `values` and `stdDevs` in this order: `re` (no unit) | an `UncertainResult` with the unit of the plain result |
| `almedeijDragCoefficientPropagate` | `DoubleArray` | arrays `values` and `stdDevs` in this order: `re` (no unit) | an `UncertainResult` with the unit of the plain result |
| `ceylanDragCoefficientPropagate` | `DoubleArray` | arrays `values` and `stdDevs` in this order: `re` (no unit) | an `UncertainResult` with the unit of the plain result |
| `chengDragCoefficientPropagate` | `DoubleArray` | arrays `values` and `stdDevs` in this order: `re` (no unit) | an `UncertainResult` with the unit of the plain result |
| `khanRichardsonDragCoefficientPropagate` | `DoubleArray` | arrays `values` and `stdDevs` in this order: `re` (no unit) | an `UncertainResult` with the unit of the plain result |
| `swameeOjhaDragCoefficientPropagate` | `DoubleArray` | arrays `values` and `stdDevs` in this order: `re` (no unit) | an `UncertainResult` with the unit of the plain result |
| `rouseDragCoefficientPropagate` | `DoubleArray` | arrays `values` and `stdDevs` in this order: `re` (no unit) | an `UncertainResult` with the unit of the plain result |
| `engelundHansenDragCoefficientPropagate` | `DoubleArray` | arrays `values` and `stdDevs` in this order: `re` (no unit) | an `UncertainResult` with the unit of the plain result |
| `grafDragCoefficientPropagate` | `DoubleArray` | arrays `values` and `stdDevs` in this order: `re` (no unit) | an `UncertainResult` with the unit of the plain result |
| `mikhailovFreireDragCoefficientPropagate` | `DoubleArray` | arrays `values` and `stdDevs` in this order: `re` (no unit) | an `UncertainResult` with the unit of the plain result |
| `haiderLevenspielShapeDragCoefficientPropagate` | `DoubleArray` | arrays `values` and `stdDevs` in this order: `re` (no unit), `sphericity` (no unit) | an `UncertainResult` with the unit of the plain result |
| `ganserDragCoefficientPropagate` | `DoubleArray` | arrays `values` and `stdDevs` in this order: `re` (no unit), `sphericity` (no unit) | an `UncertainResult` with the unit of the plain result |
| `ergunMinimumFluidizationReynoldsPropagate` | `DoubleArray` | arrays `values` and `stdDevs` in this order: `ar` (no unit), `voidage` (no unit), `sphericity` (no unit) | an `UncertainResult` with the unit of the plain result |
| `wenYuMinimumFluidizationReynoldsPropagate` | `DoubleArray` | arrays `values` and `stdDevs` in this order: `ar` (no unit) | an `UncertainResult` with the unit of the plain result |
| `chitesterMinimumFluidizationReynoldsPropagate` | `DoubleArray` | arrays `values` and `stdDevs` in this order: `ar` (no unit) | an `UncertainResult` with the unit of the plain result |
| `graceMinimumFluidizationReynoldsPropagate` | `DoubleArray` | arrays `values` and `stdDevs` in this order: `ar` (no unit) | an `UncertainResult` with the unit of the plain result |
| `wenYuVoidageInertialPropagate` | `DoubleArray` | arrays `values` and `stdDevs` in this order: `sphericity` (no unit) | an `UncertainResult` with the unit of the plain result |
| `wenYuVoidageViscousPropagate` | `DoubleArray` | arrays `values` and `stdDevs` in this order: `sphericity` (no unit) | an `UncertainResult` with the unit of the plain result |
| `richardsonZakiExponentPropagate` | `DoubleArray` | arrays `values` and `stdDevs` in this order: `re` (no unit), `wallRatio` (no unit) | an `UncertainResult` with the unit of the plain result |
| `garsideAlDibouniExponentPropagate` | `DoubleArray` | arrays `values` and `stdDevs` in this order: `re` (no unit) | an `UncertainResult` with the unit of the plain result |
| `roweExponentPropagate` | `DoubleArray` | arrays `values` and `stdDevs` in this order: `re` (no unit) | an `UncertainResult` with the unit of the plain result |
| `hinderedSettlingVelocityPropagate` | `DoubleArray` | arrays `values` and `stdDevs` in this order: `vTerminal` (m/s), `voidage` (no unit), `n` (no unit) | an `UncertainResult` with the unit of the plain result |
| `expandedBedVoidagePropagate` | `DoubleArray` | arrays `values` and `stdDevs` in this order: `velocity` (m/s), `vTerminal` (m/s), `n` (no unit) | an `UncertainResult` with the unit of the plain result |
| `ergunPressureGradientPropagate` | `DoubleArray` | arrays `values` and `stdDevs` in this order: `diameter` (m), `voidage` (no unit), `velocity` (m/s), `rhoFluid` (kg/m^3), `mu` (Pa s) | an `UncertainResult` with the unit of the plain result |
| `ktaPressureGradientPropagate` | `DoubleArray` | arrays `values` and `stdDevs` in this order: `diameter` (m), `voidage` (no unit), `velocity` (m/s), `rhoFluid` (kg/m^3), `mu` (Pa s) | an `UncertainResult` with the unit of the plain result |
| `kozenyCarmanPressureGradientPropagate` | `DoubleArray` | arrays `values` and `stdDevs` in this order: `diameter` (m), `voidage` (no unit), `velocity` (m/s), `rhoFluid` (kg/m^3), `mu` (Pa s) | an `UncertainResult` with the unit of the plain result |
| `ergunSuperficialVelocityPropagate` | `DoubleArray` | arrays `values` and `stdDevs` in this order: `diameter` (m), `voidage` (no unit), `gradient` (Pa/m), `rhoFluid` (kg/m^3), `mu` (Pa s) | an `UncertainResult` with the unit of the plain result |
| `stokesRelaxationTimePropagate` | `DoubleArray` | arrays `values` and `stdDevs` in this order: `diameter` (m), `rhoParticle` (kg/m^3), `mu` (Pa s) | an `UncertainResult` with the unit of the plain result |
| `stokesTransientVelocityPropagate` | `DoubleArray` | arrays `values` and `stdDevs` in this order: `time` (s), `tau` (s), `v0` (m/s), `vTerminal` (m/s) | an `UncertainResult` with the unit of the plain result |
| `stokesTransientDistancePropagate` | `DoubleArray` | arrays `values` and `stdDevs` in this order: `time` (s), `tau` (s), `v0` (m/s), `vTerminal` (m/s) | an `UncertainResult` with the unit of the plain result |
| `stokesTerminalVelocityPropagate` | `DoubleArray` | arrays `values` and `stdDevs` in this order: `diameter` (m), `rhoParticle` (kg/m^3), `rhoFluid` (kg/m^3), `mu` (Pa s), `g` (m/s^2) | an `UncertainResult` with the unit of the plain result |
| `fluidizedBedPressureDropPropagate` | `DoubleArray` | arrays `values` and `stdDevs` in this order: `height` (m), `voidage` (no unit), `rhoParticle` (kg/m^3), `rhoFluid` (kg/m^3), `g` (m/s^2) | an `UncertainResult` with the unit of the plain result |
| `bedHeightAtVoidagePropagate` | `DoubleArray` | arrays `values` and `stdDevs` in this order: `height0` (m), `voidage0` (no unit), `voidage` (no unit) | an `UncertainResult` with the unit of the plain result |
| `richardsonMinimumFluidizationReynoldsPropagate` | `DoubleArray` | arrays `values` and `stdDevs` in this order: `ar` (no unit) | an `UncertainResult` with the unit of the plain result |
| `saxenaVogelMinimumFluidizationReynoldsPropagate` | `DoubleArray` | arrays `values` and `stdDevs` in this order: `ar` (no unit) | an `UncertainResult` with the unit of the plain result |
| `babuMinimumFluidizationReynoldsPropagate` | `DoubleArray` | arrays `values` and `stdDevs` in this order: `ar` (no unit) | an `UncertainResult` with the unit of the plain result |
| `thonglimpMinimumFluidizationReynoldsPropagate` | `DoubleArray` | arrays `values` and `stdDevs` in this order: `ar` (no unit) | an `UncertainResult` with the unit of the plain result |
| `francisWallFactorPropagate` | `DoubleArray` | arrays `values` and `stdDevs` in this order: `wallRatio` (no unit) | an `UncertainResult` with the unit of the plain result |
| `habermanSayreWallFactorPropagate` | `DoubleArray` | arrays `values` and `stdDevs` in this order: `wallRatio` (no unit) | an `UncertainResult` with the unit of the plain result |
| `munroeWallFactorPropagate` | `DoubleArray` | arrays `values` and `stdDevs` in this order: `wallRatio` (no unit) | an `UncertainResult` with the unit of the plain result |
| `diFeliceWallFactorPropagate` | `DoubleArray` | arrays `values` and `stdDevs` in this order: `re` (no unit), `wallRatio` (no unit) | an `UncertainResult` with the unit of the plain result |
| `dimensionlessDiameterPropagate` | `DoubleArray` | arrays `values` and `stdDevs` in this order: `diameter` (m), `rhoParticle` (kg/m^3), `rhoFluid` (kg/m^3), `mu` (Pa s), `g` (m/s^2) | an `UncertainResult` with the unit of the plain result |
| `dimensionlessVelocityPropagate` | `DoubleArray` | arrays `values` and `stdDevs` in this order: `velocity` (m/s), `rhoParticle` (kg/m^3), `rhoFluid` (kg/m^3), `mu` (Pa s), `g` (m/s^2) | an `UncertainResult` with the unit of the plain result |
| `stokesNumberPropagate` | `DoubleArray` | arrays `values` and `stdDevs` in this order: `velocity` (m/s), `diameter` (m), `rhoParticle` (kg/m^3), `mu` (Pa s), `length` (m) | an `UncertainResult` with the unit of the plain result |
| `fergusonChurchDimensionlessVelocityPropagate` | `DoubleArray` | arrays `values` and `stdDevs` in this order: `dStar` (no unit), `c1` (no unit), `c2` (no unit) | an `UncertainResult` with the unit of the plain result |
| `hadamardRybczynskiFactorPropagate` | `DoubleArray` | arrays `values` and `stdDevs` in this order: `viscosityRatio` (no unit) | an `UncertainResult` with the unit of the plain result |
| `hadamardRybczynskiDragCoefficientPropagate` | `DoubleArray` | arrays `values` and `stdDevs` in this order: `re` (no unit), `viscosityRatio` (no unit) | an `UncertainResult` with the unit of the plain result |
| `hadamardRybczynskiTerminalVelocityPropagate` | `DoubleArray` | arrays `values` and `stdDevs` in this order: `diameter` (m), `rhoParticle` (kg/m^3), `rhoFluid` (kg/m^3), `mu` (Pa s), `muParticle` (Pa s), `g` (m/s^2) | an `UncertainResult` with the unit of the plain result |
| `holzerSommerfeldDragCoefficientPropagate` | `DoubleArray` | arrays `values` and `stdDevs` in this order: `re` (no unit), `sphericity` (no unit), `crosswiseSphericity` (no unit) | an `UncertainResult` with the unit of the plain result |
| `tranCongDragCoefficientPropagate` | `DoubleArray` | arrays `values` and `stdDevs` in this order: `re` (no unit), `diameterRatio` (no unit), `circularity` (no unit) | an `UncertainResult` with the unit of the plain result |
| `powerLawParticleReynoldsNumberPropagate` | `DoubleArray` | arrays `values` and `stdDevs` in this order: `velocity` (m/s), `diameter` (m), `rhoFluid` (kg/m^3), `consistency` (Pa s^flowIndex), `flowIndex` (no unit) | an `UncertainResult` with the unit of the plain result |
| `powerLawDragCoefficientAmuPropagate` | `DoubleArray` | arrays `values` and `stdDevs` in this order: `re` (no unit), `flowIndex` (no unit) | an `UncertainResult` with the unit of the plain result |
| `powerLawDragCoefficientKmyPropagate` | `DoubleArray` | arrays `values` and `stdDevs` in this order: `re` (no unit), `flowIndex` (no unit) | an `UncertainResult` with the unit of the plain result |
| `powerLawTerminalVelocityAmuPropagate` | `DoubleArray` | arrays `values` and `stdDevs` in this order: `diameter` (m), `rhoParticle` (kg/m^3), `rhoFluid` (kg/m^3), `consistency` (Pa s^flowIndex), `flowIndex` (no unit), `g` (m/s^2) | an `UncertainResult` with the unit of the plain result |
| `powerLawTerminalVelocityKmyPropagate` | `DoubleArray` | arrays `values` and `stdDevs` in this order: `diameter` (m), `rhoParticle` (kg/m^3), `rhoFluid` (kg/m^3), `consistency` (Pa s^flowIndex), `flowIndex` (no unit), `g` (m/s^2) | an `UncertainResult` with the unit of the plain result |
| `gravityYieldNumberPropagate` | `DoubleArray` | arrays `values` and `stdDevs` in this order: `yieldStress` (Pa), `diameter` (m), `rhoParticle` (kg/m^3), `rhoFluid` (kg/m^3), `g` (m/s^2) | an `UncertainResult` with the unit of the plain result |
| `eotvosNumberPropagate` | `DoubleArray` | arrays `values` and `stdDevs` in this order: `diameter` (m), `rhoParticle` (kg/m^3), `rhoFluid` (kg/m^3), `surfaceTension` (N/m), `g` (m/s^2) | an `UncertainResult` with the unit of the plain result |
| `mortonNumberPropagate` | `DoubleArray` | arrays `values` and `stdDevs` in this order: `rhoParticle` (kg/m^3), `rhoFluid` (kg/m^3), `mu` (Pa s), `surfaceTension` (N/m), `g` (m/s^2) | an `UncertainResult` with the unit of the plain result |
| `mendelsonBubbleVelocityPropagate` | `DoubleArray` | arrays `values` and `stdDevs` in this order: `diameter` (m), `rhoFluid` (kg/m^3), `surfaceTension` (N/m), `g` (m/s^2) | an `UncertainResult` with the unit of the plain result |
| `daviesTaylorBubbleVelocityPropagate` | `DoubleArray` | arrays `values` and `stdDevs` in this order: `curvatureRadius` (m), `g` (m/s^2) | an `UncertainResult` with the unit of the plain result |
| `bubbleDragCoefficientTomiyamaCleanPropagate` | `DoubleArray` | arrays `values` and `stdDevs` in this order: `re` (no unit), `eotvos` (no unit) | an `UncertainResult` with the unit of the plain result |
| `bubbleDragCoefficientTomiyamaContaminatedPropagate` | `DoubleArray` | arrays `values` and `stdDevs` in this order: `re` (no unit), `eotvos` (no unit) | an `UncertainResult` with the unit of the plain result |
| `distortedDragCoefficientIshiiZuberPropagate` | `DoubleArray` | arrays `values` and `stdDevs` in this order: `eotvos` (no unit) | an `UncertainResult` with the unit of the plain result |
| `graceTerminalVelocityPropagate` | `DoubleArray` | arrays `values` and `stdDevs` in this order: `diameter` (m), `rhoParticle` (kg/m^3), `rhoFluid` (kg/m^3), `mu` (Pa s), `surfaceTension` (N/m), `g` (m/s^2) | an `UncertainResult` with the unit of the plain result |
| `randomBedVoidageJescharPropagate` | `DoubleArray` | arrays `values` and `stdDevs` in this order: `diameterRatio` (no unit) | an `UncertainResult` with the unit of the plain result |
| `randomBedVoidageDixonPropagate` | `DoubleArray` | arrays `values` and `stdDevs` in this order: `diameterRatio` (no unit) | an `UncertainResult` with the unit of the plain result |
| `batch_kernel` | none | none | not in this package: no C function |
| `stokes_drag_coefficient_batch` | none | none | not in this package: no C function |
| `oseen_drag_coefficient_batch` | none | none | not in this package: no C function |
| `rouse_drag_coefficient_batch` | none | none | not in this package: no C function |

<!-- function-table:end -->

<!-- function-sections:begin -->

### `particleReynoldsNumber`

**In plain words:** Tells you if the flow around a moving particle is smooth or turbulent. You need it before you pick a drag law.

**Inputs:**
- `velocity`: speed of the particle against the fluid, in m/s. It must be finite.
- `diameter`: particle diameter, in m. It must be more than 0.
- `rhoFluid`: fluid density, in kg/m^3. It must be more than 0.
- `mu`: fluid viscosity, in Pa s. It must be more than 0.

**Result:** The Reynolds number `Re` (no unit).

### `packedBedReynoldsNumber`

**In plain words:** Tells you if the flow between the grains of a packed bed is smooth or turbulent. Use it for a bed of particles, not for one particle.

**Inputs:**
- `velocity`: speed of the fluid if the bed were empty, in m/s. It must be finite.
- `diameter`: grain diameter, in m. It must be more than 0.
- `rhoFluid`: fluid density, in kg/m^3. It must be more than 0.
- `mu`: fluid viscosity, in Pa s. It must be more than 0.
- `voidage`: the part of the bed volume that is empty (no unit). It must be more than 0 and less than 1.

**Result:** The bed Reynolds number `Re'` (no unit).

**It fails when:**
- `voidage` is 0 or less, or 1 or more (`InvalidInput`).

### `archimedesNumber`

**In plain words:** Tells you how strongly gravity drives a particle through a fluid, compared with the drag of the fluid. You need it to find the terminal speed.

**Inputs:**
- `diameter`: particle diameter, in m. It must be more than 0.
- `rhoParticle`: particle density, in kg/m^3. It must be more than 0.
- `rhoFluid`: fluid density, in kg/m^3. It must be more than 0.
- `mu`: fluid viscosity, in Pa s. It must be more than 0.
- `g`: gravity, in m/s^2. It must be more than 0.

**Result:** The Archimedes number `Ar` (no unit).

### `stokesDragCoefficient`

**In plain words:** Gives the drag on a sphere when the flow is very slow and smooth. Use it for tiny particles in a thick fluid.

**Inputs:**
- `re`: the particle Reynolds number (no unit). It must be finite, more than 0, and at most 1.

**Result:** The drag coefficient `Cd` (no unit).

**It fails when:**
- `re` is not finite, or is 0 or less (`InvalidInput`).
- `re` is above 1 (`OutOfRange`). The crate does not go outside the range of the method.

### `oseenDragCoefficient`

**In plain words:** Gives the drag on a sphere for slow flow, a little more exact than the Stokes value.

**Inputs:**
- `re`: the particle Reynolds number (no unit). It must be finite, more than 0, and at most 5.

**Result:** The drag coefficient `Cd` (no unit).

**It fails when:**
- `re` is not finite, or is 0 or less (`InvalidInput`).
- `re` is above 5 (`OutOfRange`). The crate does not go outside the range of the method.

### `schillerNaumannDragCoefficient`

**In plain words:** Gives the drag on a sphere for flow from slow up to fast but not yet chaotic. It is a good default for many sand and droplet jobs.

**Inputs:**
- `re`: the particle Reynolds number (no unit). It must be finite, more than 0, and at most 1000.

**Result:** The drag coefficient `Cd` (no unit).

**It fails when:**
- `re` is not finite, or is 0 or less (`InvalidInput`).
- `re` is above 1000 (`OutOfRange`). The crate does not go outside the range of the method.

### `cliftGauvinDragCoefficient`

**In plain words:** Gives the drag on a sphere over a very wide range of flow speed. Use it when the flow can be fast.

**Inputs:**
- `re`: the particle Reynolds number (no unit). It must be finite, more than 0, and at most 3e5.

**Result:** The drag coefficient `Cd` (no unit).

**It fails when:**
- `re` is not finite, or is 0 or less (`InvalidInput`).
- `re` is above 3e5 (`OutOfRange`). The crate does not go outside the range of the method.

### `haiderLevenspielDragCoefficient`

**In plain words:** Gives the drag on a sphere with the sphere form of the Haider and Levenspiel fit.

**Inputs:**
- `re`: the particle Reynolds number (no unit). It must be finite, more than 0, and at most 2.6e5.

**Result:** The drag coefficient `Cd` (no unit).

**It fails when:**
- `re` is not finite, or is 0 or less (`InvalidInput`).
- `re` is above 2.6e5 (`OutOfRange`). The crate does not go outside the range of the method.

### `morrisonDragCoefficient`

**In plain words:** Gives the drag on a sphere for the widest range of the sphere fits of this library.

**Inputs:**
- `re`: the particle Reynolds number (no unit). It must be finite, more than 0, and at most 1e6.

**Result:** The drag coefficient `Cd` (no unit).

**It fails when:**
- `re` is not finite, or is 0 or less (`InvalidInput`).
- `re` is above 1e6 (`OutOfRange`). The crate does not go outside the range of the method.

### `almedeijDragCoefficient`

**In plain words:** Computes the Almedeij dimensionless result (1).

**Inputs:** `re` (no unit).

**Result:** A single or double precision value with no unit. Invalid inputs, out-of-range inputs and non-finite results raise `FluidParticlesException`.

### `ceylanDragCoefficient`

**In plain words:** Computes the Ceylan dimensionless result (1).

**Inputs:** `re` (no unit).

**Result:** A single or double precision value with no unit. Invalid inputs, out-of-range inputs and non-finite results raise `FluidParticlesException`.

### `chengDragCoefficient`

**In plain words:** Gives the drag on a sphere with a short formula by Cheng. Use it when you want a simple explicit formula.

**Inputs:**
- `re`: the particle Reynolds number (no unit). It must be finite, more than 0, and at most 2e5.

**Result:** The drag coefficient `Cd` (no unit).

**It fails when:**
- `re` is not finite, or is 0 or less (`InvalidInput`).
- `re` is above 2e5 (`OutOfRange`). The crate does not go outside the range of the method.

### `khanRichardsonDragCoefficient`

**In plain words:** Gives the drag on a sphere with a short formula by Khan and Richardson.

**Inputs:**
- `re`: the particle Reynolds number (no unit). It must be finite, more than 0, and at most 1e5.

**Result:** The drag coefficient `Cd` (no unit).

**It fails when:**
- `re` is not finite, or is 0 or less (`InvalidInput`).
- `re` is above 1e5 (`OutOfRange`). The crate does not go outside the range of the method.

### `swameeOjhaDragCoefficient`

**In plain words:** Gives the drag on a sphere with a short formula by Swamee and Ojha.

**Inputs:**
- `re`: the particle Reynolds number (no unit). It must be finite, more than 0, and at most 1.5e5.

**Result:** The drag coefficient `Cd` (no unit).

**It fails when:**
- `re` is not finite, or is 0 or less (`InvalidInput`).
- `re` is above 1.5e5 (`OutOfRange`). The crate does not go outside the range of the method.

### `rouseDragCoefficient`

**In plain words:** Gives the drag on a sphere with the simple formula that Rouse proposed.

**Inputs:**
- `re`: the particle Reynolds number (no unit). It must be finite, more than 0, and at most 2e5.

**Result:** The drag coefficient `Cd` (no unit).

**It fails when:**
- `re` is not finite, or is 0 or less (`InvalidInput`).
- `re` is above 2e5 (`OutOfRange`). The crate does not go outside the range of the method.

### `engelundHansenDragCoefficient`

**In plain words:** Computes the Engelund hansen dimensionless result (1).

**Inputs:** `re` (no unit).

**Result:** A single or double precision value with no unit. Invalid inputs, out-of-range inputs and non-finite results raise `FluidParticlesException`.

### `grafDragCoefficient`

**In plain words:** Computes the Graf dimensionless result (1).

**Inputs:** `re` (no unit).

**Result:** A single or double precision value with no unit. Invalid inputs, out-of-range inputs and non-finite results raise `FluidParticlesException`.

### `mikhailovFreireDragCoefficient`

**In plain words:** Computes the Mikhailov freire dimensionless result (1).

**Inputs:** `re` (no unit).

**Result:** A single or double precision value with no unit. Invalid inputs, out-of-range inputs and non-finite results raise `FluidParticlesException`.

### `haiderLevenspielShapeDragCoefficient`

**In plain words:** Gives the drag on a grain that is not round, when you know its sphericity.

**Inputs:**
- `re`: the particle Reynolds number (no unit). It must be finite, more than 0, and at most 2.6e5.
- `sphericity`: how close the particle is to a sphere (no unit). 1 is a sphere. It must be at least 0.026 and at most 1.

**Result:** The drag coefficient `Cd` (no unit).

**It fails when:**
- `re` or `sphericity` is not finite, or is 0 or less, or `sphericity` is above 1 (`InvalidInput`).
- `re` is above 2.6e5 (`OutOfRange`).
- `sphericity` is below 0.026 (`OutOfRange`).

### `ganserDragCoefficient`

**In plain words:** Gives the drag on a grain of about equal size in all directions (such as a cube or a rounded stone), when you know its sphericity.

**Inputs:**
- `re`: the particle Reynolds number (no unit). It must be finite, more than 0, and at most 1e5.
- `sphericity`: how close the particle is to a sphere (no unit). 1 is a sphere. It must be at least 0.1 and at most 1.

**Result:** The drag coefficient `Cd` (no unit).

**It fails when:**
- `re` or `sphericity` is not finite, or is 0 or less, or `sphericity` is above 1 (`InvalidInput`).
- `re` is above 1e5 (`OutOfRange`).
- `sphericity` is below 0.1 (`OutOfRange`).

### `ergunMinimumFluidizationReynolds`

**In plain words:** Tells you at which flow the bed starts to float, when you know the grain shape and the bed voidage.

**Inputs:**
- `ar`: the Archimedes number (no unit). It must be finite and 0 or more.
- `voidage`: the empty part of the bed at that point (no unit). It must be more than 0 and less than 1.
- `sphericity`: how close the grain is to a sphere (no unit). It must be more than 0 and at most 1.

**Result:** The Reynolds number at minimum fluidization (no unit).

**It fails when:**
- An input is not finite or is out of its limits (`InvalidInput`).

### `wenYuMinimumFluidizationReynolds`

**In plain words:** Tells you at which flow the bed starts to float, with the fit of Wen and Yu. You only need the Archimedes number.

**Inputs:**
- `ar`: the Archimedes number (no unit). It must be finite and 0 or more.

**Result:** The Reynolds number at minimum fluidization (no unit).

**It fails when:**
- `ar` is not finite or is negative (`InvalidInput`).

### `chitesterMinimumFluidizationReynolds`

**In plain words:** Tells you at which flow the bed starts to float, with the fit of Chitester and others. You only need the Archimedes number.

**Inputs:**
- `ar`: the Archimedes number (no unit). It must be finite and 0 or more.

**Result:** The Reynolds number at minimum fluidization (no unit).

**It fails when:**
- `ar` is not finite or is negative (`InvalidInput`).

### `graceMinimumFluidizationReynolds`

**In plain words:** Tells you at which flow the bed starts to float, with the fit of Grace. You only need the Archimedes number.

**Inputs:**
- `ar`: the Archimedes number (no unit). It must be finite and 0 or more.

**Result:** The Reynolds number at minimum fluidization (no unit).

**It fails when:**
- `ar` is not finite or is negative (`InvalidInput`).

### `wenYuVoidageInertial`

**In plain words:** Computes the Wen yu voidage inertial dimensionless result (1).

**Inputs:** `sphericity` (no unit).

**Result:** A single or double precision value with no unit. Invalid inputs, out-of-range inputs and non-finite results raise `FluidParticlesException`.

### `wenYuVoidageViscous`

**In plain words:** Computes the Wen yu voidage viscous dimensionless result (1).

**Inputs:** `sphericity` (no unit).

**Result:** A single or double precision value with no unit. Invalid inputs, out-of-range inputs and non-finite results raise `FluidParticlesException`.

### `richardsonZakiExponent`

**In plain words:** Gives the exponent that tells how strongly a crowd of particles slows the settling. It also counts the effect of the tube wall.

**Inputs:**
- `re`: the particle Reynolds number (no unit). It must be finite and 0 or more.
- `wallRatio`: particle diameter divided by tube diameter (no unit). It must be 0 or more and less than 1.

**Result:** The exponent `n` (no unit).

**It fails when:**
- `re` or `wallRatio` is not finite or is out of its limits (`InvalidInput`).

### `garsideAlDibouniExponent`

**In plain words:** Gives the exponent for the slowdown of a crowd of particles, with the method of Garside and Al-Dibouni.

**Inputs:**
- `re`: the particle Reynolds number (no unit). It must be finite and 0 or more.

**Result:** The exponent `n` (no unit).

**It fails when:**
- `re` is not finite or is negative (`InvalidInput`).

### `roweExponent`

**In plain words:** Gives the exponent for the slowdown of a crowd of particles, with the method of Rowe.

**Inputs:**
- `re`: the particle Reynolds number (no unit). It must be finite and 0 or more.

**Result:** The exponent `n` (no unit).

**It fails when:**
- `re` is not finite or is negative (`InvalidInput`).

### `hinderedSettlingVelocity`

**In plain words:** Tells you how fast a particle settles in a crowd, when you know how fast it settles alone.

**Inputs:**
- `vTerminal`: the speed of one particle alone, in m/s. It must be finite.
- `voidage`: the part of the volume that is fluid (no unit). It must be more than 0 and at most 1.
- `n`: the exponent from one of the exponent functions (no unit). It must be 0 or more.

**Result:** The hindered speed, in m/s.

**It fails when:**
- An input is not finite or is out of its limits (`InvalidInput`).

### `expandedBedVoidage`

**In plain words:** Tells you how open a bed of particles becomes when fluid flows up through it at a given speed.

**Inputs:**
- `velocity`: the upward fluid speed, in m/s. It must be finite and 0 or more.
- `vTerminal`: the speed of one particle alone, in m/s. It must be more than 0.
- `n`: the exponent (no unit). It must be more than 0.

**Result:** The voidage (no unit).

**It fails when:**
- An input is not finite or is out of its limits (`InvalidInput`).
- `velocity` is above `vTerminal` (`NoValue`).

### `ergunPressureGradient`

**In plain words:** Tells you how much pressure you lose for each metre of a packed bed. Use it to size a pump or a column.

**Inputs:**
- `diameter`: grain diameter, in m. It must be more than 0.
- `voidage`: the part of the bed volume that is empty (no unit). It must be more than 0 and less than 1.
- `velocity`: speed of the fluid if the bed were empty, in m/s. It must be 0 or more.
- `rhoFluid`: fluid density, in kg/m^3. It must be more than 0.
- `mu`: fluid viscosity, in Pa s. It must be more than 0.

**Result:** The pressure drop for each metre of bed, in Pa/m.

**It fails when:**
- An input is not finite or is out of its limits (`InvalidInput`).

### `ktaPressureGradient`

**In plain words:** Tells you the pressure loss for each metre of a packed bed, with the KTA rule. Use it for beds with a voidage in a narrow band.

**Inputs:**
- `diameter`: grain diameter, in m. It must be more than 0.
- `voidage`: the part of the bed volume that is empty (no unit). It must be more than 0 and less than 1.
- `velocity`: speed of the fluid if the bed were empty, in m/s. It must be 0 or more.
- `rhoFluid`: fluid density, in kg/m^3. It must be more than 0.
- `mu`: fluid viscosity, in Pa s. It must be more than 0.

**Result:** The pressure drop for each metre of bed, in Pa/m.

**It fails when:**
- An input is not finite or is out of its limits (`InvalidInput`).
- `voidage` is below 0.36 or above 0.42 (`OutOfRange`).
- The bed Reynolds number is outside 1 to 1e5 (`OutOfRange`, named `velocity`).

### `kozenyCarmanPressureGradient`

**In plain words:** Tells you the pressure loss for each metre of a packed bed when the flow is slow.

**Inputs:**
- `diameter`: grain diameter, in m. It must be more than 0.
- `voidage`: the part of the bed volume that is empty (no unit). It must be more than 0 and less than 1.
- `velocity`: speed of the fluid if the bed were empty, in m/s. It must be 0 or more.
- `rhoFluid`: fluid density, in kg/m^3. It must be more than 0.
- `mu`: fluid viscosity, in Pa s. It must be more than 0.

**Result:** The pressure drop for each metre of bed, in Pa/m.

**It fails when:**
- An input is not finite or is out of its limits (`InvalidInput`).
- The bed Reynolds number is above 10 (`OutOfRange`, named `velocity`).

### `ergunSuperficialVelocity`

**In plain words:** Tells you how fast the fluid can flow through a packed bed for a pressure loss that you allow.

**Inputs:**
- `diameter`: grain diameter, in m. It must be more than 0.
- `voidage`: the part of the bed volume that is empty (no unit). It must be more than 0 and less than 1.
- `gradient`: the allowed pressure drop for each metre, in Pa/m. It must be 0 or more.
- `rhoFluid`: fluid density, in kg/m^3. It must be more than 0.
- `mu`: fluid viscosity, in Pa s. It must be more than 0.

**Result:** The speed of the fluid if the bed were empty, in m/s.

**It fails when:**
- An input is not finite or is out of its limits (`InvalidInput`).

### `stokesRelaxationTime`

**In plain words:** Tells you how long a particle needs to adjust to a new fluid speed. A short time means that it follows the fluid fast.

**Inputs:**
- `diameter`: particle diameter, in m. It must be more than 0.
- `rhoParticle`: particle density, in kg/m^3. It must be more than 0.
- `mu`: fluid viscosity, in Pa s. It must be more than 0.

**Result:** The relaxation time `tau`, in s.

### `stokesTransientVelocity`

**In plain words:** Tells you how fast a particle moves some time after it starts to fall or to slow down.

**Inputs:**
- `time`: time since the start, in s. It must be 0 or more.
- `tau`: the relaxation time, in s. It must be more than 0.
- `v0`: the speed at the start, in m/s. It must be finite.
- `vTerminal`: the steady speed, in m/s. It must be finite.

**Result:** The speed at `time`, in m/s.

**It fails when:**
- An input is not finite, `time` is negative, or `tau` is 0 or less (`InvalidInput`).

### `stokesTransientDistance`

**In plain words:** Tells you how far a particle has moved some time after it starts to fall or to slow down.

**Inputs:**
- `time`: time since the start, in s. It must be 0 or more.
- `tau`: the relaxation time, in s. It must be more than 0.
- `v0`: the speed at the start, in m/s. It must be finite.
- `vTerminal`: the steady speed, in m/s. It must be finite.

**Result:** The distance moved, in m.

**It fails when:**
- An input is not finite, `time` is negative, or `tau` is 0 or less (`InvalidInput`).

### `stokesTerminalVelocity`

**In plain words:** Tells you how fast a small particle falls in a thick fluid. It is the quick closed formula for slow flow.

**Inputs:**
- `diameter`: particle diameter, in m. It must be more than 0.
- `rhoParticle`: particle density, in kg/m^3. It must be more than 0.
- `rhoFluid`: fluid density, in kg/m^3. It must be more than 0.
- `mu`: fluid viscosity, in Pa s. It must be more than 0.
- `g`: gravity, in m/s^2. It must be more than 0.

**Result:** The steady speed, in m/s.

**It fails when:**
- The particle Reynolds number of the answer is above 1 (`OutOfRange`, named `diameter`).

### `fluidizedBedPressureDrop`

**In plain words:** Computes the pressure drop across a fluidized bed.

**Inputs:** `height` (m), `voidage` (no unit), `rhoParticle` (kg/m^3), `rhoFluid` (kg/m^3), `g` (m/s^2).

**Result:** A single or double precision value in Pa. Invalid inputs, out-of-range inputs and non-finite results raise `FluidParticlesException`.

### `bedHeightAtVoidage`

**In plain words:** Computes the bed height after expansion.

**Inputs:** `height0` (m), `voidage0` (no unit), `voidage` (no unit).

**Result:** A single or double precision value in m. Invalid inputs, out-of-range inputs and non-finite results raise `FluidParticlesException`.

### `richardsonMinimumFluidizationReynolds`

**In plain words:** Computes the Richardson dimensionless minimum fluidization Reynolds number.

**Inputs:** `ar` (no unit).

**Result:** A single or double precision value with no unit. Invalid inputs, out-of-range inputs and non-finite results raise `FluidParticlesException`.

### `saxenaVogelMinimumFluidizationReynolds`

**In plain words:** Computes the Saxena Vogel dimensionless minimum fluidization Reynolds number.

**Inputs:** `ar` (no unit).

**Result:** A single or double precision value with no unit. Invalid inputs, out-of-range inputs and non-finite results raise `FluidParticlesException`.

### `babuMinimumFluidizationReynolds`

**In plain words:** Computes the Babu dimensionless minimum fluidization Reynolds number.

**Inputs:** `ar` (no unit).

**Result:** A single or double precision value with no unit. Invalid inputs, out-of-range inputs and non-finite results raise `FluidParticlesException`.

### `thonglimpMinimumFluidizationReynolds`

**In plain words:** Computes the Thonglimp dimensionless minimum fluidization Reynolds number.

**Inputs:** `ar` (no unit).

**Result:** A single or double precision value with no unit. Invalid inputs, out-of-range inputs and non-finite results raise `FluidParticlesException`.

### `dragCoefficient`

**In plain words:** Gives the drag coefficient with the law that you choose. Use it when the law is a setting of your program.

**Inputs:**
- `law`: a drag law code from 0 to 11 (no unit).
- `sphericity`: particle sphericity (no unit), in (0, 1] for codes 10 and 11. Other codes ignore it.
- `re`: the particle Reynolds number (no unit). It must be more than 0 and in the range of the law.

**Result:** The drag coefficient `Cd` (no unit).

**It fails when:**
- An input is not valid for the law (`InvalidInput`).
- An input is outside the range of the law (`OutOfRange`).

### `settlingVelocity`

**In plain words:** Tells you how fast a particle falls at a steady speed, with the drag law that you choose.

**Inputs:**
- `law`: a drag law code from 0 to 11 (no unit).
- `sphericity`: particle sphericity (no unit), in (0, 1] for codes 10 and 11. Other codes ignore it.
- `diameter`: particle diameter, in m. It must be more than 0.
- `rhoParticle`: particle density, in kg/m^3. It must be more than 0.
- `rhoFluid`: fluid density, in kg/m^3. It must be more than 0.
- `mu`: fluid viscosity, in Pa s. It must be more than 0.
- `g`: gravity, in m/s^2. It must be more than 0.

**Result:** The steady speed, in m/s.

**It fails when:**
- An input is not valid (`InvalidInput`).
- The answer is outside the range of the law (`OutOfRange`).

### `terminalReynoldsNumber`

**In plain words:** Finds the Reynolds number of a particle that falls at its steady speed. Use it when you pick the drag law yourself.

**Inputs:**
- `ar`: the Archimedes number (no unit). It must be finite and 0 or more.
- `reMax`: the largest Reynolds number that your drag law accepts (no unit). It must be finite and more than 0.
- `drag`: your drag function. It takes `Re` (no unit) and returns `Cd` (no unit), or throws an unchecked exception.

**Result:** The Reynolds number at the steady speed (no unit).

**It fails when:**
- `ar` or `reMax` is not valid (`InvalidInput`).
- The answer is above `reMax` (`OutOfRange`).
- Your drag function gives an error. The function passes that error on.

### `terminalVelocity`

**In plain words:** Tells you how fast a particle falls at a steady speed in a fluid, with the drag law that you give. Use it for sand in water, dust in air and similar jobs.

**Inputs:**
- `diameter`: particle diameter, in m. It must be more than 0.
- `rhoParticle`: particle density, in kg/m^3. It must be more than 0.
- `rhoFluid`: fluid density, in kg/m^3. It must be more than 0.
- `mu`: fluid viscosity, in Pa s. It must be more than 0.
- `g`: gravity, in m/s^2. It must be more than 0.
- `reMax`: the largest Reynolds number that your drag law accepts (no unit). It must be more than 0.
- `drag`: your drag function. It takes `Re` (no unit) and returns `Cd` (no unit), or throws an unchecked exception.

**Result:** The steady speed, in m/s.

**It fails when:**
- The answer is above `reMax` (`OutOfRange`).
- Your drag function gives an error. The function passes that error on.

### `francisWallFactor`

**In plain words:** Computes the Francis wall factor (1).

**Inputs:** `wallRatio` (no unit).

**Result:** A single or double precision value with no unit. Invalid inputs, out-of-range inputs and non-finite results raise `FluidParticlesException`.

### `habermanSayreWallFactor`

**In plain words:** Computes the Haberman-Sayre wall factor (1).

**Inputs:** `wallRatio` (no unit).

**Result:** A single or double precision value with no unit. Invalid inputs, out-of-range inputs and non-finite results raise `FluidParticlesException`.

### `munroeWallFactor`

**In plain words:** Computes the Munroe wall factor (1).

**Inputs:** `wallRatio` (no unit).

**Result:** A single or double precision value with no unit. Invalid inputs, out-of-range inputs and non-finite results raise `FluidParticlesException`.

### `diFeliceWallFactor`

**In plain words:** Computes the Di Felice wall factor (1).

**Inputs:** `re` (no unit), `wallRatio` (no unit).

**Result:** A single or double precision value with no unit. Invalid inputs, out-of-range inputs and non-finite results raise `FluidParticlesException`.

### `dimensionlessDiameter`

**In plain words:** Computes the dimensionless diameter (1).

**Inputs:** `diameter` (m), `rhoParticle` (kg/m^3), `rhoFluid` (kg/m^3), `mu` (Pa s), `g` (m/s^2).

**Result:** A single or double precision value with no unit. Invalid inputs, out-of-range inputs and non-finite results raise `FluidParticlesException`.

### `dimensionlessVelocity`

**In plain words:** Computes the dimensionless velocity (1).

**Inputs:** `velocity` (m/s), `rhoParticle` (kg/m^3), `rhoFluid` (kg/m^3), `mu` (Pa s), `g` (m/s^2).

**Result:** A single or double precision value with no unit. Invalid inputs, out-of-range inputs and non-finite results raise `FluidParticlesException`.

### `stokesNumber`

**In plain words:** Computes the Stokes number (1).

**Inputs:** `velocity` (m/s), `diameter` (m), `rhoParticle` (kg/m^3), `mu` (Pa s), `length` (m).

**Result:** A single or double precision value with no unit. Invalid inputs, out-of-range inputs and non-finite results raise `FluidParticlesException`.

### `fergusonChurchDimensionlessVelocity`

**In plain words:** Computes the Ferguson-Church dimensionless velocity (1).

**Inputs:** `dStar` (no unit), `c1` (no unit), `c2` (no unit).

**Result:** A single or double precision value with no unit. Invalid inputs, out-of-range inputs and non-finite results raise `FluidParticlesException`.

### `hadamardRybczynskiFactor`

**In plain words:** Computes the Hadamard-Rybczynski factor (1).

**Inputs:** `viscosityRatio` (no unit).

**Result:** A single or double precision value with no unit. Invalid inputs, out-of-range inputs and non-finite results raise `FluidParticlesException`.

### `hadamardRybczynskiDragCoefficient`

**In plain words:** Computes the Hadamard-Rybczynski drag coefficient (1).

**Inputs:** `re` (no unit), `viscosityRatio` (no unit).

**Result:** A single or double precision value with no unit. Invalid inputs, out-of-range inputs and non-finite results raise `FluidParticlesException`.

### `hadamardRybczynskiTerminalVelocity`

**In plain words:** Computes the Hadamard-Rybczynski terminal velocity (m/s).

**Inputs:** `diameter` (m), `rhoParticle` (kg/m^3), `rhoFluid` (kg/m^3), `mu` (Pa s), `muParticle` (Pa s), `g` (m/s^2).

**Result:** A single or double precision value in m/s. Invalid inputs, out-of-range inputs and non-finite results raise `FluidParticlesException`.

### `holzerSommerfeldDragCoefficient`

**In plain words:** Computes the Holzer-Sommerfeld drag coefficient (1).

**Inputs:** `re` (no unit), `sphericity` (no unit), `crosswiseSphericity` (no unit).

**Result:** A single or double precision value with no unit. Invalid inputs, out-of-range inputs and non-finite results raise `FluidParticlesException`.

### `tranCongDragCoefficient`

**In plain words:** Computes the Tran-Cong drag coefficient (1).

**Inputs:** `re` (no unit), `diameterRatio` (no unit), `circularity` (no unit).

**Result:** A single or double precision value with no unit. Invalid inputs, out-of-range inputs and non-finite results raise `FluidParticlesException`.

### `powerLawParticleReynoldsNumber`

**In plain words:** Computes the power-law particle Reynolds number.

**Inputs:** `velocity` (m/s), `diameter` (m), `rhoFluid` (kg/m^3), `consistency` (Pa s^flowIndex), `flowIndex` (no unit).

**Result:** A single or double precision value with no unit. Invalid inputs, out-of-range inputs and non-finite results raise `FluidParticlesException`.

### `powerLawDragCoefficientAmu`

**In plain words:** Computes the power-law drag coefficient (AMU form).

**Inputs:** `re` (no unit), `flowIndex` (no unit).

**Result:** A single or double precision value with no unit. Invalid inputs, out-of-range inputs and non-finite results raise `FluidParticlesException`.

### `powerLawDragCoefficientKmy`

**In plain words:** Computes the power-law drag coefficient (KMY form).

**Inputs:** `re` (no unit), `flowIndex` (no unit).

**Result:** A single or double precision value with no unit. Invalid inputs, out-of-range inputs and non-finite results raise `FluidParticlesException`.

### `powerLawTerminalVelocityAmu`

**In plain words:** Computes the power-law terminal velocity (AMU form).

**Inputs:** `diameter` (m), `rhoParticle` (kg/m^3), `rhoFluid` (kg/m^3), `consistency` (Pa s^flowIndex), `flowIndex` (no unit), `g` (m/s^2).

**Result:** A single or double precision value in m/s. Invalid inputs, out-of-range inputs and non-finite results raise `FluidParticlesException`.

### `powerLawTerminalVelocityKmy`

**In plain words:** Computes the power-law terminal velocity (KMY form).

**Inputs:** `diameter` (m), `rhoParticle` (kg/m^3), `rhoFluid` (kg/m^3), `consistency` (Pa s^flowIndex), `flowIndex` (no unit), `g` (m/s^2).

**Result:** A single or double precision value in m/s. Invalid inputs, out-of-range inputs and non-finite results raise `FluidParticlesException`.

### `gravityYieldNumber`

**In plain words:** Computes the dimensionless gravity yield number.

**Inputs:** `yieldStress` (Pa), `diameter` (m), `rhoParticle` (kg/m^3), `rhoFluid` (kg/m^3), `g` (m/s^2).

**Result:** A single or double precision value with no unit. Invalid inputs, out-of-range inputs and non-finite results raise `FluidParticlesException`.

### `eotvosNumber`

**In plain words:** Computes the dimensionless Eotvos number.

**Inputs:** `diameter` (m), `rhoParticle` (kg/m^3), `rhoFluid` (kg/m^3), `surfaceTension` (N/m), `g` (m/s^2).

**Result:** A single or double precision value with no unit. Invalid inputs, out-of-range inputs and non-finite results raise `FluidParticlesException`.

### `mortonNumber`

**In plain words:** Computes the dimensionless Morton number.

**Inputs:** `rhoParticle` (kg/m^3), `rhoFluid` (kg/m^3), `mu` (Pa s), `surfaceTension` (N/m), `g` (m/s^2).

**Result:** A single or double precision value with no unit. Invalid inputs, out-of-range inputs and non-finite results raise `FluidParticlesException`.

### `mendelsonBubbleVelocity`

**In plain words:** Computes the Mendelson bubble rise velocity.

**Inputs:** `diameter` (m), `rhoFluid` (kg/m^3), `surfaceTension` (N/m), `g` (m/s^2).

**Result:** A single or double precision value in m/s. Invalid inputs, out-of-range inputs and non-finite results raise `FluidParticlesException`.

### `daviesTaylorBubbleVelocity`

**In plain words:** Computes the Davies-Taylor bubble rise velocity.

**Inputs:** `curvatureRadius` (m), `g` (m/s^2).

**Result:** A single or double precision value in m/s. Invalid inputs, out-of-range inputs and non-finite results raise `FluidParticlesException`.

### `bubbleDragCoefficientTomiyamaClean`

**In plain words:** Computes the Tomiyama bubble drag coefficient, clean liquid.

**Inputs:** `re` (no unit), `eotvos` (no unit).

**Result:** A single or double precision value with no unit. Invalid inputs, out-of-range inputs and non-finite results raise `FluidParticlesException`.

### `bubbleDragCoefficientTomiyamaContaminated`

**In plain words:** Computes the Tomiyama bubble drag coefficient, contaminated liquid.

**Inputs:** `re` (no unit), `eotvos` (no unit).

**Result:** A single or double precision value with no unit. Invalid inputs, out-of-range inputs and non-finite results raise `FluidParticlesException`.

### `distortedDragCoefficientIshiiZuber`

**In plain words:** Computes the Ishii-Zuber distorted-bubble drag coefficient.

**Inputs:** `eotvos` (no unit).

**Result:** A single or double precision value with no unit. Invalid inputs, out-of-range inputs and non-finite results raise `FluidParticlesException`.

### `graceTerminalVelocity`

**In plain words:** Computes the Grace terminal velocity of a bubble or drop.

**Inputs:** `diameter` (m), `rhoParticle` (kg/m^3), `rhoFluid` (kg/m^3), `mu` (Pa s), `surfaceTension` (N/m), `g` (m/s^2).

**Result:** A single or double precision value in m/s. Invalid inputs, out-of-range inputs and non-finite results raise `FluidParticlesException`.

### `randomBedVoidageJeschar`

**In plain words:** Computes the Jeschar random-bed voidage.

**Inputs:** `diameterRatio` (no unit).

**Result:** A single or double precision value with no unit. Invalid inputs, out-of-range inputs and non-finite results raise `FluidParticlesException`.

### `randomBedVoidageDixon`

**In plain words:** Computes the Dixon random-bed voidage.

**Inputs:** `diameterRatio` (no unit).

**Result:** A single or double precision value with no unit. Invalid inputs, out-of-range inputs and non-finite results raise `FluidParticlesException`.

### `bassetHistoryForce`

`bassetHistoryForce(relativeVelocity, dt, diameter, rhoFluid, mu)` returns the history
force in newtons. The array holds uniformly spaced relative velocities in m/s;
`dt` is the positive sample interval in seconds. At least two samples are needed.
Use `double[]` and doubles, or `float[]` and floats. Inputs are unchanged.

### `particleTrajectoryStep`

`particleTrajectoryStep(drag, state, diameter, rhoParticle, rhoFluid, mu, g, fluidVelocity, dt)`
returns a new four-entry array `[x, y, vx, vy]` after one RK4 step. `state` has four
entries and `fluidVelocity` has two, in SI units. Diameter, densities, viscosity and `dt` must be positive; gravity may have either sign. Both precisions are supported. Wrong array lengths raise
`IllegalArgumentException`; native errors raise `FluidParticlesException`.
Callback exceptions return to Java after the native call, as for terminal velocity.

### `version`

Returns the C library version as a string. It has no inputs.

### `errorKind`

Takes an encoded C error code (`int`) and returns `FluidParticlesException.Kind`.

### `errorKindName`

Takes an encoded C error code (`int`) and returns its category name as a string.


<!-- function-sections:end -->

## Release notes

Version 0.1.2 adds the Kotlin package over the Java package, with both number precisions, named
arguments, results with field names and measured inputs.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-fluid-particles/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-fluid-particles/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
