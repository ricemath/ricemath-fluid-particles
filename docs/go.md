# Pure Go package

`go/` ports every public Rust function to package `fluidparticles`, using only the standard library and no cgo.
## Status

| Part | Content | Status |
|---|---|---|
| 1 | Module, float helpers, errors, fixture reader | done |
| 2 | Dimensionless numbers | done |
| 3 | Sphere drag correlations | done |
| 4 | Shape drag and terminal velocity | done |
| 5 | Hindered settling and wall factors | done |
| 6 | Packed beds and fluidization | done |
| 7 | Drag law dispatch and transient settling | done |
| 8 | Document, checked examples, README | done |
| 9 | cgo package | done |

## Use

Use Go 1.24 or newer. Module path: `ricemath.com/fluid-particles`; package: `fluidparticles`. No third-party module is required. Install it from the module proxy. See [go/README.md](../go/README.md).

```sh
go get ricemath.com/fluid-particles@latest
```

```go
import fluidparticles "ricemath.com/fluid-particles"
```

`Float` is the type set `~float32 | ~float64`, supporting both precisions and named types with those underlying types. Infer the precision from arguments or specify it, as in `StokesDragCoefficient[float32]`.

## API

Each numerical function returns `(T, error)`; check the error before using the result. Arguments follow Rust, except callbacks come last in `TerminalReynoldsNumber(ar, reMax, drag)` and `TerminalVelocity(diameter, rhoParticle, rhoFluid, mu, g, reMax, drag)`. A callback `func(T) (T, error)` must supply Cd >= 24/Re and increasing Cd Re² up to `reMax`; its errors propagate.

Use consistent units per call. SI inputs: diameter, height and length in m; velocity in m/s; density in kg/m³; dynamic viscosity in Pa s; gravity in m/s²; time and relaxation time in s; pressure gradient in Pa/m. Reynolds and Archimedes numbers, dimensionless diameter and velocity, Stokes number, Cd, voidage, sphericity, shape ratios, wall factors and exponents are dimensionless (`1`). Terminal velocities are magnitudes. See `src/` and `spec/` for input domains and ranges; errors replace extrapolation.

| Rust function | Go function | Result unit (SI) |
|---|---|---|
| `particle_reynolds_number` | `ParticleReynoldsNumber` | 1 |
| `basset_history_force` | `BassetHistoryForce` | N |
| `particle_trajectory_step` | `ParticleTrajectoryStep` | state `[x, y, vx, vy]` (m, m, m/s, m/s) |
| `packed_bed_reynolds_number` | `PackedBedReynoldsNumber` | 1 |
| `archimedes_number` | `ArchimedesNumber` | 1 |
| `dimensionless_diameter` | `DimensionlessDiameter` | 1 |
| `dimensionless_velocity` | `DimensionlessVelocity` | 1 |
| `stokes_number` | `StokesNumber` | 1 |
| `ferguson_church_dimensionless_velocity` | `FergusonChurchDimensionlessVelocity` | 1 |
| `stokes_drag_coefficient` | `StokesDragCoefficient` | 1 |
| `oseen_drag_coefficient` | `OseenDragCoefficient` | 1 |
| `schiller_naumann_drag_coefficient` | `SchillerNaumannDragCoefficient` | 1 |
| `clift_gauvin_drag_coefficient` | `CliftGauvinDragCoefficient` | 1 |
| `haider_levenspiel_drag_coefficient` | `HaiderLevenspielDragCoefficient` | 1 |
| `morrison_drag_coefficient` | `MorrisonDragCoefficient` | 1 |
| `almedeij_drag_coefficient` | `AlmedeijDragCoefficient` | 1 |
| `ceylan_drag_coefficient` | `CeylanDragCoefficient` | 1 |
| `cheng_drag_coefficient` | `ChengDragCoefficient` | 1 |
| `khan_richardson_drag_coefficient` | `KhanRichardsonDragCoefficient` | 1 |
| `swamee_ojha_drag_coefficient` | `SwameeOjhaDragCoefficient` | 1 |
| `rouse_drag_coefficient` | `RouseDragCoefficient` | 1 |
| `engelund_hansen_drag_coefficient` | `EngelundHansenDragCoefficient` | 1 |
| `graf_drag_coefficient` | `GrafDragCoefficient` | 1 |
| `mikhailov_freire_drag_coefficient` | `MikhailovFreireDragCoefficient` | 1 |
| `hadamard_rybczynski_factor` | `HadamardRybczynskiFactor` | 1 |
| `hadamard_rybczynski_drag_coefficient` | `HadamardRybczynskiDragCoefficient` | 1 |
| `hadamard_rybczynski_terminal_velocity` | `HadamardRybczynskiTerminalVelocity` | m/s |
| `haider_levenspiel_shape_drag_coefficient` | `HaiderLevenspielShapeDragCoefficient` | 1 |
| `ganser_drag_coefficient` | `GanserDragCoefficient` | 1 |
| `holzer_sommerfeld_drag_coefficient` | `HolzerSommerfeldDragCoefficient` | 1 |
| `tran_cong_drag_coefficient` | `TranCongDragCoefficient` | 1 |
| `terminal_reynolds_number` | `TerminalReynoldsNumber` | 1 |
| `terminal_velocity` | `TerminalVelocity` | m/s |
| `stokes_terminal_velocity` | `StokesTerminalVelocity` | m/s |
| `stokes_relaxation_time` | `StokesRelaxationTime` | s |
| `stokes_transient_velocity` | `StokesTransientVelocity` | m/s |
| `stokes_transient_distance` | `StokesTransientDistance` | m |
| `richardson_zaki_exponent` | `RichardsonZakiExponent` | 1 |
| `garside_al_dibouni_exponent` | `GarsideAlDibouniExponent` | 1 |
| `rowe_exponent` | `RoweExponent` | 1 |
| `hindered_settling_velocity` | `HinderedSettlingVelocity` | m/s |
| `expanded_bed_voidage` | `ExpandedBedVoidage` | 1 |
| `francis_wall_factor` | `FrancisWallFactor` | 1 |
| `haberman_sayre_wall_factor` | `HabermanSayreWallFactor` | 1 |
| `munroe_wall_factor` | `MunroeWallFactor` | 1 |
| `di_felice_wall_factor` | `DiFeliceWallFactor` | 1 |
| `ergun_pressure_gradient` | `ErgunPressureGradient` | Pa/m |
| `kta_pressure_gradient` | `KtaPressureGradient` | Pa/m |
| `kozeny_carman_pressure_gradient` | `KozenyCarmanPressureGradient` | Pa/m |
| `ergun_superficial_velocity` | `ErgunSuperficialVelocity` | m/s |
| `wen_yu_voidage_inertial` | `WenYuVoidageInertial` | 1 |
| `wen_yu_voidage_viscous` | `WenYuVoidageViscous` | 1 |
| `fluidized_bed_pressure_drop` | `FluidizedBedPressureDrop` | Pa |
| `bed_height_at_voidage` | `BedHeightAtVoidage` | m |
| `ergun_minimum_fluidization_reynolds` | `ErgunMinimumFluidizationReynolds` | 1 |
| `wen_yu_minimum_fluidization_reynolds` | `WenYuMinimumFluidizationReynolds` | 1 |
| `chitester_minimum_fluidization_reynolds` | `ChitesterMinimumFluidizationReynolds` | 1 |
| `grace_minimum_fluidization_reynolds` | `GraceMinimumFluidizationReynolds` | 1 |
| `richardson_minimum_fluidization_reynolds` | `RichardsonMinimumFluidizationReynolds` | 1 |
| `saxena_vogel_minimum_fluidization_reynolds` | `SaxenaVogelMinimumFluidizationReynolds` | 1 |
| `babu_minimum_fluidization_reynolds` | `BabuMinimumFluidizationReynolds` | 1 |
| `thonglimp_minimum_fluidization_reynolds` | `ThonglimpMinimumFluidizationReynolds` | 1 |
| `drag_coefficient` | `DragCoefficient` | 1 |
| `settling_velocity` | `SettlingVelocity` | m/s |

