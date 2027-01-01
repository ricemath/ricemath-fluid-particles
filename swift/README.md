# Swift: ricemath-fluid-particles

**Languages:** [Rust](https://github.com/ricemath/ricemath-fluid-particles/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fluid-particles/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fluid-particles/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-fluid-particles/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-fluid-particles/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-fluid-particles/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-fluid-particles/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-fluid-particles/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-fluid-particles/blob/main/docs/ada.md) | [COBOL](https://github.com/ricemath/ricemath-fluid-particles/blob/main/cobol/README.md) | [Kotlin](https://github.com/ricemath/ricemath-fluid-particles/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-fluid-particles/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-fluid-particles/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-fluid-particles/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-fluid-particles/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-fluid-particles/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-fluid-particles/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-fluid-particles/blob/main/vb/README.md)

This library calculates particle drag, settling speed and pressure loss in packed beds.
It calls the C library and gives the same results in `Double` and `Float` precision.
Use Swift 6 on Linux. No third-party Swift package is needed.
The parts for iPhone and Mac are not in this release.

## Install

This package is not in a package index. Build it from the source:

1. Build the C library: `cargo build --release -p ricemath-fluid-particles-capi`.
   This makes `target/release/libricemath_fluid_particles_capi.so`.
2. In your `Package.swift`, add a path dependency on the `swift/` folder of this repository:

```swift
dependencies: [
  .package(path: "../ricemath-fluid-particles/swift")
],
targets: [
  .executableTarget(
    name: "MyProgram",
    dependencies: [.product(name: "RiceMathFluidParticles", package: "swift")])
]
```

3. Tell the linker where the C library is, when you build and when you run:

```sh
swift build -Xlinker -L -Xlinker /path/to/target/release -Xlinker -rpath -Xlinker /path/to/target/release
```

## Complete example

Save this as `main.swift` of an executable target:

```swift
import RiceMathFluidParticles

print(try FluidParticles.stokesDragCoefficient(re: 0.5))
do {
  _ = try FluidParticles.stokesDragCoefficient(re: -1.0)
} catch let error as FluidParticlesError {
  print("\(error.kind): \(error.detail.field)")
}
```

Output:

```text
48.0
invalidInput: re
```

## Errors

A failed call throws `FluidParticlesError`. It has these parts:

- `kind`: the enum `ErrorKind`. The values are `invalidInput`, `outOfRange`, `noValue`,
  `noConvergence`, `nullPointer`, `panic`, `unknownError`, `badStdDev`, `badCorrelation`
  and `unavailable`.
- `kindName`: the name of the kind in the C library, for example `invalid_input`.
- `position`: the zero-based place of the argument that is wrong, or -1.
- `detail`: the fields `code`, `set`, `expected`, `found`, `index`, `expectedValue`,
  `foundValue`, `field` and `reason`. The bits 1, 2, 4, 8 and 16 of `set` say which of the
  five number fields is valid.

A drag function that you give is a Swift closure. When the closure throws, the solver stops
and the same error comes back from the call. Calls may run on separate threads.

## Measured inputs

See also the guide [Numbers with an uncertainty](https://github.com/ricemath/ricemath-fluid-particles/blob/main/docs/guide/numbers-with-an-uncertainty.md).

Each calculation also accepts one `Measured` value for each real input, in the same order.
`Measured(value, stdDev: s)` has a standard deviation. `Measured.exact(x)` has a standard
deviation of zero. The call gives a `MeasuredResult` with `value`, `stdDev` and `note`.

```swift
let result = try FluidParticles.stokesDragCoefficient(re: Measured(0.5, stdDev: 0.0005))
print(result.value, result.stdDev)
if let note = result.note { print(note.kind, note.text) }
```

The `note` is `nil` when there is nothing to say. A note of kind `nearLimit` means that the
interval of the input reaches a limit of the function. A note of kind `unavailable` means
that the result is not available and `value` and `stdDev` are NaN. The text of the note
names the input.

For inputs that depend on each other, call the function with the name that ends in
`Propagate`. It takes the arrays `values` and `stdDevs`, and an optional `correlation`
matrix in row-major order. It gives a `Propagation` with `result` and `gradient`.

## Functions

All functions are static members of `FluidParticles`. Give all arguments as `Double` for a
`Double` result, or all as `Float` for a `Float` result. The `law` input is an `Int32`.
Its codes are 0 Stokes, 1 Oseen, 2 Schiller-Naumann, 3 Clift-Gauvin, 4 Haider-Levenspiel,
5 Morrison, 6 Cheng, 7 Khan-Richardson, 8 Swamee-Ojha, 9 Rouse, 10 Haider-Levenspiel shape
and 11 Ganser. Only the codes 10 and 11 use `sphericity`; give `NaN` for other codes.
A drag function is a closure that takes `Re` and returns the drag coefficient.
The units are SI. Each function in the table also has a form with `Measured` inputs and a
form with the name that ends in `Propagate`.

<!-- functions:begin -->
| Function | Inputs (unit) | Result (unit) |
| --- | --- | --- |
| `almedeijDragCoefficient` | see the C header | see the C header |
| `archimedesNumber` | `diameter` (m), `rhoParticle` (kg/m^3), `rhoFluid` (kg/m^3), `mu` (Pa s), `g` (m/s^2) | no unit |
| `babuMinimumFluidizationReynolds` | see the C header | see the C header |
| `bassetHistoryForce` | see the C header | see the C header |
| `bedHeightAtVoidage` | see the C header | see the C header |
| `bubbleDragCoefficientTomiyamaClean` | see the C header | see the C header |
| `bubbleDragCoefficientTomiyamaContaminated` | see the C header | see the C header |
| `ceylanDragCoefficient` | see the C header | see the C header |
| `chengDragCoefficient` | `re` (no unit) | no unit |
| `chitesterMinimumFluidizationReynolds` | `ar` (no unit) | no unit |
| `cliftGauvinDragCoefficient` | `re` (no unit) | no unit |
| `daviesTaylorBubbleVelocity` | see the C header | see the C header |
| `diFeliceWallFactor` | see the C header | see the C header |
| `dimensionlessDiameter` | `diameter` (m), `rhoParticle` (kg/m^3), `rhoFluid` (kg/m^3), `mu` (Pa s), `g` (m/s^2) | no unit |
| `dimensionlessVelocity` | `velocity` (m/s), `rhoParticle` (kg/m^3), `rhoFluid` (kg/m^3), `mu` (Pa s), `g` (m/s^2) | no unit |
| `distortedDragCoefficientIshiiZuber` | see the C header | see the C header |
| `dragCoefficient` | `law` (no unit), `re` (no unit) | no unit |
| `engelundHansenDragCoefficient` | see the C header | see the C header |
| `eotvosNumber` | see the C header | see the C header |
| `ergunMinimumFluidizationReynolds` | `ar` (no unit), `voidage` (no unit), `sphericity` (no unit) | no unit |
| `ergunPressureGradient` | `diameter` (m), `voidage` (no unit), `velocity` (m/s), `rhoFluid` (kg/m^3), `mu` (Pa s) | Pa/m |
| `ergunSuperficialVelocity` | `diameter` (m), `voidage` (no unit), `gradient` (Pa/m), `rhoFluid` (kg/m^3), `mu` (Pa s) | m/s |
| `expandedBedVoidage` | `velocity` (m/s), `vTerminal` (m/s), `n` (no unit) | no unit |
| `fergusonChurchDimensionlessVelocity` | `dStar` (no unit), `c1` (no unit), `c2` (no unit) | no unit |
| `fluidizedBedPressureDrop` | see the C header | see the C header |
| `francisWallFactor` | see the C header | see the C header |
| `ganserDragCoefficient` | `re` (no unit), `sphericity` (no unit) | no unit |
| `garsideAlDibouniExponent` | `re` (no unit) | no unit |
| `graceMinimumFluidizationReynolds` | `ar` (no unit) | no unit |
| `graceTerminalVelocity` | see the C header | see the C header |
| `grafDragCoefficient` | see the C header | see the C header |
| `gravityYieldNumber` | see the C header | see the C header |
| `habermanSayreWallFactor` | see the C header | see the C header |
| `hadamardRybczynskiDragCoefficient` | `re` (no unit), `viscosityRatio` (no unit) | no unit |
| `hadamardRybczynskiFactor` | `viscosityRatio` (no unit) | no unit |
| `hadamardRybczynskiTerminalVelocity` | `diameter` (m), `rhoParticle` (kg/m^3), `rhoFluid` (kg/m^3), `mu` (Pa s), `muParticle` (Pa s), `g` (m/s^2) | m/s |
| `haiderLevenspielDragCoefficient` | `re` (no unit) | no unit |
| `haiderLevenspielShapeDragCoefficient` | `re` (no unit), `sphericity` (no unit) | no unit |
| `hinderedSettlingVelocity` | `vTerminal` (m/s), `voidage` (no unit), `n` (no unit) | m/s |
| `holzerSommerfeldDragCoefficient` | see the C header | see the C header |
| `khanRichardsonDragCoefficient` | `re` (no unit) | no unit |
| `kozenyCarmanPressureGradient` | `diameter` (m), `voidage` (no unit), `velocity` (m/s), `rhoFluid` (kg/m^3), `mu` (Pa s) | Pa/m |
| `ktaPressureGradient` | `diameter` (m), `voidage` (no unit), `velocity` (m/s), `rhoFluid` (kg/m^3), `mu` (Pa s) | Pa/m |
| `mendelsonBubbleVelocity` | see the C header | see the C header |
| `mikhailovFreireDragCoefficient` | see the C header | see the C header |
| `morrisonDragCoefficient` | `re` (no unit) | no unit |
| `mortonNumber` | see the C header | see the C header |
| `munroeWallFactor` | see the C header | see the C header |
| `oseenDragCoefficient` | `re` (no unit) | no unit |
| `packedBedReynoldsNumber` | `velocity` (m/s), `diameter` (m), `rhoFluid` (kg/m^3), `mu` (Pa s), `voidage` (no unit) | no unit |
| `particleReynoldsNumber` | `velocity` (m/s), `diameter` (m), `rhoFluid` (kg/m^3), `mu` (Pa s) | no unit |
| `particleTrajectoryStep` | see the C header | see the C header |
| `powerLawDragCoefficientAmu` | see the C header | see the C header |
| `powerLawDragCoefficientKmy` | see the C header | see the C header |
| `powerLawParticleReynoldsNumber` | see the C header | see the C header |
| `powerLawTerminalVelocityAmu` | see the C header | see the C header |
| `powerLawTerminalVelocityKmy` | see the C header | see the C header |
| `randomBedVoidageDixon` | see the C header | see the C header |
| `randomBedVoidageJeschar` | see the C header | see the C header |
| `richardsonMinimumFluidizationReynolds` | see the C header | see the C header |
| `richardsonZakiExponent` | `re` (no unit), `wallRatio` (no unit) | no unit |
| `rouseDragCoefficient` | `re` (no unit) | no unit |
| `roweExponent` | `re` (no unit) | no unit |
| `saxenaVogelMinimumFluidizationReynolds` | see the C header | see the C header |
| `schillerNaumannDragCoefficient` | `re` (no unit) | no unit |
| `settlingVelocity` | `law` (no unit), `diameter` (m), `rhoParticle` (kg/m^3), `rhoFluid` (kg/m^3), `mu` (Pa s), `g` (m/s^2) | m/s |
| `stokesDragCoefficient` | `re` (no unit) | no unit |
| `stokesNumber` | `velocity` (m/s), `diameter` (m), `rhoParticle` (kg/m^3), `mu` (Pa s), `length` (m) | no unit |
| `stokesRelaxationTime` | `diameter` (m), `rhoParticle` (kg/m^3), `mu` (Pa s) | s |
| `stokesTerminalVelocity` | `diameter` (m), `rhoParticle` (kg/m^3), `rhoFluid` (kg/m^3), `mu` (Pa s), `g` (m/s^2) | m/s |
| `stokesTransientDistance` | `time` (s), `tau` (s), `v0` (m/s), `vTerminal` (m/s) | m |
| `stokesTransientVelocity` | `time` (s), `tau` (s), `v0` (m/s), `vTerminal` (m/s) | m/s |
| `swameeOjhaDragCoefficient` | `re` (no unit) | no unit |
| `terminalReynoldsNumber` | `ar` (no unit), `reMax` (no unit), `drag` (no unit) | no unit |
| `terminalVelocity` | `diameter` (m), `rhoParticle` (kg/m^3), `rhoFluid` (kg/m^3), `mu` (Pa s), `g` (m/s^2), `reMax` (no unit), `drag` (no unit) | m/s |
| `thonglimpMinimumFluidizationReynolds` | see the C header | see the C header |
| `tranCongDragCoefficient` | see the C header | see the C header |
| `wenYuMinimumFluidizationReynolds` | `ar` (no unit) | no unit |
| `wenYuVoidageInertial` | see the C header | see the C header |
| `wenYuVoidageViscous` | see the C header | see the C header |
| `batchKernel` | not in this package | not in this package |
| `stokesDragCoefficientBatch` | not in this package | not in this package |
| `oseenDragCoefficientBatch` | not in this package | not in this package |
| `rouseDragCoefficientBatch` | not in this package | not in this package |
| `particleReynoldsNumberRatio` | not in this package | not in this package |
| `particleReynoldsNumberI64` | not in this package | not in this package |
| `packedBedReynoldsNumberRatio` | not in this package | not in this package |
| `packedBedReynoldsNumberI64` | not in this package | not in this package |
| `archimedesNumberRatio` | not in this package | not in this package |
| `archimedesNumberI64` | not in this package | not in this package |
| `stokesDragCoefficientRatio` | not in this package | not in this package |
| `stokesDragCoefficientI64` | not in this package | not in this package |
| `oseenDragCoefficientRatio` | not in this package | not in this package |
| `oseenDragCoefficientI64` | not in this package | not in this package |
| `schillerNaumannDragCoefficientRatio` | not in this package | not in this package |
| `schillerNaumannDragCoefficientI64` | not in this package | not in this package |
| `cliftGauvinDragCoefficientRatio` | not in this package | not in this package |
| `cliftGauvinDragCoefficientI64` | not in this package | not in this package |
| `haiderLevenspielDragCoefficientRatio` | not in this package | not in this package |
| `haiderLevenspielDragCoefficientI64` | not in this package | not in this package |
| `morrisonDragCoefficientRatio` | not in this package | not in this package |
| `morrisonDragCoefficientI64` | not in this package | not in this package |
| `almedeijDragCoefficientRatio` | not in this package | not in this package |
| `almedeijDragCoefficientI64` | not in this package | not in this package |
| `ceylanDragCoefficientRatio` | not in this package | not in this package |
| `ceylanDragCoefficientI64` | not in this package | not in this package |
| `chengDragCoefficientRatio` | not in this package | not in this package |
| `chengDragCoefficientI64` | not in this package | not in this package |
| `khanRichardsonDragCoefficientRatio` | not in this package | not in this package |
| `khanRichardsonDragCoefficientI64` | not in this package | not in this package |
| `swameeOjhaDragCoefficientRatio` | not in this package | not in this package |
| `swameeOjhaDragCoefficientI64` | not in this package | not in this package |
| `rouseDragCoefficientRatio` | not in this package | not in this package |
| `rouseDragCoefficientI64` | not in this package | not in this package |
| `engelundHansenDragCoefficientRatio` | not in this package | not in this package |
| `engelundHansenDragCoefficientI64` | not in this package | not in this package |
| `grafDragCoefficientRatio` | not in this package | not in this package |
| `grafDragCoefficientI64` | not in this package | not in this package |
| `mikhailovFreireDragCoefficientRatio` | not in this package | not in this package |
| `mikhailovFreireDragCoefficientI64` | not in this package | not in this package |
| `haiderLevenspielShapeDragCoefficientRatio` | not in this package | not in this package |
| `haiderLevenspielShapeDragCoefficientI64` | not in this package | not in this package |
| `ganserDragCoefficientRatio` | not in this package | not in this package |
| `ganserDragCoefficientI64` | not in this package | not in this package |
| `ergunMinimumFluidizationReynoldsRatio` | not in this package | not in this package |
| `ergunMinimumFluidizationReynoldsI64` | not in this package | not in this package |
| `wenYuMinimumFluidizationReynoldsRatio` | not in this package | not in this package |
| `wenYuMinimumFluidizationReynoldsI64` | not in this package | not in this package |
| `chitesterMinimumFluidizationReynoldsRatio` | not in this package | not in this package |
| `chitesterMinimumFluidizationReynoldsI64` | not in this package | not in this package |
| `graceMinimumFluidizationReynoldsRatio` | not in this package | not in this package |
| `graceMinimumFluidizationReynoldsI64` | not in this package | not in this package |
| `wenYuVoidageInertialRatio` | not in this package | not in this package |
| `wenYuVoidageInertialI64` | not in this package | not in this package |
| `wenYuVoidageViscousRatio` | not in this package | not in this package |
| `wenYuVoidageViscousI64` | not in this package | not in this package |
| `richardsonZakiExponentRatio` | not in this package | not in this package |
| `richardsonZakiExponentI64` | not in this package | not in this package |
| `garsideAlDibouniExponentRatio` | not in this package | not in this package |
| `garsideAlDibouniExponentI64` | not in this package | not in this package |
| `roweExponentRatio` | not in this package | not in this package |
| `roweExponentI64` | not in this package | not in this package |
| `hinderedSettlingVelocityRatio` | not in this package | not in this package |
| `hinderedSettlingVelocityI64` | not in this package | not in this package |
| `expandedBedVoidageRatio` | not in this package | not in this package |
| `expandedBedVoidageI64` | not in this package | not in this package |
| `ergunPressureGradientRatio` | not in this package | not in this package |
| `ergunPressureGradientI64` | not in this package | not in this package |
| `ktaPressureGradientRatio` | not in this package | not in this package |
| `ktaPressureGradientI64` | not in this package | not in this package |
| `kozenyCarmanPressureGradientRatio` | not in this package | not in this package |
| `kozenyCarmanPressureGradientI64` | not in this package | not in this package |
| `ergunSuperficialVelocityRatio` | not in this package | not in this package |
| `ergunSuperficialVelocityI64` | not in this package | not in this package |
| `stokesRelaxationTimeRatio` | not in this package | not in this package |
| `stokesRelaxationTimeI64` | not in this package | not in this package |
| `stokesTransientVelocityRatio` | not in this package | not in this package |
| `stokesTransientVelocityI64` | not in this package | not in this package |
| `stokesTransientDistanceRatio` | not in this package | not in this package |
| `stokesTransientDistanceI64` | not in this package | not in this package |
| `stokesTerminalVelocityRatio` | not in this package | not in this package |
| `stokesTerminalVelocityI64` | not in this package | not in this package |
| `fluidizedBedPressureDropRatio` | not in this package | not in this package |
| `fluidizedBedPressureDropI64` | not in this package | not in this package |
| `bedHeightAtVoidageRatio` | not in this package | not in this package |
| `bedHeightAtVoidageI64` | not in this package | not in this package |
| `richardsonMinimumFluidizationReynoldsRatio` | not in this package | not in this package |
| `richardsonMinimumFluidizationReynoldsI64` | not in this package | not in this package |
| `saxenaVogelMinimumFluidizationReynoldsRatio` | not in this package | not in this package |
| `saxenaVogelMinimumFluidizationReynoldsI64` | not in this package | not in this package |
| `babuMinimumFluidizationReynoldsRatio` | not in this package | not in this package |
| `babuMinimumFluidizationReynoldsI64` | not in this package | not in this package |
| `thonglimpMinimumFluidizationReynoldsRatio` | not in this package | not in this package |
| `thonglimpMinimumFluidizationReynoldsI64` | not in this package | not in this package |
| `francisWallFactorRatio` | not in this package | not in this package |
| `francisWallFactorI64` | not in this package | not in this package |
| `habermanSayreWallFactorRatio` | not in this package | not in this package |
| `habermanSayreWallFactorI64` | not in this package | not in this package |
| `munroeWallFactorRatio` | not in this package | not in this package |
| `munroeWallFactorI64` | not in this package | not in this package |
| `diFeliceWallFactorRatio` | not in this package | not in this package |
| `diFeliceWallFactorI64` | not in this package | not in this package |
| `dimensionlessDiameterRatio` | not in this package | not in this package |
| `dimensionlessDiameterI64` | not in this package | not in this package |
| `dimensionlessVelocityRatio` | not in this package | not in this package |
| `dimensionlessVelocityI64` | not in this package | not in this package |
| `stokesNumberRatio` | not in this package | not in this package |
| `stokesNumberI64` | not in this package | not in this package |
| `fergusonChurchDimensionlessVelocityRatio` | not in this package | not in this package |
| `fergusonChurchDimensionlessVelocityI64` | not in this package | not in this package |
| `hadamardRybczynskiFactorRatio` | not in this package | not in this package |
| `hadamardRybczynskiFactorI64` | not in this package | not in this package |
| `hadamardRybczynskiDragCoefficientRatio` | not in this package | not in this package |
| `hadamardRybczynskiDragCoefficientI64` | not in this package | not in this package |
| `hadamardRybczynskiTerminalVelocityRatio` | not in this package | not in this package |
| `hadamardRybczynskiTerminalVelocityI64` | not in this package | not in this package |
| `holzerSommerfeldDragCoefficientRatio` | not in this package | not in this package |
| `holzerSommerfeldDragCoefficientI64` | not in this package | not in this package |
| `tranCongDragCoefficientRatio` | not in this package | not in this package |
| `tranCongDragCoefficientI64` | not in this package | not in this package |
| `powerLawParticleReynoldsNumberRatio` | not in this package | not in this package |
| `powerLawParticleReynoldsNumberI64` | not in this package | not in this package |
| `powerLawDragCoefficientAmuRatio` | not in this package | not in this package |
| `powerLawDragCoefficientAmuI64` | not in this package | not in this package |
| `powerLawDragCoefficientKmyRatio` | not in this package | not in this package |
| `powerLawDragCoefficientKmyI64` | not in this package | not in this package |
| `powerLawTerminalVelocityAmuRatio` | not in this package | not in this package |
| `powerLawTerminalVelocityAmuI64` | not in this package | not in this package |
| `powerLawTerminalVelocityKmyRatio` | not in this package | not in this package |
| `powerLawTerminalVelocityKmyI64` | not in this package | not in this package |
| `gravityYieldNumberRatio` | not in this package | not in this package |
| `gravityYieldNumberI64` | not in this package | not in this package |
| `eotvosNumberRatio` | not in this package | not in this package |
| `eotvosNumberI64` | not in this package | not in this package |
| `mortonNumberRatio` | not in this package | not in this package |
| `mortonNumberI64` | not in this package | not in this package |
| `mendelsonBubbleVelocityRatio` | not in this package | not in this package |
| `mendelsonBubbleVelocityI64` | not in this package | not in this package |
| `daviesTaylorBubbleVelocityRatio` | not in this package | not in this package |
| `daviesTaylorBubbleVelocityI64` | not in this package | not in this package |
| `bubbleDragCoefficientTomiyamaCleanRatio` | not in this package | not in this package |
| `bubbleDragCoefficientTomiyamaCleanI64` | not in this package | not in this package |
| `bubbleDragCoefficientTomiyamaContaminatedRatio` | not in this package | not in this package |
| `bubbleDragCoefficientTomiyamaContaminatedI64` | not in this package | not in this package |
| `distortedDragCoefficientIshiiZuberRatio` | not in this package | not in this package |
| `distortedDragCoefficientIshiiZuberI64` | not in this package | not in this package |
| `graceTerminalVelocityRatio` | not in this package | not in this package |
| `graceTerminalVelocityI64` | not in this package | not in this package |
| `randomBedVoidageJescharRatio` | not in this package | not in this package |
| `randomBedVoidageJescharI64` | not in this package | not in this package |
| `randomBedVoidageDixonRatio` | not in this package | not in this package |
| `randomBedVoidageDixonI64` | not in this package | not in this package |

Not in this language: batch_kernel, stokes_drag_coefficient_batch, oseen_drag_coefficient_batch, rouse_drag_coefficient_batch, particle_reynolds_number_ratio, particle_reynolds_number_i64, packed_bed_reynolds_number_ratio, packed_bed_reynolds_number_i64, archimedes_number_ratio, archimedes_number_i64, stokes_drag_coefficient_ratio, stokes_drag_coefficient_i64, oseen_drag_coefficient_ratio, oseen_drag_coefficient_i64, schiller_naumann_drag_coefficient_ratio, schiller_naumann_drag_coefficient_i64, clift_gauvin_drag_coefficient_ratio, clift_gauvin_drag_coefficient_i64, haider_levenspiel_drag_coefficient_ratio, haider_levenspiel_drag_coefficient_i64, morrison_drag_coefficient_ratio, morrison_drag_coefficient_i64, almedeij_drag_coefficient_ratio, almedeij_drag_coefficient_i64, ceylan_drag_coefficient_ratio, ceylan_drag_coefficient_i64, cheng_drag_coefficient_ratio, cheng_drag_coefficient_i64, khan_richardson_drag_coefficient_ratio, khan_richardson_drag_coefficient_i64, swamee_ojha_drag_coefficient_ratio, swamee_ojha_drag_coefficient_i64, rouse_drag_coefficient_ratio, rouse_drag_coefficient_i64, engelund_hansen_drag_coefficient_ratio, engelund_hansen_drag_coefficient_i64, graf_drag_coefficient_ratio, graf_drag_coefficient_i64, mikhailov_freire_drag_coefficient_ratio, mikhailov_freire_drag_coefficient_i64, haider_levenspiel_shape_drag_coefficient_ratio, haider_levenspiel_shape_drag_coefficient_i64, ganser_drag_coefficient_ratio, ganser_drag_coefficient_i64, ergun_minimum_fluidization_reynolds_ratio, ergun_minimum_fluidization_reynolds_i64, wen_yu_minimum_fluidization_reynolds_ratio, wen_yu_minimum_fluidization_reynolds_i64, chitester_minimum_fluidization_reynolds_ratio, chitester_minimum_fluidization_reynolds_i64, grace_minimum_fluidization_reynolds_ratio, grace_minimum_fluidization_reynolds_i64, wen_yu_voidage_inertial_ratio, wen_yu_voidage_inertial_i64, wen_yu_voidage_viscous_ratio, wen_yu_voidage_viscous_i64, richardson_zaki_exponent_ratio, richardson_zaki_exponent_i64, garside_al_dibouni_exponent_ratio, garside_al_dibouni_exponent_i64, rowe_exponent_ratio, rowe_exponent_i64, hindered_settling_velocity_ratio, hindered_settling_velocity_i64, expanded_bed_voidage_ratio, expanded_bed_voidage_i64, ergun_pressure_gradient_ratio, ergun_pressure_gradient_i64, kta_pressure_gradient_ratio, kta_pressure_gradient_i64, kozeny_carman_pressure_gradient_ratio, kozeny_carman_pressure_gradient_i64, ergun_superficial_velocity_ratio, ergun_superficial_velocity_i64, stokes_relaxation_time_ratio, stokes_relaxation_time_i64, stokes_transient_velocity_ratio, stokes_transient_velocity_i64, stokes_transient_distance_ratio, stokes_transient_distance_i64, stokes_terminal_velocity_ratio, stokes_terminal_velocity_i64, fluidized_bed_pressure_drop_ratio, fluidized_bed_pressure_drop_i64, bed_height_at_voidage_ratio, bed_height_at_voidage_i64, richardson_minimum_fluidization_reynolds_ratio, richardson_minimum_fluidization_reynolds_i64, saxena_vogel_minimum_fluidization_reynolds_ratio, saxena_vogel_minimum_fluidization_reynolds_i64, babu_minimum_fluidization_reynolds_ratio, babu_minimum_fluidization_reynolds_i64, thonglimp_minimum_fluidization_reynolds_ratio, thonglimp_minimum_fluidization_reynolds_i64, francis_wall_factor_ratio, francis_wall_factor_i64, haberman_sayre_wall_factor_ratio, haberman_sayre_wall_factor_i64, munroe_wall_factor_ratio, munroe_wall_factor_i64, di_felice_wall_factor_ratio, di_felice_wall_factor_i64, dimensionless_diameter_ratio, dimensionless_diameter_i64, dimensionless_velocity_ratio, dimensionless_velocity_i64, stokes_number_ratio, stokes_number_i64, ferguson_church_dimensionless_velocity_ratio, ferguson_church_dimensionless_velocity_i64, hadamard_rybczynski_factor_ratio, hadamard_rybczynski_factor_i64, hadamard_rybczynski_drag_coefficient_ratio, hadamard_rybczynski_drag_coefficient_i64, hadamard_rybczynski_terminal_velocity_ratio, hadamard_rybczynski_terminal_velocity_i64, holzer_sommerfeld_drag_coefficient_ratio, holzer_sommerfeld_drag_coefficient_i64, tran_cong_drag_coefficient_ratio, tran_cong_drag_coefficient_i64, power_law_particle_reynolds_number_ratio, power_law_particle_reynolds_number_i64, power_law_drag_coefficient_amu_ratio, power_law_drag_coefficient_amu_i64, power_law_drag_coefficient_kmy_ratio, power_law_drag_coefficient_kmy_i64, power_law_terminal_velocity_amu_ratio, power_law_terminal_velocity_amu_i64, power_law_terminal_velocity_kmy_ratio, power_law_terminal_velocity_kmy_i64, gravity_yield_number_ratio, gravity_yield_number_i64, eotvos_number_ratio, eotvos_number_i64, morton_number_ratio, morton_number_i64, mendelson_bubble_velocity_ratio, mendelson_bubble_velocity_i64, davies_taylor_bubble_velocity_ratio, davies_taylor_bubble_velocity_i64, bubble_drag_coefficient_tomiyama_clean_ratio, bubble_drag_coefficient_tomiyama_clean_i64, bubble_drag_coefficient_tomiyama_contaminated_ratio, bubble_drag_coefficient_tomiyama_contaminated_i64, distorted_drag_coefficient_ishii_zuber_ratio, distorted_drag_coefficient_ishii_zuber_i64, grace_terminal_velocity_ratio, grace_terminal_velocity_i64, random_bed_voidage_jeschar_ratio, random_bed_voidage_jeschar_i64, random_bed_voidage_dixon_ratio, random_bed_voidage_dixon_i64.

### `archimedesNumber`

**In plain words:** Tells you how strongly gravity drives a particle through a fluid, compared with the drag of the fluid. You need it to find the terminal speed.

**Inputs:**
- `diameter`: particle diameter, in m. It must be more than 0.
- `rhoParticle`: particle density, in kg/m^3. It must be more than 0.
- `rhoFluid`: fluid density, in kg/m^3. It must be more than 0.
- `mu`: fluid viscosity, in Pa s. It must be more than 0.
- `g`: gravity, in m/s^2. It must be more than 0.

**Result:** The Archimedes number `Ar` (no unit).

**It fails when:**
- An input is not finite, or is 0 or less (`InvalidInput`).
- The result is too large for the number type (`NoValue`).

**Method:** It combines the density difference, gravity, diameter and viscosity in one number.

**Sources:** written out in docs/methods/numbers.md#archimedes_number (definition in this repository).

**More detail:** The [Archimedes number](https://en.wikipedia.org/wiki/Archimedes_number) compares the pull of gravity (less buoyancy) with the viscous force. The formula is `g * diameter^3 * rho_fluid * |rho_particle - rho_fluid| / mu^2`. It uses the absolute density difference, so a rising bubble and a sinking grain with the same difference give the same number. It needs no speed, so it is the usual start of a settling or fluidization calculation. The code never forms `diameter^3` or `mu^2` by themselves, so the single-precision type does not overflow or underflow too early. Example: a 0.1 mm sand grain (2650 kg/m^3) in water gives 16.18.

**How it fits:** Give the result to [`terminal_reynolds_number`](#terminal_reynolds_number) or to the minimum fluidization functions, for example [`wen_yu_minimum_fluidization_reynolds`](#wen_yu_minimum_fluidization_reynolds). If you already know the speed, use [`particle_reynolds_number`](#particle_reynolds_number) instead.

### `chengDragCoefficient`

**In plain words:** Gives the drag on a sphere with a short formula by Cheng. Use it when you want a simple explicit formula.

**Inputs:**
- `re`: the particle Reynolds number (no unit). It must be finite, more than 0, and at most 2e5.

**Result:** The drag coefficient `Cd` (no unit).

**It fails when:**
- `re` is not finite, or is 0 or less (`InvalidInput`).
- `re` is above 2e5 (`OutOfRange`). The crate does not go outside the range of the method.
- The result is too large for the number type (`NoValue`).

**Method:** It adds two simple terms that follow the Reynolds number.

**Sources:** Cheng, N. S. (2009), Comparison of formulas for drag coefficient and settling velocity of spherical particles. Powder Technology 189(3), 395-398. Gap: the cited work was not read (read: none, locator missing). Method: docs/methods/drag_simple.md#cheng_drag_coefficient.

**More detail:** This is a short explicit formula, so you can write it in one line of code: `Cd = 24 / Re * (1 + 0.27 * Re)^0.43 + 0.47 * (1 - exp(-0.04 * Re^0.38))`. The code uses `exp_m1` for the last term, which keeps the digits when `Re` is small. The function accepts `Re` up to 2e5 (`CHENG_RE_MAX`).

**How it fits:** It is one of the short formulas, with [`khan_richardson_drag_coefficient`](#khan_richardson_drag_coefficient), [`swamee_ojha_drag_coefficient`](#swamee_ojha_drag_coefficient) and [`rouse_drag_coefficient`](#rouse_drag_coefficient). Compare it with [`schiller_naumann_drag_coefficient`](#schiller_naumann_drag_coefficient) in the range where both hold.

### `chitesterMinimumFluidizationReynolds`

**In plain words:** Tells you at which flow the bed starts to float, with the fit of Chitester and others. You only need the Archimedes number.

**Inputs:**
- `ar`: the Archimedes number (no unit). It must be finite and 0 or more.

**Result:** The Reynolds number at minimum fluidization (no unit).

**It fails when:**
- `ar` is not finite or is negative (`InvalidInput`).

**Method:** It uses a published curve fit.

**Sources:** Chitester, D. C.; Kornosky, R. M.; Fan, L. S.; Danko, J. P. (1984), Characteristics of fluidization at high pressure. Chemical Engineering Science 39(2), 253-261. Gap: the cited work was not read (read: none, locator missing). Method: docs/methods/fluidization.md#chitester_minimum_fluidization_reynolds.

**More detail:** This is a [curve fit](https://en.wikipedia.org/wiki/Curve_fitting) of the fit of Chitester and others for the [fluidization](https://en.wikipedia.org/wiki/Fluidization) point of a bed, with the form `Re_mf = sqrt(c1^2 + c2 * Ar) - c1`, `c1 = 28.7` and `c2 = 0.0494`. The code writes the same value as `c2 * Ar / (sqrt(c1^2 + c2 * Ar) + c1)`, which does not lose digits when `Ar` is small. The result is `Re_mf = rho_fluid * U_mf * diameter / mu`, so the speed is `U_mf = Re_mf * mu / (rho_fluid * diameter)`.

**How it fits:** Compute `ar` with [`archimedes_number`](#archimedes_number). Other fits with the same input are [`wen_yu_minimum_fluidization_reynolds`](#wen_yu_minimum_fluidization_reynolds) and [`grace_minimum_fluidization_reynolds`](#grace_minimum_fluidization_reynolds). If you know the voidage and the sphericity, use [`ergun_minimum_fluidization_reynolds`](#ergun_minimum_fluidization_reynolds).

### `cliftGauvinDragCoefficient`

**In plain words:** Gives the drag on a sphere over a very wide range of flow speed. Use it when the flow can be fast.

**Inputs:**
- `re`: the particle Reynolds number (no unit). It must be finite, more than 0, and at most 3e5.

**Result:** The drag coefficient `Cd` (no unit).

**It fails when:**
- `re` is not finite, or is 0 or less (`InvalidInput`).
- `re` is above 3e5 (`OutOfRange`). The crate does not go outside the range of the method.
- The result is too large for the number type (`NoValue`).

**Method:** It uses a published curve fit of measured data.

**Sources:** no source is named yet. Gap: source not yet in the register; no source text was read. Method: docs/methods/drag_curve.md#clift_gauvin_drag_coefficient.

**More detail:** This is a [curve fit](https://en.wikipedia.org/wiki/Curve_fitting) of the whole standard drag curve of a sphere below the [drag crisis](https://en.wikipedia.org/wiki/Drag_crisis), the point where the drag falls fast. With `s = 24 / Re`, the formula is `Cd = s * (1 + 0.152 * Re^0.677) + 0.417 / (1 + 5070 * Re^-0.94)`. The function accepts `Re` up to 3e5 (`CLIFT_GAUVIN_RE_MAX`).

**How it fits:** Pick it when the flow can be fast. [`haider_levenspiel_drag_coefficient`](#haider_levenspiel_drag_coefficient) and [`morrison_drag_coefficient`](#morrison_drag_coefficient) cover the same curve with other fits. [`drag_coefficient`](#drag_coefficient) lets you choose among them with one setting.

### `dimensionlessDiameter`

**In plain words:** Turns a particle diameter into the dimensionless diameter `d*` that settling laws use.

**Inputs:**
- `diameter`: particle diameter, in m. It must be more than 0.
- `rhoParticle`: particle density, in kg/m^3. It must be more than 0.
- `rhoFluid`: fluid density, in kg/m^3. It must be more than 0.
- `mu`: fluid viscosity, in Pa s. It must be more than 0.
- `g`: gravity, in m/s^2. It must be more than 0.

**Result:** The dimensionless diameter (no unit).

**It fails when:**
- An input is not finite, or is 0 or less (`InvalidInput`).
- The result is too large for the number type (`NoValue`).

**Method:** It computes `diameter * (g * rho_fluid * |rho_particle - rho_fluid| / mu^2)^(1/3)`.

**Sources:** written out in docs/methods/numbers.md#dimensionless_diameter (definition in this repository).

**More detail:** The result is the cube root of the Archimedes number. The code scales the factors by powers of 2 before the root, so large and small inputs do not overflow.

**How it fits:** Give the result to [`ferguson_church_dimensionless_velocity`](#ferguson_church_dimensionless_velocity). [`archimedes_number`](#archimedes_number) is the cube of this number.

### `dimensionlessVelocity`

**In plain words:** Turns a particle speed into the dimensionless velocity `v*` that settling laws use. The sign of the speed does not matter.

**Inputs:**
- `velocity`: particle speed, in m/s. It must be finite; the sign is ignored.
- `rhoParticle`: particle density, in kg/m^3. It must be more than 0.
- `rhoFluid`: fluid density, in kg/m^3. It must be more than 0.
- `mu`: fluid viscosity, in Pa s. It must be more than 0.
- `g`: gravity, in m/s^2. It must be more than 0.

**Result:** The dimensionless velocity (no unit).

**It fails when:**
- An input is not finite, or the density, viscosity or gravity is 0 or less (`InvalidInput`).
- The two densities are equal, or the result is too large (`NoValue`).

**Method:** It computes `|velocity| * (rho_fluid^2 / (g * mu * |rho_particle - rho_fluid|))^(1/3)`.

**Sources:** written out in docs/methods/numbers.md#dimensionless_velocity (definition in this repository).

**More detail:** The result is 0 for a speed of 0. Equal densities give no buoyant weight, so the number is not defined and the function returns `NoValue`.

**How it fits:** It is the speed counterpart of [`dimensionless_diameter`](#dimensionless_diameter); compare it with the result of [`ferguson_church_dimensionless_velocity`](#ferguson_church_dimensionless_velocity).

### `dragCoefficient`

**In plain words:** Gives the drag coefficient with the law that you choose. Use it when the law is a setting of your program.

**Inputs:**
- `law`: the drag law (`DragLaw`). Some laws carry a sphericity or other shape values.
- `re`: the particle Reynolds number (no unit). It must be more than 0 and in the range of the law.

**Result:** The drag coefficient `Cd` (no unit).

**It fails when:**
- An input is not valid for the law (`InvalidInput`).
- An input is outside the range of the law (`OutOfRange`).

**Method:** It calls the function of the law that you choose.

**Sources:** written out in docs/methods/law.md#drag_coefficient (definition in this repository).

**More detail:** The type `DragLaw` has one value for each drag correlation of the library. Some values carry shape numbers, such as the [sphericity](https://en.wikipedia.org/wiki/Sphericity). The function calls the correlation that you choose, with the same arithmetic and the same errors, so you can keep the law as a setting of your program. Example: `DragLaw::Stokes` with `re = 0.5` gives 48. `DragLaw::re_max` gives the upper limit of a law. The type also holds laws that this page does not describe.

**How it fits:** Each law is one of the functions in the sections [Drag of a sphere](#drag-of-a-sphere) and [Drag of a non-spherical particle](#drag-of-a-non-spherical-particle). To get a speed, use [`settling_velocity`](#settling_velocity).

### `ergunMinimumFluidizationReynolds`

**In plain words:** Tells you at which flow the bed starts to float, when you know the grain shape and the bed voidage.

**Inputs:**
- `ar`: the Archimedes number (no unit). It must be finite and 0 or more.
- `voidage`: the empty part of the bed at that point (no unit). It must be more than 0 and less than 1.
- `sphericity`: how close the grain is to a sphere (no unit). It must be more than 0 and at most 1.

**Result:** The Reynolds number at minimum fluidization (no unit).

**It fails when:**
- An input is not finite or is out of its limits (`InvalidInput`).

**Method:** It solves the Ergun balance between the weight of the bed and the pressure drop.

**Sources:** Ergun, S. (1952), Fluid flow through packed columns. Gap: the cited work was not read (read: none, locator missing). Method: docs/methods/fluidization.md#ergun_minimum_fluidization_reynolds.

**More detail:** At minimum [fluidization](https://en.wikipedia.org/wiki/Fluidization) the pressure drop of the bed equals the weight of the grains, per unit of area. With the [Ergun equation](https://en.wikipedia.org/wiki/Ergun_equation), this gives `Ar = 150 * (1 - e) / (p^2 * e^3) * Re + 1.75 / (p * e^3) * Re^2`, where `e` is the [voidage](https://en.wikipedia.org/wiki/Porosity) at that point and `p` is the [sphericity](https://en.wikipedia.org/wiki/Sphericity). The function solves this quadratic equation for `Re`. The result is `Re_mf = rho_fluid * U_mf * diameter / mu`, so the speed is `U_mf = Re_mf * mu / (rho_fluid * diameter)`. Example: `Ar = 614`, `voidage = 0.5` and `sphericity = 1` give `Re = 1`.

**How it fits:** Compute `ar` with [`archimedes_number`](#archimedes_number). If you do not know the voidage, use a fit that needs only `Ar`: [`wen_yu_minimum_fluidization_reynolds`](#wen_yu_minimum_fluidization_reynolds), [`chitester_minimum_fluidization_reynolds`](#chitester_minimum_fluidization_reynolds) or [`grace_minimum_fluidization_reynolds`](#grace_minimum_fluidization_reynolds).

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

**Method:** It adds a viscous term and an inertial term (the Ergun equation).

**Sources:** Ergun, S. (1952), Fluid flow through packed columns. Gap: the cited work was not read (read: none, locator missing). Method: docs/methods/packed_bed.md#ergun_pressure_gradient.

**More detail:** The [Ergun equation](https://en.wikipedia.org/wiki/Ergun_equation) gives the pressure lost for each metre of a [packed bed](https://en.wikipedia.org/wiki/Packed_bed). With `m = 1 - voidage`, the formula is `(m / voidage^3) * (velocity / diameter) * (150 * mu * m / diameter + 1.75 * rho_fluid * velocity)`. The first term is the viscous loss, which grows with the speed. The second is the inertial loss, which grows with the square of the speed. The equation has no range limit in this crate. For a grain that is not round, use the sphericity times the diameter of the sphere of the same volume as `diameter`.

**How it fits:** The inverse is [`ergun_superficial_velocity`](#ergun_superficial_velocity). For other correlations, see [`kta_pressure_gradient`](#kta_pressure_gradient) and [`kozeny_carman_pressure_gradient`](#kozeny_carman_pressure_gradient). The Reynolds number of the bed is in [`packed_bed_reynolds_number`](#packed_bed_reynolds_number).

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

**Method:** It solves the Ergun equation for the speed.

**Sources:** written out in docs/methods/packed_bed.md#ergun_superficial_velocity (derived in this repository).

**More detail:** This function reverses [`ergun_pressure_gradient`](#ergun_pressure_gradient): you give the pressure drop per metre that you allow, and it gives the [superficial velocity](https://en.wikipedia.org/wiki/Superficial_velocity). The [Ergun equation](https://en.wikipedia.org/wiki/Ergun_equation) is a quadratic equation in the speed (`a * v^2 + b * v = gradient`), and the function takes its positive root. The code takes `b` out of the root, so a small gradient does not lose digits. A gradient of 0 gives a speed of 0.

**How it fits:** It is the inverse of [`ergun_pressure_gradient`](#ergun_pressure_gradient). Use the result in [`packed_bed_reynolds_number`](#packed_bed_reynolds_number) to see the flow regime.

### `expandedBedVoidage`

**In plain words:** Tells you how open a bed of particles becomes when fluid flows up through it at a given speed.

**Inputs:**
- `velocity`: the upward fluid speed, in m/s. It must be finite and 0 or more.
- `vTerminal`: the speed of one particle alone, in m/s. It must be more than 0.
- `n`: the exponent (no unit). It must be more than 0.

**Result:** The voidage (no unit).

**It fails when:**
- An input is not finite or is out of its limits (`InvalidInput`).
- `velocity` is above `v_terminal` (`NoValue`).

**Method:** It reverses the hindered settling formula: the voidage is the speed ratio to the power 1 over `n`.

**Sources:** written out in docs/methods/hindered.md#expanded_bed_voidage (derived in this repository).

**More detail:** When fluid flows up through a bed of particles, the bed expands until the upward speed equals the <abbr title="Hindered settling: the slower fall of a particle when many other particles are close to it.">hindered settling</abbr> speed. This function reverses `v = v_terminal * voidage^n`: `voidage = (velocity / v_terminal)^(1 / n)`. If `velocity` is above `v_terminal`, the particles leave with the fluid, and the function gives `NoValue`. Example: `velocity = 0.5`, `v_terminal = 2` and `n = 2` give a voidage of 0.5.

**How it fits:** Find `n` with one of the exponent functions, for example [`richardson_zaki_exponent`](#richardson_zaki_exponent). It is the reverse of [`hindered_settling_velocity`](#hindered_settling_velocity).

### `fergusonChurchDimensionlessVelocity`

**In plain words:** Gives the dimensionless settling velocity of a grain from its dimensionless diameter, with the law of Ferguson and Church.

**Inputs:**
- `dStar`: the dimensionless diameter (no unit). It must be finite and 0 or more.
- `c1`: the viscous constant (no unit). It must be more than 0. The usual value is 18.
- `c2`: the shape constant (no unit). It must be more than 0. The usual values are 0.4 (smooth spheres), 1.0 (natural grains) and 1.2 (angular grains).

**Result:** The dimensionless velocity `w*` (no unit). It is 0 for `d_star` 0.

**It fails when:**
- An input is not finite, `c1` or `c2` is 0 or less, or `d_star` is below 0 (`InvalidInput`).
- The result is not finite (`NoValue`).

**Method:** It computes `d_star^2 / (c1 + sqrt(0.75 * c2 * d_star^3))` from the two scaled terms of the viscous and the inertial regime.

**Sources:** no source is named yet. Gap: source not yet in the register; no source text was read. Method: docs/methods/numbers.md#ferguson_church_dimensionless_velocity.

**More detail:** For a small grain the viscous term decides and the result is `d_star^2 / c1`. For a large grain the inertial term decides. The code combines the smaller term with the larger one, so it does not overflow.

**How it fits:** Get `d_star` from [`dimensionless_diameter`](#dimensionless_diameter). Turn the result back into a speed with the definition in [`dimensionless_velocity`](#dimensionless_velocity).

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
- The result is too large for the number type (`NoValue`).

**Method:** It uses a published curve fit for isometric particles.

**Sources:** Ganser, G. H. (1993), A rational approach to drag prediction of spherical and nonspherical particles. Powder Technology 77(2), 143-152. Gap: the cited work was not read (read: none, locator missing). Method: docs/methods/drag_shape.md#ganser_drag_coefficient.

**More detail:** The [sphericity](https://en.wikipedia.org/wiki/Sphericity) is the surface of the sphere of the same volume divided by the surface of the grain, and `Re` uses the diameter of that sphere. Ganser's fit is for isometric grains (about equal size in all directions). It scales `Re` and `Cd` with two shape factors, one for the slow-flow range and one for the fast-flow range. For a sphere (sphericity 1) both factors are 1. The function accepts `Re` up to 1e5 and a sphericity from 0.1 to 1.

**How it fits:** For another shape fit, see [`haider_levenspiel_shape_drag_coefficient`](#haider_levenspiel_shape_drag_coefficient). To use it inside [`settling_velocity`](#settling_velocity), choose `DragLaw::Ganser`.

### `garsideAlDibouniExponent`

**In plain words:** Gives the exponent for the slowdown of a crowd of particles, with the method of Garside and Al-Dibouni.

**Inputs:**
- `re`: the particle Reynolds number (no unit). It must be finite and 0 or more.

**Result:** The exponent `n` (no unit).

**It fails when:**
- `re` is not finite or is negative (`InvalidInput`).

**Method:** It uses the published Garside and Al-Dibouni fit.

**Sources:** Garside, J.; Al-Dibouni, M. R. (1977), Velocity-Voidage Relationships for Fluidization and Sedimentation in Solid-Liquid Systems. Industrial & Engineering Chemistry Process Design and Development 16(2), 206-214. Gap: the cited work was not read (read: none, locator missing). Method: docs/methods/hindered.md#garside_al_dibouni_exponent.

**More detail:** This is the <abbr title="Hindered settling: the slower fall of a particle when many other particles are close to it.">hindered settling</abbr> exponent `n` for `v = v_terminal * voidage^n`. With `a = 0.1 * re^0.9`, the formula is `n = (5.1 + 2.7 * a) / (1 + a)`. At `re = 0` it gives 5.1, and for a large `re` it falls toward 2.7. `re` is the Reynolds number of one particle at its terminal velocity.

**How it fits:** Use the result in [`hindered_settling_velocity`](#hindered_settling_velocity) or [`expanded_bed_voidage`](#expanded_bed_voidage). Compare with [`richardson_zaki_exponent`](#richardson_zaki_exponent) and [`rowe_exponent`](#rowe_exponent).

### `graceMinimumFluidizationReynolds`

**In plain words:** Tells you at which flow the bed starts to float, with the fit of Grace. You only need the Archimedes number.

**Inputs:**
- `ar`: the Archimedes number (no unit). It must be finite and 0 or more.

**Result:** The Reynolds number at minimum fluidization (no unit).

**It fails when:**
- `ar` is not finite or is negative (`InvalidInput`).

**Method:** It uses a published curve fit.

**Sources:** Grace, J. R. (1982), Handbook of Multiphase Systems. Gap: the cited work was not read (read: none, locator missing). Method: docs/methods/fluidization.md#grace_minimum_fluidization_reynolds.

**More detail:** This is a [curve fit](https://en.wikipedia.org/wiki/Curve_fitting) of the fit of Grace for the [fluidization](https://en.wikipedia.org/wiki/Fluidization) point of a bed, with the form `Re_mf = sqrt(c1^2 + c2 * Ar) - c1`, `c1 = 27.2` and `c2 = 0.0408`. The code writes the same value as `c2 * Ar / (sqrt(c1^2 + c2 * Ar) + c1)`, which does not lose digits when `Ar` is small. The result is `Re_mf = rho_fluid * U_mf * diameter / mu`, so the speed is `U_mf = Re_mf * mu / (rho_fluid * diameter)`.

**How it fits:** Compute `ar` with [`archimedes_number`](#archimedes_number). Other fits with the same input are [`wen_yu_minimum_fluidization_reynolds`](#wen_yu_minimum_fluidization_reynolds) and [`chitester_minimum_fluidization_reynolds`](#chitester_minimum_fluidization_reynolds). If you know the voidage and the sphericity, use [`ergun_minimum_fluidization_reynolds`](#ergun_minimum_fluidization_reynolds).

### `hadamardRybczynskiDragCoefficient`

**In plain words:** Gives the drag coefficient of a drop or bubble in slow flow.

**Inputs:**
- `re`: Reynolds number (no unit). It must be more than 0 and at most 1.
- `viscosityRatio`: inner viscosity divided by outer viscosity (no unit). It must be finite and 0 or more.

**Result:** The drag coefficient (no unit): the factor of `Hadamard_Rybczynski_Factor` times `24 / re`.

**It fails when:**
- An input is not finite or outside its range (`InvalidInput`).
- `re` is above 1 (`OutOfRange`).
- The result is not finite (`NoValue`).

**Example:** With `re` 0.1 and `viscosity_ratio` 0.5, the result is `186.666666666667`.

**How it fits:** It uses [`hadamard_rybczynski_factor`](#hadamard_rybczynski_factor) and [`stokes_drag_coefficient`](#stokes_drag_coefficient).

### `hadamardRybczynskiFactor`

**In plain words:** Tells how much a drop or bubble with a fluid inside drags less than a solid sphere of the same size.

**Inputs:**
- `viscosityRatio`: inner viscosity divided by outer viscosity (no unit). It must be finite and 0 or more.

**Result:** The factor (no unit), from 2/3 for a bubble to 1 for a solid sphere.

**It fails when:**
- `viscosity_ratio` is not finite or is below 0 (`InvalidInput`).
- The result is not finite (`NoValue`).

**Method:** It computes `(2/3 + k) / (1 + k)` for the viscosity ratio `k`.

**Sources:** written out in docs/methods/drag_shape.md#hadamard_rybczynski_factor (derived in this repository).

**More detail:** The Hadamard-Rybczynski factor multiplies the Stokes drag of a sphere. A large ratio gives 1: the drop acts like a solid sphere.

**How it fits:** Give the result to the Hadamard-Rybczynski drag coefficient. For a solid sphere, use [`stokes_drag_coefficient`](#stokes_drag_coefficient).

### `hadamardRybczynskiTerminalVelocity`

**In plain words:** Tells you how fast a drop or bubble rises or falls at its steady speed in slow flow.

**Inputs:**
- `diameter`: diameter, in m. It must be more than 0.
- `rhoParticle`: density of the drop, in kg/m^3. It must be more than 0.
- `rhoFluid`: density of the fluid, in kg/m^3. It must be more than 0.
- `mu`: viscosity of the fluid, in Pa s. It must be more than 0.
- `muParticle`: viscosity inside the drop, in Pa s. It must be finite and 0 or more.
- `g`: gravity, in m/s^2. It must be more than 0.

**Result:** The speed, in m/s. It is a magnitude and is 0 for equal densities. A ratio `mu_particle / mu` that overflows gives the solid-sphere limit (factor 1).

**It fails when:**
- An input is not finite or outside its range (`InvalidInput`).
- The Reynolds number of the particle is above 1 (`OutOfRange`).
- The result is not finite (`NoValue`).

**Example:** With `diameter` 1e-4, `rho_particle` 1000.01, `rho_fluid` 1000, `mu` 1e-3, `mu_particle` 1e-6 and `g` 9.81, the result is `8.17091862205947e-8`.

**How it fits:** For a solid sphere, use [`stokes_terminal_velocity`](#stokes_terminal_velocity).

### `haiderLevenspielDragCoefficient`

**In plain words:** Gives the drag on a sphere with the sphere form of the Haider and Levenspiel fit.

**Inputs:**
- `re`: the particle Reynolds number (no unit). It must be finite, more than 0, and at most 2.6e5.

**Result:** The drag coefficient `Cd` (no unit).

**It fails when:**
- `re` is not finite, or is 0 or less (`InvalidInput`).
- `re` is above 2.6e5 (`OutOfRange`). The crate does not go outside the range of the method.
- The result is too large for the number type (`NoValue`).

**Method:** It uses a published curve fit of measured data.

**Sources:** Haider, A.; Levenspiel, O. (1989), Drag coefficient and terminal velocity of spherical and nonspherical particles. Powder Technology 58(1), 63-70. Gap: the cited work was not read (read: none, locator missing). Method: docs/methods/drag_curve.md#haider_levenspiel_drag_coefficient.

**More detail:** This is the sphere form of a [curve fit](https://en.wikipedia.org/wiki/Curve_fitting) of the standard drag curve. With `s = 24 / Re`, the formula is `Cd = s * (1 + 0.1806 * Re^0.6459) + 0.4251 * Re / (Re + 6880.95)`. The function accepts `Re` up to 2.6e5 (`HAIDER_LEVENSPIEL_RE_MAX`). The code writes the last term in a form that does not overflow in single precision for a small `Re`.

**How it fits:** For a grain that is not round, use [`haider_levenspiel_shape_drag_coefficient`](#haider_levenspiel_shape_drag_coefficient), which has the same authors and takes the sphericity. For other fits of the sphere curve, see [`clift_gauvin_drag_coefficient`](#clift_gauvin_drag_coefficient) and [`morrison_drag_coefficient`](#morrison_drag_coefficient).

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
- The result is too large for the number type (`NoValue`).

**Method:** It uses a published curve fit that has the sphericity as a parameter.

**Sources:** Haider, A.; Levenspiel, O. (1989), Drag coefficient and terminal velocity of spherical and nonspherical particles. Powder Technology 58(1), 63-70. Gap: the cited work was not read (read: none, locator missing). Method: docs/methods/drag_shape.md#haider_levenspiel_shape_drag_coefficient.

**More detail:** The [sphericity](https://en.wikipedia.org/wiki/Sphericity) is the surface of the sphere of the same volume divided by the surface of the grain. It is 1 for a sphere and smaller for any other shape. Here `Re` uses the diameter of that equal-volume sphere. The formula is `Cd = 24 / Re * (1 + A * Re^B) + C * Re / (Re + D)`, where `A`, `B`, `C` and `D` are fixed functions of the sphericity. The function accepts `Re` up to 2.6e5 and a sphericity from 0.026 to 1.

**How it fits:** For a sphere (sphericity 1), compare [`haider_levenspiel_drag_coefficient`](#haider_levenspiel_drag_coefficient). For a grain with about equal size in all directions, [`ganser_drag_coefficient`](#ganser_drag_coefficient) is another choice. Use the result in [`terminal_velocity`](#terminal_velocity) through [`drag_coefficient`](#drag_coefficient).

### `hinderedSettlingVelocity`

**In plain words:** Tells you how fast a particle settles in a crowd, when you know how fast it settles alone.

**Inputs:**
- `vTerminal`: the speed of one particle alone, in m/s. It must be finite.
- `voidage`: the part of the volume that is fluid (no unit). It must be more than 0 and at most 1.
- `n`: the exponent from one of the exponent functions (no unit). It must be 0 or more.

**Result:** The hindered speed, in m/s.

**It fails when:**
- An input is not finite or is out of its limits (`InvalidInput`).

**Method:** It multiplies the single-particle speed by the voidage to the power `n`.

**Sources:** Richardson, J. F.; Zaki, W. N. (1954), The sedimentation of a suspension of uniform spheres under conditions of viscous flow. Chemical Engineering Science 3(2), 65-73. Gap: the cited work was not read (read: none, locator missing). Method: docs/methods/hindered.md#hindered_settling_velocity.

**More detail:** A crowd of particles settles slower than one particle, because the fluid that is pushed aside must flow up between them. The rule is `v = v_terminal * voidage^n`, where the [voidage](https://en.wikipedia.org/wiki/Porosity) is the fluid part of the volume. At a voidage of 1 the result is `v_terminal`. The function keeps the sign of `v_terminal`. Example: `v_terminal = -2`, `voidage = 0.5` and `n = 2` give -0.5.

**How it fits:** Find `v_terminal` with [`stokes_terminal_velocity`](#stokes_terminal_velocity) or [`terminal_velocity`](#terminal_velocity), and `n` with [`richardson_zaki_exponent`](#richardson_zaki_exponent), [`garside_al_dibouni_exponent`](#garside_al_dibouni_exponent) or [`rowe_exponent`](#rowe_exponent). [`expanded_bed_voidage`](#expanded_bed_voidage) reverses this rule.

### `khanRichardsonDragCoefficient`

**In plain words:** Gives the drag on a sphere with a short formula by Khan and Richardson.

**Inputs:**
- `re`: the particle Reynolds number (no unit). It must be finite, more than 0, and at most 1e5.

**Result:** The drag coefficient `Cd` (no unit).

**It fails when:**
- `re` is not finite, or is 0 or less (`InvalidInput`).
- `re` is above 1e5 (`OutOfRange`). The crate does not go outside the range of the method.
- The result is too large for the number type (`NoValue`).

**Method:** It uses a published explicit curve fit.

**Sources:** Khan, A. R.; Richardson, J. F. (1987), The resistance to motion of a solid sphere in a fluid. Chemical Engineering Communications 62(1-6), 135-150. Gap: the cited work was not read (read: none, locator missing). Method: docs/methods/drag_simple.md#khan_richardson_drag_coefficient.

**More detail:** This is an explicit [curve fit](https://en.wikipedia.org/wiki/Curve_fitting) for a sphere: `Cd = (2.49 * Re^-0.328 + 0.34 * Re^0.067)^3.18`. It has no separate Stokes term. The function accepts `Re` up to 1e5 (`KHAN_RICHARDSON_RE_MAX`).

**How it fits:** It is one of the short formulas, with [`cheng_drag_coefficient`](#cheng_drag_coefficient), [`swamee_ojha_drag_coefficient`](#swamee_ojha_drag_coefficient) and [`rouse_drag_coefficient`](#rouse_drag_coefficient).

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

**Method:** It uses the Kozeny-Carman equation, which holds for slow flow.

**Sources:** no source is named yet. Gap: source not yet in the register; no source text was read. Method: docs/methods/packed_bed.md#kozeny_carman_pressure_gradient.

**More detail:** The [Kozeny-Carman equation](https://en.wikipedia.org/wiki/Kozeny%E2%80%93Carman_equation) gives the pressure loss per metre of a [packed bed](https://en.wikipedia.org/wiki/Packed_bed) in slow, smooth flow: `(m / voidage^3) * (velocity / diameter) * (180 * mu * m / diameter)`, with `m = 1 - voidage`. It has only the viscous term. The function accepts a bed Reynolds number up to 10 (`KOZENY_CARMAN_RE_MAX`) and gives `OutOfRange` above it. Example: for `Re' = 8` the doc test gives a gradient of 180.

**How it fits:** For faster flow, use [`ergun_pressure_gradient`](#ergun_pressure_gradient), which adds the inertial term. The range is checked with [`packed_bed_reynolds_number`](#packed_bed_reynolds_number).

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

**Method:** It uses the KTA correlation.

**Sources:** no source is named yet. Gap: source not yet in the register; no source text was read. Method: docs/methods/packed_bed.md#kta_pressure_gradient.

**More detail:** This is the pressure loss per metre of a [packed bed](https://en.wikipedia.org/wiki/Packed_bed) from the KTA correlation. First it computes the bed Reynolds number `Re'`. With `psi = 160 / Re' + 3 * Re'^-0.1`, the result is `psi * (m / voidage^3) * (rho_fluid * velocity) * (velocity / diameter)`, with `m = 1 - voidage`. The function accepts a [voidage](https://en.wikipedia.org/wiki/Porosity) from 0.36 to 0.42 and an `Re'` from 1 to 1e5, and gives `OutOfRange` outside them.

**How it fits:** Compare with [`ergun_pressure_gradient`](#ergun_pressure_gradient), which has no range limit, and [`kozeny_carman_pressure_gradient`](#kozeny_carman_pressure_gradient) for slow flow. It uses [`packed_bed_reynolds_number`](#packed_bed_reynolds_number) to check the range.

### `morrisonDragCoefficient`

**In plain words:** Gives the drag on a sphere for the widest range of the sphere fits of this library.

**Inputs:**
- `re`: the particle Reynolds number (no unit). It must be finite, more than 0, and at most 1e6.

**Result:** The drag coefficient `Cd` (no unit).

**It fails when:**
- `re` is not finite, or is 0 or less (`InvalidInput`).
- `re` is above 1e6 (`OutOfRange`). The crate does not go outside the range of the method.
- The result is too large for the number type (`NoValue`).

**Method:** It uses a published curve fit of measured data.

**Sources:** Morrison, F. A. (2013), An Introduction to Fluid Mechanics. Cambridge University Press. Gap: the cited work was not read (read: none, locator missing). Method: docs/methods/drag_curve.md#morrison_drag_coefficient.

**More detail:** This is a [curve fit](https://en.wikipedia.org/wiki/Curve_fitting) with four terms, and it covers the widest range of the sphere fits of this library: `Re` up to 1e6 (`MORRISON_RE_MAX`). With `s = 24 / Re` and `x = Re / 263000`, the formula is `Cd = s + 2.6 * (Re / 5) / (1 + (Re / 5)^1.52) + 0.411 * x^0.06 / (1 + x^8) + Re^0.8 / 461000`. The four terms together follow the standard drag curve, also around the [drag crisis](https://en.wikipedia.org/wiki/Drag_crisis).

**How it fits:** Use it when `Re` is above the range of [`clift_gauvin_drag_coefficient`](#clift_gauvin_drag_coefficient) (3e5). [`drag_coefficient`](#drag_coefficient) can call it with `DragLaw::Morrison`.

### `oseenDragCoefficient`

**In plain words:** Gives the drag on a sphere for slow flow, a little more exact than the Stokes value.

**Inputs:**
- `re`: the particle Reynolds number (no unit). It must be finite, more than 0, and at most 5.

**Result:** The drag coefficient `Cd` (no unit).

**It fails when:**
- `re` is not finite, or is 0 or less (`InvalidInput`).
- `re` is above 5 (`OutOfRange`). The crate does not go outside the range of the method.
- The result is too large for the number type (`NoValue`).

**Method:** It is the Stokes value with one correction term.

**Sources:** no source is named yet. Gap: source not yet in the register; no source text was read. Method: docs/methods/drag_basic.md#oseen_drag_coefficient.

**More detail:** Oseen added a first correction for the push of the fluid's inertia to the Stokes law. The result is `Cd = 24 / Re * (1 + 3 * Re / 16)`, which is the same as `24 / Re + 4.5`. The function accepts `Re` up to 5 (`OSEEN_RE_MAX`). Example: `Re = 4` gives `Cd = 10.5`.

**How it fits:** It is the next step after [`stokes_drag_coefficient`](#stokes_drag_coefficient). For a larger `Re`, use [`schiller_naumann_drag_coefficient`](#schiller_naumann_drag_coefficient).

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
- An input is not finite, or a positive input is 0 or less (`InvalidInput`).
- `voidage` is 0 or less, or 1 or more (`InvalidInput`).
- The result is too large for the number type (`NoValue`).

**Method:** It takes the particle Reynolds number and divides it by one minus the voidage.

**Sources:** written out in docs/methods/numbers.md#packed_bed_reynolds_number (definition in this repository).

**More detail:** This is the [Reynolds number](https://en.wikipedia.org/wiki/Reynolds_number) of the flow between the grains of a [packed bed](https://en.wikipedia.org/wiki/Packed_bed). It is the particle Reynolds number divided by one minus the [voidage](https://en.wikipedia.org/wiki/Porosity): `rho_fluid * |velocity| * diameter / (mu * (1 - voidage))`. Use the [superficial velocity](https://en.wikipedia.org/wiki/Superficial_velocity), that is the speed in the empty tube, and not the faster speed in the gaps between grains. The function ignores the sign of `velocity`. A `voidage` of 1 is not valid.

**How it fits:** The pressure-drop functions [`kta_pressure_gradient`](#kta_pressure_gradient) and [`kozeny_carman_pressure_gradient`](#kozeny_carman_pressure_gradient) use this number to check their ranges. For one single particle, use [`particle_reynolds_number`](#particle_reynolds_number).

### `particleReynoldsNumber`

**In plain words:** Tells you if the flow around a moving particle is smooth or turbulent. You need it before you pick a drag law.

**Inputs:**
- `velocity`: speed of the particle against the fluid, in m/s. It must be finite.
- `diameter`: particle diameter, in m. It must be more than 0.
- `rhoFluid`: fluid density, in kg/m^3. It must be more than 0.
- `mu`: fluid viscosity, in Pa s. It must be more than 0.

**Result:** The Reynolds number `Re` (no unit).

**It fails when:**
- An input is not finite, or a positive input is 0 or less (`InvalidInput`).
- The result is too large for the number type (`NoValue`).

**Method:** It multiplies density, speed and diameter, and divides by the viscosity.

**Sources:** written out in docs/methods/numbers.md#particle_reynolds_number (definition in this repository).

**More detail:** The [Reynolds number](https://en.wikipedia.org/wiki/Reynolds_number) compares the push of the fluid's own motion with the drag from its viscosity. A value below about 1 means slow, smooth flow around the particle. A big value means turbulent flow. The formula is `rho_fluid * |velocity| * diameter / mu`, with the [dynamic viscosity](https://en.wikipedia.org/wiki/Dynamic_viscosity) `mu` in Pa s (not the kinematic viscosity). The function ignores the sign of `velocity`, and a speed of 0 gives 0.

**How it fits:** Give the result to a drag function such as [`stokes_drag_coefficient`](#stokes_drag_coefficient) or [`schiller_naumann_drag_coefficient`](#schiller_naumann_drag_coefficient). For a bed of grains, use [`packed_bed_reynolds_number`](#packed_bed_reynolds_number) instead.

### `richardsonZakiExponent`

**In plain words:** Gives the exponent that tells how strongly a crowd of particles slows the settling. It also counts the effect of the tube wall.

**Inputs:**
- `re`: the particle Reynolds number (no unit). It must be finite and 0 or more.
- `wallRatio`: particle diameter divided by tube diameter (no unit). It must be 0 or more and less than 1.

**Result:** The exponent `n` (no unit).

**It fails when:**
- `re` or `wall_ratio` is not finite or is out of its limits (`InvalidInput`).

**Method:** It uses the published Richardson and Zaki fit.

**Sources:** Richardson, J. F.; Zaki, W. N. (1954), The sedimentation of a suspension of uniform spheres under conditions of viscous flow. Chemical Engineering Science 3(2), 65-73. Gap: the cited work was not read (read: none, locator missing). Method: docs/methods/hindered.md#richardson_zaki_exponent.

**More detail:** In a crowd, each particle settles slower than a single one: `v = v_terminal * voidage^n` (see [`hindered_settling_velocity`](#hindered_settling_velocity)). This function gives the exponent `n` from the <abbr title="Richardson and Zaki: two researchers who fitted the slowdown of settling particles to measured data.">Richardson and Zaki</abbr> fit. `re` is the Reynolds number of one particle at its terminal velocity, and `wall_ratio` is the particle diameter over the tube diameter. The fit has five pieces: for `re` below 0.2, `n = 4.65 + 19.5 * wall_ratio`; below 1, `(4.35 + 17.5 * wall_ratio) * re^-0.03`; below 200, `(4.45 + 18 * wall_ratio) * re^-0.1`; below 500, `4.45 * re^-0.1`; and at 500 or more, 2.39. For `re` of 200 or more the wall ratio has no effect.

**How it fits:** Use the result as `n` in [`hindered_settling_velocity`](#hindered_settling_velocity) or [`expanded_bed_voidage`](#expanded_bed_voidage). [`garside_al_dibouni_exponent`](#garside_al_dibouni_exponent) and [`rowe_exponent`](#rowe_exponent) are other fits, without a wall term.

### `rouseDragCoefficient`

**In plain words:** Gives the drag on a sphere with the simple formula that Rouse proposed.

**Inputs:**
- `re`: the particle Reynolds number (no unit). It must be finite, more than 0, and at most 2e5.

**Result:** The drag coefficient `Cd` (no unit).

**It fails when:**
- `re` is not finite, or is 0 or less (`InvalidInput`).
- `re` is above 2e5 (`OutOfRange`). The crate does not go outside the range of the method.
- The result is too large for the number type (`NoValue`).

**Method:** It uses a published explicit curve fit.

**Sources:** Rouse, H. (1938), Fluid Mechanics for Hydraulic Engineers. Gap: the cited work was not read (read: none, locator missing). Method: docs/methods/drag_simple.md#rouse_drag_coefficient.

**More detail:** This is a very short explicit formula: `Cd = 24 / Re + 3 / sqrt(Re) + 0.34`. The first term is the [Stokes' law](https://en.wikipedia.org/wiki/Stokes%27_law) term. The function accepts `Re` up to 2e5 (`ROUSE_RE_MAX`). A batch version exists for slices of values.

**How it fits:** Use [`rouse_drag_coefficient_batch`](#rouse_drag_coefficient_batch) for many values at once. For a more exact fit, see [`clift_gauvin_drag_coefficient`](#clift_gauvin_drag_coefficient) or [`morrison_drag_coefficient`](#morrison_drag_coefficient).

### `roweExponent`

**In plain words:** Gives the exponent for the slowdown of a crowd of particles, with the method of Rowe.

**Inputs:**
- `re`: the particle Reynolds number (no unit). It must be finite and 0 or more.

**Result:** The exponent `n` (no unit).

**It fails when:**
- `re` is not finite or is negative (`InvalidInput`).

**Method:** It uses the published Rowe fit.

**Sources:** Rowe, P. N. (1987), A convenient empirical equation for estimation of the Richardson-Zaki exponent. Chemical Engineering Science 42(11), 2795-2796. Gap: the cited work was not read (read: none, locator missing). Method: docs/methods/hindered.md#rowe_exponent.

**More detail:** This is the <abbr title="Hindered settling: the slower fall of a particle when many other particles are close to it.">hindered settling</abbr> exponent `n` for `v = v_terminal * voidage^n`. With `b = re^0.75`, the formula is `n = (4.7 + 0.41 * b) / (1 + 0.175 * b)`. At `re = 0` it gives 4.7, and for a large `re` it moves toward 0.41 / 0.175, about 2.34. `re` is the Reynolds number of one particle at its terminal velocity.

**How it fits:** Use the result in [`hindered_settling_velocity`](#hindered_settling_velocity) or [`expanded_bed_voidage`](#expanded_bed_voidage). Compare with [`richardson_zaki_exponent`](#richardson_zaki_exponent) and [`garside_al_dibouni_exponent`](#garside_al_dibouni_exponent).

### `schillerNaumannDragCoefficient`

**In plain words:** Gives the drag on a sphere for flow from slow up to fast but not yet chaotic. It is a good default for many sand and droplet jobs.

**Inputs:**
- `re`: the particle Reynolds number (no unit). It must be finite, more than 0, and at most 1000.

**Result:** The drag coefficient `Cd` (no unit).

**It fails when:**
- `re` is not finite, or is 0 or less (`InvalidInput`).
- `re` is above 1000 (`OutOfRange`). The crate does not go outside the range of the method.
- The result is too large for the number type (`NoValue`).

**Method:** It is the Stokes value with a correction for faster flow.

**Sources:** no source is named yet. Gap: source not yet in the register; no source text was read. Method: docs/methods/drag_basic.md#schiller_naumann_drag_coefficient.

**More detail:** This is a [curve fit](https://en.wikipedia.org/wiki/Curve_fitting) of measured drag on spheres: `Cd = 24 / Re * (1 + 0.15 * Re^0.687)`. For a very small `Re` the correction term vanishes and the value is the [Stokes' law](https://en.wikipedia.org/wiki/Stokes%27_law) value. The function accepts `Re` up to 1000 (`SCHILLER_NAUMANN_RE_MAX`). Example: `Re = 100` gives `Cd` of about 1.0917.

**How it fits:** It is the default pick when `Re` can be up to 1000. For slower flow, [`stokes_drag_coefficient`](#stokes_drag_coefficient) is simpler. For faster flow, use [`clift_gauvin_drag_coefficient`](#clift_gauvin_drag_coefficient) or [`morrison_drag_coefficient`](#morrison_drag_coefficient).

### `settlingVelocity`

**In plain words:** Tells you how fast a particle falls at a steady speed, with the drag law that you choose.

**Inputs:**
- `law`: the drag law (`DragLaw`). Some laws carry a sphericity or other shape values. The type lists the laws that this function accepts.
- `diameter`: particle diameter, in m. It must be more than 0.
- `rhoParticle`: particle density, in kg/m^3. It must be more than 0.
- `rhoFluid`: fluid density, in kg/m^3. It must be more than 0.
- `mu`: fluid viscosity, in Pa s. It must be more than 0.
- `g`: gravity, in m/s^2. It must be more than 0.

**Result:** The steady speed, in m/s.

**It fails when:**
- An input is not valid (`InvalidInput`), for example a `diameter`, `rho_particle`, `rho_fluid`, `mu` or `g` that is not more than 0, or not finite, or a sphericity outside `(0, 1]` for a shape law.
- The answer is outside the range of the law (`OutOfRange`), for example when the terminal Reynolds number is above the limit of the law.

**Method:** It runs the terminal velocity solver with the drag function of the law.

**Sources:** written out in docs/methods/law.md#settling_velocity (definition in this repository).

**More detail:** This function finds the [terminal velocity](https://en.wikipedia.org/wiki/Terminal_velocity) of a particle with the drag law that you choose. It takes the `Ar` from the physical inputs and the upper limit `Re` from `DragLaw::re_max`. Then it runs [`terminal_reynolds_number`](#terminal_reynolds_number) with the drag function of the law and returns `Re * mu / (rho_fluid * diameter)`. The result is a magnitude. If the answer is above the range of the law, the function gives `OutOfRange`. Example: the Stokes law with a `Re` of 0.25 gives 1/128 m/s.

**How it fits:** It is [`terminal_velocity`](#terminal_velocity) with the drag law as a setting. For slow flow, [`stokes_terminal_velocity`](#stokes_terminal_velocity) is a closed formula. [`drag_coefficient`](#drag_coefficient) uses the same `DragLaw` values.

### `stokesDragCoefficient`

**In plain words:** Gives the drag on a sphere when the flow is very slow and smooth. Use it for tiny particles in a thick fluid.

**Inputs:**
- `re`: the particle Reynolds number (no unit). It must be finite, more than 0, and at most 1.

**Result:** The drag coefficient `Cd` (no unit).

**It fails when:**
- `re` is not finite, or is 0 or less (`InvalidInput`).
- `re` is above 1 (`OutOfRange`). The crate does not go outside the range of the method.
- The result is too large for the number type (`NoValue`).

**Method:** It divides 24 by the Reynolds number.

**Sources:** written out in docs/methods/drag_basic.md#stokes_drag_coefficient (derived in this repository).

**More detail:** [Stokes' law](https://en.wikipedia.org/wiki/Stokes%27_law) gives the drag on a sphere in very slow, smooth flow: `Cd = 24 / Re`. The drag force is then `Cd * (pi * d^2 / 4) * (rho_fluid * v^2 / 2)`. The function accepts `Re` up to 1 (`STOKES_RE_MAX`) and gives `OutOfRange` above it. Example: `Re = 0.5` gives `Cd = 48`.

**How it fits:** For `Re` above 1, use [`oseen_drag_coefficient`](#oseen_drag_coefficient) (up to 5) or [`schiller_naumann_drag_coefficient`](#schiller_naumann_drag_coefficient) (up to 1000). [`stokes_terminal_velocity`](#stokes_terminal_velocity) is built on this law.

### `stokesNumber`

**In plain words:** Tells you how well a particle follows the flow: the ratio of its stopping time to a flow time.

**Inputs:**
- `velocity`: flow speed, in m/s. It must be finite; the sign is ignored.
- `diameter`: particle diameter, in m. It must be more than 0.
- `rhoParticle`: particle density, in kg/m^3. It must be more than 0.
- `mu`: fluid viscosity, in Pa s. It must be more than 0.
- `length`: length of the flow, in m. It must be more than 0.

**Result:** The Stokes number (no unit): `rho_particle * diameter^2 * |velocity| / (18 * mu * length)`.

**It fails when:**
- An input is outside its range or not finite (`InvalidInput`).
- The result is not finite (`NoValue`).

**Example:** With `velocity` 0.1, `diameter` 1e-5, `rho_particle` 2650, `mu` 1e-3 and `length` 0.01, the result is `1.47222222222222e-4`.

**How it fits:** Use it with [`stokes_relaxation_time`](#stokes_relaxation_time) to judge if a particle follows the flow.

### `stokesRelaxationTime`

**In plain words:** Tells you how long a particle needs to adjust to a new fluid speed. A short time means that it follows the fluid fast.

**Inputs:**
- `diameter`: particle diameter, in m. It must be more than 0.
- `rhoParticle`: particle density, in kg/m^3. It must be more than 0.
- `mu`: fluid viscosity, in Pa s. It must be more than 0.

**Result:** The relaxation time `tau`, in s.

**It fails when:**
- An input is not finite, or is 0 or less (`InvalidInput`).

**Method:** It uses the Stokes formula: density times diameter squared, divided by 18 times the viscosity.

**Sources:** written out in docs/methods/transient.md#stokes_relaxation_time (definition in this repository).

**More detail:** The relaxation time `tau` is the time scale of the change of speed of a sphere under the [Stokes' law](https://en.wikipedia.org/wiki/Stokes%27_law): `tau = rho_particle * diameter^2 / (18 * mu)`. After the time `tau`, the speed has moved 63 % of the way to its new value (see [exponential decay](https://en.wikipedia.org/wiki/Exponential_decay)). The model has no added-mass force and no history force. Example: a 0.1 mm sand grain (2650 kg/m^3) in water has `tau` of about 1.5 ms.

**How it fits:** Give `tau` to [`stokes_transient_velocity`](#stokes_transient_velocity) or [`stokes_transient_distance`](#stokes_transient_distance). For the final speed, use [`stokes_terminal_velocity`](#stokes_terminal_velocity).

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
- An input is not finite, or is 0 or less (`InvalidInput`).
- The particle Reynolds number of the answer is above 1 (`OutOfRange`, named `diameter`).

**Method:** It uses the Stokes formula: gravity times diameter squared times the density difference, divided by 18 times the viscosity.

**Sources:** written out in docs/methods/terminal.md#stokes_terminal_velocity (derived in this repository).

**More detail:** This is the closed formula of the [Stokes' law](https://en.wikipedia.org/wiki/Stokes%27_law) for the [terminal velocity](https://en.wikipedia.org/wiki/Terminal_velocity): `v = g * diameter^2 * |rho_particle - rho_fluid| / (18 * mu)`. It holds for slow flow only. If the particle Reynolds number of the answer is above 1, the function gives `OutOfRange`. Example: the result 1/128 m/s has `Re = 0.25`. Example: a 0.1 mm sand grain in water falls at about 0.009 m/s.

**How it fits:** If `Re` can be above 1, use [`terminal_velocity`](#terminal_velocity) or [`settling_velocity`](#settling_velocity). [`stokes_relaxation_time`](#stokes_relaxation_time) tells how fast the particle reaches this speed.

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

**Method:** It adds up the speed over time in closed form.

**Sources:** written out in docs/methods/transient.md#stokes_transient_distance (derived in this repository).

**More detail:** This is the sum (integral) of the speed of [`stokes_transient_velocity`](#stokes_transient_velocity) over time, in closed form: `x = v_terminal * time + (v0 - v_terminal) * tau * (1 - exp(-time / tau))`. It measures the signed displacement from the start, not the path length, so it can be negative. At `time = 0` the result is 0. The model has no added-mass force and no history force.

**How it fits:** Get `tau` from [`stokes_relaxation_time`](#stokes_relaxation_time) and `v_terminal` from [`stokes_terminal_velocity`](#stokes_terminal_velocity). For the speed at the same time, use [`stokes_transient_velocity`](#stokes_transient_velocity).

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

**Method:** The speed moves from `v0` to `v_terminal` with an exponential decay.

**Sources:** written out in docs/methods/transient.md#stokes_transient_velocity (derived in this repository).

**More detail:** The model is `dv/dt = (v_terminal - v) / tau`, with `v(0) = v0`. Its solution is [exponential decay](https://en.wikipedia.org/wiki/Exponential_decay) toward the steady speed: `v = v0 * exp(-time / tau) + v_terminal * (1 - exp(-time / tau))`. Velocities are signed, so use the same positive direction for `v0` and `v_terminal`. At `time = 0` the result is `v0`. `tau` must be more than 0, even at `time = 0`.

**How it fits:** Get `tau` from [`stokes_relaxation_time`](#stokes_relaxation_time) and `v_terminal` from [`stokes_terminal_velocity`](#stokes_terminal_velocity). For the distance covered, use [`stokes_transient_distance`](#stokes_transient_distance).

### `swameeOjhaDragCoefficient`

**In plain words:** Gives the drag on a sphere with a short formula by Swamee and Ojha.

**Inputs:**
- `re`: the particle Reynolds number (no unit). It must be finite, more than 0, and at most 1.5e5.

**Result:** The drag coefficient `Cd` (no unit).

**It fails when:**
- `re` is not finite, or is 0 or less (`InvalidInput`).
- `re` is above 1.5e5 (`OutOfRange`). The crate does not go outside the range of the method.
- The result is too large for the number type (`NoValue`).

**Method:** It uses a published explicit curve fit.

**Sources:** Swamee, P. K.; Ojha, C. S. P. (1991), Drag Coefficient and Fall Velocity of nonspherical particles. Journal of Hydraulic Engineering 117(5), 660-667. Gap: the cited work was not read (read: none, locator missing). Method: docs/methods/drag_simple.md#swamee_ojha_drag_coefficient.

**More detail:** This is an explicit [curve fit](https://en.wikipedia.org/wiki/Curve_fitting) for a sphere. The published form is `Cd = 0.5 * [16 * ((24/Re)^1.6 + (130/Re)^0.72)^2.5 + ((40000/Re)^2 + 1)^-0.25]^0.25`. The code computes the same value in a rearranged form, so that a tiny `Re` does not overflow in single precision. The function accepts `Re` up to 1.5e5 (`SWAMEE_OJHA_RE_MAX`).

**How it fits:** It is one of the short formulas, with [`cheng_drag_coefficient`](#cheng_drag_coefficient), [`khan_richardson_drag_coefficient`](#khan_richardson_drag_coefficient) and [`rouse_drag_coefficient`](#rouse_drag_coefficient).

### `terminalReynoldsNumber`

**In plain words:** Finds the Reynolds number of a particle that falls at its steady speed. Use it when you pick the drag law yourself.

**Inputs:**
- `ar`: the Archimedes number (no unit). It must be finite and 0 or more.
- `reMax`: the largest Reynolds number that your drag law accepts (no unit). It must be finite and more than 0.
- `drag`: your drag function. It takes `Re` and gives `Cd`, or an error.

**Result:** The Reynolds number at the steady speed (no unit).

**It fails when:**
- `ar` or `re_max` is not valid (`InvalidInput`).
- The answer is above `re_max` (`OutOfRange`).
- Your drag function gives an error. The function passes that error on.

**Method:** It solves the balance of gravity and drag by bracketing and bisection.

**Sources:** written out in docs/methods/terminal.md#terminal_reynolds_number (derived in this repository).

**More detail:** A particle that falls at its [terminal velocity](https://en.wikipedia.org/wiki/Terminal_velocity) has a balance of forces: gravity (less buoyancy) equals drag. In dimensionless form, the balance is `Cd(Re) * Re^2 = 4 * Ar / 3`, with the [Archimedes number](https://en.wikipedia.org/wiki/Archimedes_number) `Ar`. The function finds the `Re` that solves this. It first brackets the root and then halves the bracket (the [bisection method](https://en.wikipedia.org/wiki/Bisection_method)), with at most 200 steps. A zero `Ar` gives `Re = 0` without a call of `drag`. The drag law must have `Cd >= 24 / Re` and an increasing `Cd * Re^2`, as the laws of this crate have.

**How it fits:** Compute `ar` with [`archimedes_number`](#archimedes_number). Give a drag function and its range limit, for example [`schiller_naumann_drag_coefficient`](#schiller_naumann_drag_coefficient) with 1000. Then [`terminal_velocity`](#terminal_velocity) turns the result into a speed.

### `terminalVelocity`

**In plain words:** Tells you how fast a particle falls at a steady speed in a fluid, with the drag law that you give. Use it for sand in water, dust in air and similar jobs.

**Inputs:**
- `diameter`: particle diameter, in m. It must be more than 0.
- `rhoParticle`: particle density, in kg/m^3. It must be more than 0.
- `rhoFluid`: fluid density, in kg/m^3. It must be more than 0.
- `mu`: fluid viscosity, in Pa s. It must be more than 0.
- `g`: gravity, in m/s^2. It must be more than 0.
- `reMax`: the largest Reynolds number that your drag law accepts (no unit). It must be more than 0.
- `drag`: your drag function. It takes `Re` and gives `Cd`, or an error.

**Result:** The steady speed, in m/s.

**It fails when:**
- An input is not finite, or is 0 or less (`InvalidInput`).
- The answer is above `re_max` (`OutOfRange`).
- Your drag function gives an error. The function passes that error on.

**Method:** It finds the Reynolds number from the force balance, then turns it into a speed.

**Sources:** written out in docs/methods/terminal.md#terminal_velocity (derived in this repository).

**More detail:** The [terminal velocity](https://en.wikipedia.org/wiki/Terminal_velocity) is the steady speed at which gravity (less buoyancy) and drag are equal. The function gets `Ar` from the physical inputs, solves for `Re` with [`terminal_reynolds_number`](#terminal_reynolds_number), and returns `Re * mu / (rho_fluid * diameter)`. The result is a magnitude: the particle moves down when it is heavier than the fluid and up when it is lighter, and equal densities give 0. Example: with the Stokes law, a `Re` of 0.25 gives 1/128 m/s.

**How it fits:** For slow flow, [`stokes_terminal_velocity`](#stokes_terminal_velocity) is a one-step formula. To pick a built-in law with a setting, use [`settling_velocity`](#settling_velocity). For the speed before the steady state, see [`stokes_transient_velocity`](#stokes_transient_velocity).

### `wenYuMinimumFluidizationReynolds`

**In plain words:** Tells you at which flow the bed starts to float, with the fit of Wen and Yu. You only need the Archimedes number.

**Inputs:**
- `ar`: the Archimedes number (no unit). It must be finite and 0 or more.

**Result:** The Reynolds number at minimum fluidization (no unit).

**It fails when:**
- `ar` is not finite or is negative (`InvalidInput`).

**Method:** It uses a published curve fit.

**Sources:** Wen, C. Y.; Yu, Y. H. (1966), A generalized method for predicting the minimum fluidization velocity. AIChE Journal 12(3), 610-612. Gap: the cited work was not read (read: none, locator missing). Method: docs/methods/fluidization.md#wen_yu_minimum_fluidization_reynolds.

**More detail:** This is a [curve fit](https://en.wikipedia.org/wiki/Curve_fitting) of the fit of Wen and Yu for the [fluidization](https://en.wikipedia.org/wiki/Fluidization) point of a bed, with the form `Re_mf = sqrt(c1^2 + c2 * Ar) - c1`, `c1 = 33.7` and `c2 = 0.0408`. The code writes the same value as `c2 * Ar / (sqrt(c1^2 + c2 * Ar) + c1)`, which does not lose digits when `Ar` is small. The result is `Re_mf = rho_fluid * U_mf * diameter / mu`, so the speed is `U_mf = Re_mf * mu / (rho_fluid * diameter)`.

**How it fits:** Compute `ar` with [`archimedes_number`](#archimedes_number). Other fits with the same input are [`chitester_minimum_fluidization_reynolds`](#chitester_minimum_fluidization_reynolds) and [`grace_minimum_fluidization_reynolds`](#grace_minimum_fluidization_reynolds). If you know the voidage and the sphericity, use [`ergun_minimum_fluidization_reynolds`](#ergun_minimum_fluidization_reynolds).

<!-- functions:end -->

## Release notes

No release yet.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-fluid-particles/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-fluid-particles/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