| Rust type or error variant | Go name | Meaning |
|---|---|---|
| `Float` | `Float` | Supported floating-point type set |
| `DragLaw<T>` | `DragLaw[T]` | Selected correlation and shape parameters |
| Drag law enum discriminant | `DragLawKind` | Correlation selector |
| `Error` | `error` | Error return; nil on success |
| `Error::InvalidInput` | `InvalidInputError`, `ErrInvalidInput` | Invalid physical input |
| `Error::OutOfRange` | `OutOfRangeError`, `ErrOutOfRange` | Outside the correlation range |
| `Error::NoValue` | `NoValueError`, `ErrNoValue` | No finite result |
| `Error::NoConvergence` | `NoConvergenceError`, `ErrNoConvergence` | Solver step limit |

`Version` is the core crate version. `DragLaw[T]` has fields `Kind`, `Sphericity`, `CrosswiseSphericity`, `DiameterRatio` and `Circularity`. Its zero value selects Stokes; `ReMax()` returns the inclusive Reynolds limit, or zero for an unknown kind. Kinds use `DragLaw` followed by the Rust variant name; constructors use `New` followed by that name and `DragLaw`, such as `DragLawStokes` and `NewStokesDragLaw[float64]()`. Constructors defer validation until evaluation.

Shape constructors take sphericity (`NewGanserDragLaw`, `NewHaiderLevenspielShapeDragLaw`), sphericity and crosswise sphericity (`NewHolzerSommerfeldDragLaw`), or diameter ratio and circularity (`NewTranCongDragLaw`). Other constructors take no arguments and need an explicit type argument.

## Errors

Use `errors.Is` with the four sentinels, including errors wrapped with `%w`. Use `errors.As` to obtain a pointer to the detail type. Strings preserve the Rust `Display` texts:

| Sentinel | Detail type | Fields | Text |
|---|---|---|---|
| `ErrInvalidInput` | `*InvalidInputError` | `Name`, `Reason` | `invalid input {name}: {reason}` |
| `ErrOutOfRange` | `*OutOfRangeError` | `Name`, `Reason` | `out of range {name}: {reason}` |
| `ErrNoValue` | `*NoValueError` | `Reason` | `no value: {reason}` |
| `ErrNoConvergence` | `*NoConvergenceError` | `Reason` | `no convergence: {reason}` |

Inputs are checked in argument order; the first invalid input supplies `Name` and `Reason`. Each call returns its own error, with no stored error state.

## Results and bits

Go functions take the steps of the Rust code, but results are not guaranteed bit-identical: Go's `math` transcendental functions use different algorithms from `libm`, and Go computes `float32` transcendental operations in `float64` before rounding back. Results can differ in the last bits.

Go tests hold every result within its fixture row's tolerance, using the same bounds as Rust tests: route O uses `|y-o| <= k * eps * scale`; route X includes the independent-reference difference `|x-o|`. Products feeding a sum are written `T(x*y) + z` so no architecture fuses them into an FMA.

## Tests

Go tests replay `tests/fixtures/values.tsv` and `values_f32.tsv`, plus supplemental `tests/data/` tables `settling_numbers`, `drag_more_curve`, `drag_more_simple`, `drag_more_shape`, `fluid_sphere`, `wall_factor`, `bed_voidage`, and `fluidization_more` (each `.tsv` and `_f32.tsv`). They check reference bounds, monotonicity, input errors, limits and inverse relations.

`TestEveryRustFunctionHasAGoFunction` checks all 62 ports; `TestDocsGoNamesEveryFunction` checks their document names. `TestDocsGoHoldsTheExample` checks marked source and output, naming the document line on output mismatch. Focused command from the repository root:

```sh
cd go && go test -race -run 'Example|Docs' -v ./...
```

Run the full gate with `nice -n 10 tools/gate.sh`. Its Go steps use `GOTOOLCHAIN=local GOPROXY=off GOWORK=off GOFLAGS=`. From the root:

```sh
gofumpt -l go
goimports -l go
cd go
go build ./...
go vet ./...
staticcheck ./...
golangci-lint run --config .golangci.yml ./...
CGO_ENABLED=1 go test -race -count=1 ./...
CGO_ENABLED=1 go test -run '^$' -bench . -benchtime 1x ./...
for pair in linux/arm64 darwin/arm64 windows/amd64 js/wasm linux/s390x; do
    CGO_ENABLED=0 GOOS=${pair%/*} GOARCH=${pair#*/} go build ./...
done
CGO_ENABLED=0 GOOS=linux GOARCH=s390x go vet ./...
```

Formatting commands must print nothing. Optional tools print `SKIPPED` when unavailable. The lint configuration is `go/.golangci.yml`. Without a C compiler, the gate runs ordinary tests with `CGO_ENABLED=0` and skips race detection. Cross builds include big-endian linux/s390x and do not execute target tests. The gate checks there is no `require` directive or `go.sum`.

## Example

[`go/example_test.go`](../go/example_test.go) contains five executable examples, using each function's first successful `values.tsv` row and the first `InvalidInput:velocity` row for the error example. Values print to 10 significant digits; Go checks every `// Output:` block.

These marked blocks run inside example functions, with imports `errors`, `fmt`, `math` and `fluidparticles` as above:

```go
value, err := fluidparticles.StokesDragCoefficient[float64](1e-38)
if err != nil {
	fmt.Printf("error: %v\n", err)
	return
}
fmt.Printf("Stokes Cd: %.10g\n", value)
```

```go
_, err := fluidparticles.ParticleReynoldsNumber[float64](math.NaN(), 0.001, 1000.0, 0.001)
fmt.Printf("Invalid input: %t\n", errors.Is(err, fluidparticles.ErrInvalidInput))
var detail *fluidparticles.InvalidInputError
if errors.As(err, &detail) {
	fmt.Printf("Field: %s; reason: %s\n", detail.Name, detail.Reason)
}
```

<!-- expected output of go/example_test.go -->
```text
Stokes Cd: 2.4e+39
Invalid input: true
Field: velocity; reason: must be finite
```

## Uncertainty calls

See also the guide [Numbers with an uncertainty](https://github.com/ricemath/ricemath-fluid-particles/blob/main/docs/guide/numbers-with-an-uncertainty.md).

Each in-scope function has a `U` call for one measured input set and a `Propagate` call for the value, standard deviation and gradient. Use a plain call when you have no standard deviations; plain calls do not change. A `U` call returns the same nominal value as the plain call, with the same bits, and adds a first-order `StdDev`. `NewMeasured(value, stdDev)` rejects a negative, infinite or NaN standard deviation.

| Plain call | Equivalent `U` call |
|---|---|
| `StokesDragCoefficient[float64](0.5)` | `StokesDragCoefficientU(measured)`, with `measured` from `NewMeasured(0.5, 0.01)` |

The marked block below runs as `ExampleStokesDragCoefficientU` in `go/example_test.go`; the plain and `U` calls are side by side.

```go
plain, err := fluidparticles.StokesDragCoefficient[float64](0.5)
if err != nil {
	fmt.Printf("error: %v\n", err)
	return
}
measured, err := fluidparticles.NewMeasured(0.5, 0.01)
if err != nil {
	fmt.Printf("error: %v\n", err)
	return
}
result, err := fluidparticles.StokesDragCoefficientU(measured)
if err != nil {
	fmt.Printf("error: %v\n", err)
	return
}
fmt.Printf("Plain Cd: %.10g\n", plain)
fmt.Printf("U Cd: %.10g +/- %.10g\n", result.Value, result.StdDev)
fmt.Printf("Same bits: %t\n", math.Float64bits(plain) == math.Float64bits(result.Value))
```

```text
Plain Cd: 48
U Cd: 48 +/- 0.96
Same bits: true
```

### Functions with an uncertainty form

Plain call and uncertainty call for each function; `Propagate` takes `[]T` values, standard deviations and a correlation matrix (`nil` means identity).

<!-- go-uncertain:start (tools/gen_go_uncertain_docs.py) -->

| Function | Plain call | Call with an uncertainty | Call with a gradient |
|---|---|---|---|
| `AlmedeijDragCoefficient` | `AlmedeijDragCoefficient[float64](re)` | `AlmedeijDragCoefficientU(m1)`, each `mN` from `NewMeasured(value, stdDev)` | `AlmedeijDragCoefficientPropagate(values, stdDevs, nil)` |
| `ArchimedesNumber` | `ArchimedesNumber[float64](diameter, rhoParticle, rhoFluid, mu, g)` | `ArchimedesNumberU(m1, m2, m3, m4, m5)`, each `mN` from `NewMeasured(value, stdDev)` | `ArchimedesNumberPropagate(values, stdDevs, nil)` |
| `BabuMinimumFluidizationReynolds` | `BabuMinimumFluidizationReynolds[float64](ar)` | `BabuMinimumFluidizationReynoldsU(m1)`, each `mN` from `NewMeasured(value, stdDev)` | `BabuMinimumFluidizationReynoldsPropagate(values, stdDevs, nil)` |
| `BedHeightAtVoidage` | `BedHeightAtVoidage[float64](height0, voidage0, voidage)` | `BedHeightAtVoidageU(m1, m2, m3)`, each `mN` from `NewMeasured(value, stdDev)` | `BedHeightAtVoidagePropagate(values, stdDevs, nil)` |
| `BubbleDragCoefficientTomiyamaClean` | `BubbleDragCoefficientTomiyamaClean[float64](re, eotvos)` | `BubbleDragCoefficientTomiyamaCleanU(m1, m2)`, each `mN` from `NewMeasured(value, stdDev)` | `BubbleDragCoefficientTomiyamaCleanPropagate(values, stdDevs, nil)` |
| `BubbleDragCoefficientTomiyamaContaminated` | `BubbleDragCoefficientTomiyamaContaminated[float64](re, eotvos)` | `BubbleDragCoefficientTomiyamaContaminatedU(m1, m2)`, each `mN` from `NewMeasured(value, stdDev)` | `BubbleDragCoefficientTomiyamaContaminatedPropagate(values, stdDevs, nil)` |
| `CeylanDragCoefficient` | `CeylanDragCoefficient[float64](re)` | `CeylanDragCoefficientU(m1)`, each `mN` from `NewMeasured(value, stdDev)` | `CeylanDragCoefficientPropagate(values, stdDevs, nil)` |
| `ChengDragCoefficient` | `ChengDragCoefficient[float64](re)` | `ChengDragCoefficientU(m1)`, each `mN` from `NewMeasured(value, stdDev)` | `ChengDragCoefficientPropagate(values, stdDevs, nil)` |
| `ChitesterMinimumFluidizationReynolds` | `ChitesterMinimumFluidizationReynolds[float64](ar)` | `ChitesterMinimumFluidizationReynoldsU(m1)`, each `mN` from `NewMeasured(value, stdDev)` | `ChitesterMinimumFluidizationReynoldsPropagate(values, stdDevs, nil)` |
| `CliftGauvinDragCoefficient` | `CliftGauvinDragCoefficient[float64](re)` | `CliftGauvinDragCoefficientU(m1)`, each `mN` from `NewMeasured(value, stdDev)` | `CliftGauvinDragCoefficientPropagate(values, stdDevs, nil)` |
| `DaviesTaylorBubbleVelocity` | `DaviesTaylorBubbleVelocity[float64](curvatureRadius, g)` | `DaviesTaylorBubbleVelocityU(m1, m2)`, each `mN` from `NewMeasured(value, stdDev)` | `DaviesTaylorBubbleVelocityPropagate(values, stdDevs, nil)` |
| `DiFeliceWallFactor` | `DiFeliceWallFactor[float64](re, wallRatio)` | `DiFeliceWallFactorU(m1, m2)`, each `mN` from `NewMeasured(value, stdDev)` | `DiFeliceWallFactorPropagate(values, stdDevs, nil)` |
| `DimensionlessDiameter` | `DimensionlessDiameter[float64](diameter, rhoParticle, rhoFluid, mu, g)` | `DimensionlessDiameterU(m1, m2, m3, m4, m5)`, each `mN` from `NewMeasured(value, stdDev)` | `DimensionlessDiameterPropagate(values, stdDevs, nil)` |
| `DimensionlessVelocity` | `DimensionlessVelocity[float64](velocity, rhoParticle, rhoFluid, mu, g)` | `DimensionlessVelocityU(m1, m2, m3, m4, m5)`, each `mN` from `NewMeasured(value, stdDev)` | `DimensionlessVelocityPropagate(values, stdDevs, nil)` |
| `DistortedDragCoefficientIshiiZuber` | `DistortedDragCoefficientIshiiZuber[float64](eotvos)` | `DistortedDragCoefficientIshiiZuberU(m1)`, each `mN` from `NewMeasured(value, stdDev)` | `DistortedDragCoefficientIshiiZuberPropagate(values, stdDevs, nil)` |
| `EngelundHansenDragCoefficient` | `EngelundHansenDragCoefficient[float64](re)` | `EngelundHansenDragCoefficientU(m1)`, each `mN` from `NewMeasured(value, stdDev)` | `EngelundHansenDragCoefficientPropagate(values, stdDevs, nil)` |
| `EotvosNumber` | `EotvosNumber[float64](diameter, rhoParticle, rhoFluid, surfaceTension, g)` | `EotvosNumberU(m1, m2, m3, m4, m5)`, each `mN` from `NewMeasured(value, stdDev)` | `EotvosNumberPropagate(values, stdDevs, nil)` |
| `ErgunMinimumFluidizationReynolds` | `ErgunMinimumFluidizationReynolds[float64](ar, voidage, sphericity)` | `ErgunMinimumFluidizationReynoldsU(m1, m2, m3)`, each `mN` from `NewMeasured(value, stdDev)` | `ErgunMinimumFluidizationReynoldsPropagate(values, stdDevs, nil)` |
| `ErgunPressureGradient` | `ErgunPressureGradient[float64](diameter, voidage, velocity, rhoFluid, mu)` | `ErgunPressureGradientU(m1, m2, m3, m4, m5)`, each `mN` from `NewMeasured(value, stdDev)` | `ErgunPressureGradientPropagate(values, stdDevs, nil)` |
| `ErgunSuperficialVelocity` | `ErgunSuperficialVelocity[float64](diameter, voidage, gradient, rhoFluid, mu)` | `ErgunSuperficialVelocityU(m1, m2, m3, m4, m5)`, each `mN` from `NewMeasured(value, stdDev)` | `ErgunSuperficialVelocityPropagate(values, stdDevs, nil)` |
| `ExpandedBedVoidage` | `ExpandedBedVoidage[float64](velocity, vTerminal, n)` | `ExpandedBedVoidageU(m1, m2, m3)`, each `mN` from `NewMeasured(value, stdDev)` | `ExpandedBedVoidagePropagate(values, stdDevs, nil)` |
| `FergusonChurchDimensionlessVelocity` | `FergusonChurchDimensionlessVelocity[float64](dStar, c1, c2)` | `FergusonChurchDimensionlessVelocityU(m1, m2, m3)`, each `mN` from `NewMeasured(value, stdDev)` | `FergusonChurchDimensionlessVelocityPropagate(values, stdDevs, nil)` |
| `FluidizedBedPressureDrop` | `FluidizedBedPressureDrop[float64](height, voidage, rhoParticle, rhoFluid, g)` | `FluidizedBedPressureDropU(m1, m2, m3, m4, m5)`, each `mN` from `NewMeasured(value, stdDev)` | `FluidizedBedPressureDropPropagate(values, stdDevs, nil)` |
| `FrancisWallFactor` | `FrancisWallFactor[float64](wallRatio)` | `FrancisWallFactorU(m1)`, each `mN` from `NewMeasured(value, stdDev)` | `FrancisWallFactorPropagate(values, stdDevs, nil)` |
| `GanserDragCoefficient` | `GanserDragCoefficient[float64](re, sphericity)` | `GanserDragCoefficientU(m1, m2)`, each `mN` from `NewMeasured(value, stdDev)` | `GanserDragCoefficientPropagate(values, stdDevs, nil)` |
| `GarsideAlDibouniExponent` | `GarsideAlDibouniExponent[float64](re)` | `GarsideAlDibouniExponentU(m1)`, each `mN` from `NewMeasured(value, stdDev)` | `GarsideAlDibouniExponentPropagate(values, stdDevs, nil)` |
| `GraceMinimumFluidizationReynolds` | `GraceMinimumFluidizationReynolds[float64](ar)` | `GraceMinimumFluidizationReynoldsU(m1)`, each `mN` from `NewMeasured(value, stdDev)` | `GraceMinimumFluidizationReynoldsPropagate(values, stdDevs, nil)` |
| `GraceTerminalVelocity` | `GraceTerminalVelocity[float64](diameter, rhoParticle, rhoFluid, mu, surfaceTension, g)` | `GraceTerminalVelocityU(m1, m2, m3, m4, m5, m6)`, each `mN` from `NewMeasured(value, stdDev)` | `GraceTerminalVelocityPropagate(values, stdDevs, nil)` |
| `GrafDragCoefficient` | `GrafDragCoefficient[float64](re)` | `GrafDragCoefficientU(m1)`, each `mN` from `NewMeasured(value, stdDev)` | `GrafDragCoefficientPropagate(values, stdDevs, nil)` |
| `GravityYieldNumber` | `GravityYieldNumber[float64](yieldStress, diameter, rhoParticle, rhoFluid, g)` | `GravityYieldNumberU(m1, m2, m3, m4, m5)`, each `mN` from `NewMeasured(value, stdDev)` | `GravityYieldNumberPropagate(values, stdDevs, nil)` |
| `HabermanSayreWallFactor` | `HabermanSayreWallFactor[float64](wallRatio)` | `HabermanSayreWallFactorU(m1)`, each `mN` from `NewMeasured(value, stdDev)` | `HabermanSayreWallFactorPropagate(values, stdDevs, nil)` |
| `HadamardRybczynskiDragCoefficient` | `HadamardRybczynskiDragCoefficient[float64](re, viscosityRatio)` | `HadamardRybczynskiDragCoefficientU(m1, m2)`, each `mN` from `NewMeasured(value, stdDev)` | `HadamardRybczynskiDragCoefficientPropagate(values, stdDevs, nil)` |
| `HadamardRybczynskiFactor` | `HadamardRybczynskiFactor[float64](viscosityRatio)` | `HadamardRybczynskiFactorU(m1)`, each `mN` from `NewMeasured(value, stdDev)` | `HadamardRybczynskiFactorPropagate(values, stdDevs, nil)` |
| `HadamardRybczynskiTerminalVelocity` | `HadamardRybczynskiTerminalVelocity[float64](diameter, rhoParticle, rhoFluid, mu, muParticle, g)` | `HadamardRybczynskiTerminalVelocityU(m1, m2, m3, m4, m5, m6)`, each `mN` from `NewMeasured(value, stdDev)` | `HadamardRybczynskiTerminalVelocityPropagate(values, stdDevs, nil)` |
| `HaiderLevenspielDragCoefficient` | `HaiderLevenspielDragCoefficient[float64](re)` | `HaiderLevenspielDragCoefficientU(m1)`, each `mN` from `NewMeasured(value, stdDev)` | `HaiderLevenspielDragCoefficientPropagate(values, stdDevs, nil)` |
| `HaiderLevenspielShapeDragCoefficient` | `HaiderLevenspielShapeDragCoefficient[float64](re, sphericity)` | `HaiderLevenspielShapeDragCoefficientU(m1, m2)`, each `mN` from `NewMeasured(value, stdDev)` | `HaiderLevenspielShapeDragCoefficientPropagate(values, stdDevs, nil)` |
| `HinderedSettlingVelocity` | `HinderedSettlingVelocity[float64](vTerminal, voidage, n)` | `HinderedSettlingVelocityU(m1, m2, m3)`, each `mN` from `NewMeasured(value, stdDev)` | `HinderedSettlingVelocityPropagate(values, stdDevs, nil)` |
| `HolzerSommerfeldDragCoefficient` | `HolzerSommerfeldDragCoefficient[float64](re, sphericity, crosswiseSphericity)` | `HolzerSommerfeldDragCoefficientU(m1, m2, m3)`, each `mN` from `NewMeasured(value, stdDev)` | `HolzerSommerfeldDragCoefficientPropagate(values, stdDevs, nil)` |
| `KhanRichardsonDragCoefficient` | `KhanRichardsonDragCoefficient[float64](re)` | `KhanRichardsonDragCoefficientU(m1)`, each `mN` from `NewMeasured(value, stdDev)` | `KhanRichardsonDragCoefficientPropagate(values, stdDevs, nil)` |
| `KozenyCarmanPressureGradient` | `KozenyCarmanPressureGradient[float64](diameter, voidage, velocity, rhoFluid, mu)` | `KozenyCarmanPressureGradientU(m1, m2, m3, m4, m5)`, each `mN` from `NewMeasured(value, stdDev)` | `KozenyCarmanPressureGradientPropagate(values, stdDevs, nil)` |
| `KtaPressureGradient` | `KtaPressureGradient[float64](diameter, voidage, velocity, rhoFluid, mu)` | `KtaPressureGradientU(m1, m2, m3, m4, m5)`, each `mN` from `NewMeasured(value, stdDev)` | `KtaPressureGradientPropagate(values, stdDevs, nil)` |
| `MendelsonBubbleVelocity` | `MendelsonBubbleVelocity[float64](diameter, rhoFluid, surfaceTension, g)` | `MendelsonBubbleVelocityU(m1, m2, m3, m4)`, each `mN` from `NewMeasured(value, stdDev)` | `MendelsonBubbleVelocityPropagate(values, stdDevs, nil)` |
| `MikhailovFreireDragCoefficient` | `MikhailovFreireDragCoefficient[float64](re)` | `MikhailovFreireDragCoefficientU(m1)`, each `mN` from `NewMeasured(value, stdDev)` | `MikhailovFreireDragCoefficientPropagate(values, stdDevs, nil)` |
| `MorrisonDragCoefficient` | `MorrisonDragCoefficient[float64](re)` | `MorrisonDragCoefficientU(m1)`, each `mN` from `NewMeasured(value, stdDev)` | `MorrisonDragCoefficientPropagate(values, stdDevs, nil)` |
| `MortonNumber` | `MortonNumber[float64](rhoParticle, rhoFluid, mu, surfaceTension, g)` | `MortonNumberU(m1, m2, m3, m4, m5)`, each `mN` from `NewMeasured(value, stdDev)` | `MortonNumberPropagate(values, stdDevs, nil)` |
| `MunroeWallFactor` | `MunroeWallFactor[float64](wallRatio)` | `MunroeWallFactorU(m1)`, each `mN` from `NewMeasured(value, stdDev)` | `MunroeWallFactorPropagate(values, stdDevs, nil)` |
| `OseenDragCoefficient` | `OseenDragCoefficient[float64](re)` | `OseenDragCoefficientU(m1)`, each `mN` from `NewMeasured(value, stdDev)` | `OseenDragCoefficientPropagate(values, stdDevs, nil)` |
| `PackedBedReynoldsNumber` | `PackedBedReynoldsNumber[float64](velocity, diameter, rhoFluid, mu, voidage)` | `PackedBedReynoldsNumberU(m1, m2, m3, m4, m5)`, each `mN` from `NewMeasured(value, stdDev)` | `PackedBedReynoldsNumberPropagate(values, stdDevs, nil)` |
| `ParticleReynoldsNumber` | `ParticleReynoldsNumber[float64](velocity, diameter, rhoFluid, mu)` | `ParticleReynoldsNumberU(m1, m2, m3, m4)`, each `mN` from `NewMeasured(value, stdDev)` | `ParticleReynoldsNumberPropagate(values, stdDevs, nil)` |
| `PowerLawDragCoefficientAMU` | `PowerLawDragCoefficientAMU[float64](re, flowIndex)` | `PowerLawDragCoefficientAMUU(m1, m2)`, each `mN` from `NewMeasured(value, stdDev)` | `PowerLawDragCoefficientAMUPropagate(values, stdDevs, nil)` |
| `PowerLawDragCoefficientKMY` | `PowerLawDragCoefficientKMY[float64](re, flowIndex)` | `PowerLawDragCoefficientKMYU(m1, m2)`, each `mN` from `NewMeasured(value, stdDev)` | `PowerLawDragCoefficientKMYPropagate(values, stdDevs, nil)` |
| `PowerLawParticleReynoldsNumber` | `PowerLawParticleReynoldsNumber[float64](velocity, diameter, rhoFluid, consistency, flowIndex)` | `PowerLawParticleReynoldsNumberU(m1, m2, m3, m4, m5)`, each `mN` from `NewMeasured(value, stdDev)` | `PowerLawParticleReynoldsNumberPropagate(values, stdDevs, nil)` |
| `PowerLawTerminalVelocityAMU` | `PowerLawTerminalVelocityAMU[float64](diameter, rhoParticle, rhoFluid, consistency, flowIndex, g)` | `PowerLawTerminalVelocityAMUU(m1, m2, m3, m4, m5, m6)`, each `mN` from `NewMeasured(value, stdDev)` | `PowerLawTerminalVelocityAMUPropagate(values, stdDevs, nil)` |
| `PowerLawTerminalVelocityKMY` | `PowerLawTerminalVelocityKMY[float64](diameter, rhoParticle, rhoFluid, consistency, flowIndex, g)` | `PowerLawTerminalVelocityKMYU(m1, m2, m3, m4, m5, m6)`, each `mN` from `NewMeasured(value, stdDev)` | `PowerLawTerminalVelocityKMYPropagate(values, stdDevs, nil)` |
| `RandomBedVoidageDixon` | `RandomBedVoidageDixon[float64](diameterRatio)` | `RandomBedVoidageDixonU(m1)`, each `mN` from `NewMeasured(value, stdDev)` | `RandomBedVoidageDixonPropagate(values, stdDevs, nil)` |
| `RandomBedVoidageJeschar` | `RandomBedVoidageJeschar[float64](diameterRatio)` | `RandomBedVoidageJescharU(m1)`, each `mN` from `NewMeasured(value, stdDev)` | `RandomBedVoidageJescharPropagate(values, stdDevs, nil)` |
| `RichardsonMinimumFluidizationReynolds` | `RichardsonMinimumFluidizationReynolds[float64](ar)` | `RichardsonMinimumFluidizationReynoldsU(m1)`, each `mN` from `NewMeasured(value, stdDev)` | `RichardsonMinimumFluidizationReynoldsPropagate(values, stdDevs, nil)` |
| `RichardsonZakiExponent` | `RichardsonZakiExponent[float64](re, wallRatio)` | `RichardsonZakiExponentU(m1, m2)`, each `mN` from `NewMeasured(value, stdDev)` | `RichardsonZakiExponentPropagate(values, stdDevs, nil)` |
| `RouseDragCoefficient` | `RouseDragCoefficient[float64](re)` | `RouseDragCoefficientU(m1)`, each `mN` from `NewMeasured(value, stdDev)` | `RouseDragCoefficientPropagate(values, stdDevs, nil)` |
| `RoweExponent` | `RoweExponent[float64](re)` | `RoweExponentU(m1)`, each `mN` from `NewMeasured(value, stdDev)` | `RoweExponentPropagate(values, stdDevs, nil)` |
| `SaxenaVogelMinimumFluidizationReynolds` | `SaxenaVogelMinimumFluidizationReynolds[float64](ar)` | `SaxenaVogelMinimumFluidizationReynoldsU(m1)`, each `mN` from `NewMeasured(value, stdDev)` | `SaxenaVogelMinimumFluidizationReynoldsPropagate(values, stdDevs, nil)` |
| `SchillerNaumannDragCoefficient` | `SchillerNaumannDragCoefficient[float64](re)` | `SchillerNaumannDragCoefficientU(m1)`, each `mN` from `NewMeasured(value, stdDev)` | `SchillerNaumannDragCoefficientPropagate(values, stdDevs, nil)` |
| `StokesDragCoefficient` | `StokesDragCoefficient[float64](re)` | `StokesDragCoefficientU(m1)`, each `mN` from `NewMeasured(value, stdDev)` | `StokesDragCoefficientPropagate(values, stdDevs, nil)` |
| `StokesNumber` | `StokesNumber[float64](velocity, diameter, rhoParticle, mu, length)` | `StokesNumberU(m1, m2, m3, m4, m5)`, each `mN` from `NewMeasured(value, stdDev)` | `StokesNumberPropagate(values, stdDevs, nil)` |
| `StokesRelaxationTime` | `StokesRelaxationTime[float64](diameter, rhoParticle, mu)` | `StokesRelaxationTimeU(m1, m2, m3)`, each `mN` from `NewMeasured(value, stdDev)` | `StokesRelaxationTimePropagate(values, stdDevs, nil)` |
| `StokesTerminalVelocity` | `StokesTerminalVelocity[float64](diameter, rhoParticle, rhoFluid, mu, g)` | `StokesTerminalVelocityU(m1, m2, m3, m4, m5)`, each `mN` from `NewMeasured(value, stdDev)` | `StokesTerminalVelocityPropagate(values, stdDevs, nil)` |
| `StokesTransientDistance` | `StokesTransientDistance[float64](time, tau, v0, vTerminal)` | `StokesTransientDistanceU(m1, m2, m3, m4)`, each `mN` from `NewMeasured(value, stdDev)` | `StokesTransientDistancePropagate(values, stdDevs, nil)` |
| `StokesTransientVelocity` | `StokesTransientVelocity[float64](time, tau, v0, vTerminal)` | `StokesTransientVelocityU(m1, m2, m3, m4)`, each `mN` from `NewMeasured(value, stdDev)` | `StokesTransientVelocityPropagate(values, stdDevs, nil)` |
| `SwameeOjhaDragCoefficient` | `SwameeOjhaDragCoefficient[float64](re)` | `SwameeOjhaDragCoefficientU(m1)`, each `mN` from `NewMeasured(value, stdDev)` | `SwameeOjhaDragCoefficientPropagate(values, stdDevs, nil)` |
| `ThonglimpMinimumFluidizationReynolds` | `ThonglimpMinimumFluidizationReynolds[float64](ar)` | `ThonglimpMinimumFluidizationReynoldsU(m1)`, each `mN` from `NewMeasured(value, stdDev)` | `ThonglimpMinimumFluidizationReynoldsPropagate(values, stdDevs, nil)` |
| `TranCongDragCoefficient` | `TranCongDragCoefficient[float64](re, diameterRatio, circularity)` | `TranCongDragCoefficientU(m1, m2, m3)`, each `mN` from `NewMeasured(value, stdDev)` | `TranCongDragCoefficientPropagate(values, stdDevs, nil)` |
| `WenYuMinimumFluidizationReynolds` | `WenYuMinimumFluidizationReynolds[float64](ar)` | `WenYuMinimumFluidizationReynoldsU(m1)`, each `mN` from `NewMeasured(value, stdDev)` | `WenYuMinimumFluidizationReynoldsPropagate(values, stdDevs, nil)` |
| `WenYuVoidageInertial` | `WenYuVoidageInertial[float64](sphericity)` | `WenYuVoidageInertialU(m1)`, each `mN` from `NewMeasured(value, stdDev)` | `WenYuVoidageInertialPropagate(values, stdDevs, nil)` |
| `WenYuVoidageViscous` | `WenYuVoidageViscous[float64](sphericity)` | `WenYuVoidageViscousU(m1)`, each `mN` from `NewMeasured(value, stdDev)` | `WenYuVoidageViscousPropagate(values, stdDevs, nil)` |

<!-- go-uncertain:end -->

## Forms with uncertainty that are not in this language yet

| Rust form | Reason |
|---|---|
| `drag_coefficient_u` | The Rust form carries measured shape fields in its law; this interface has no measured law type. |
| `settling_velocity_u` | The Rust form carries measured shape fields in its law; this interface has no measured law type. |


## cgo package

Import `ricemath.com/fluid-particles/cgo` as
`fluidparticlescgo`. Build the static library first from the repository root:

```sh
cargo build --release -p ricemath-fluid-particles-capi
```

This optional package gives Rust results through the C library. It needs cgo and
a C compiler, covers the 36 numerical C operations in float64 and float32 (suffix
`F32`), and uses the pure Go package's `DragLaw` and error types. Its package
comment lists the 26 operations available only in pure Go. The C library supports
the original ten sphere laws, Haider-Levenspiel shape and Ganser; other law kinds
return `InvalidInputError` on `law`. Callbacks have the pure Go signatures, pass
errors back unchanged, and re-raise Go panics after the C call returns. Separate
caller-owned error records allow concurrent calls without shared error state.

The agreement test replays both generated precision tables, checks both results
against each oracle bound and their difference against twice that bound, and
checks error kinds and input names. Equal-bit results in one run were 1,414 of
1,570 successful float64 rows and 1,528 of 1,556 successful float32 rows.

One run of `cd go && go test -run '^$' -bench . -benchtime 1x ./cgo/` on an
Intel Xeon E5-2650 v4 @ 2.20GHz gave:

| Benchmark | ns/op |
|---|---:|
| BenchmarkStokesDragCoefficientGo | 11742 |
| BenchmarkStokesDragCoefficientCgo | 18691 |
| BenchmarkDragCoefficientGo | 2396 |
| BenchmarkDragCoefficientCgo | 21272 |

Each benchmark uses the first successful fixture row of its function. These
single-iteration measurements include call startup effects and are a smoke check,
not a stable throughput estimate. Use pure Go by default for simple builds,
cross compilation and the full API. Choose cgo when exact Rust numerical results
are required and the C toolchain and static-library build are acceptable.
With `CGO_ENABLED=0`, the optional package builds its documentation file only.
