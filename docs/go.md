# Pure Go package

`go/` provides a pure Go port of every public Rust function in package
`fluidparticles`. It uses the standard library only, with no cgo dependency.
Calls keep no stored error state. The module is not published.

## Status

| Part | Content | Status |
|---|---|---|
| 1 | Module, floating-point helpers, errors and fixture reader | done |
| 2 | Dimensionless numbers | done |
| 3 | Sphere drag correlations | done |
| 4 | Shape drag correlations and terminal velocity | done |
| 5 | Hindered settling and wall factors | done |
| 6 | Packed beds and fluidization | done |
| 7 | Drag law dispatch and transient settling | done |
| 8 | Document, checked examples and README | done |
| 9 | cgo package | planned |

## Use

Use Go 1.24 or newer. The module path is
`github.com/ricemath/ricemath-fluid-particles-rust/go`; its package name is
`fluidparticles`. No third-party Go module is required.

The module is not published. Clone this repository and add the following to your
application's `go.mod`, adjusting the local path to the clone:

```go.mod
require github.com/ricemath/ricemath-fluid-particles-rust/go v0.0.0

replace github.com/ricemath/ricemath-fluid-particles-rust/go => /path/to/ricemath-fluid-particles-rust/go
```

Import the package with:

```go
import fluidparticles "github.com/ricemath/ricemath-fluid-particles-rust/go"
```

The functions accept `float32` and `float64`, including named types with those
underlying types, through the type set `Float` (`~float32 | ~float64`). Type
inference usually selects the precision from the arguments. Use an explicit type
argument, such as `StokesDragCoefficient[float32]`, when needed.

## API

Each numerical function returns `(T, error)`. Check the error before using the
result. Arguments follow the corresponding Rust signature, except the callback
is last in `TerminalReynoldsNumber(ar, reMax, drag)` and
`TerminalVelocity(diameter, rhoParticle, rhoFluid, mu, g, reMax, drag)`.
A drag callback has type `func(T) (T, error)`; its errors propagate to the caller.
It must provide Cd >= 24/Re with increasing Cd Re² up to `reMax`.

Use one consistent unit system per call. SI inputs are diameter, height and length
in m, velocity in m/s, density in kg/m³, dynamic viscosity in Pa s, gravity in m/s²,
time and relaxation time in s, and pressure gradient in Pa/m. Reynolds and
Archimedes numbers, dimensionless diameter and velocity, Stokes number, Cd,
voidage, sphericity, shape ratios, wall factors and exponents have no unit (`1`).
Terminal velocities are magnitudes. See `src/` module documentation and `spec/`
for the input domains and ranges; errors replace extrapolation beyond a range.

| Rust function | Go function | Result unit (SI) |
|---|---|---|
| `particle_reynolds_number` | `ParticleReynoldsNumber` | 1 |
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

`Version` is the core crate version. `DragLaw[T]` has fields `Kind`, `Sphericity`,
`CrosswiseSphericity`, `DiameterRatio` and `Circularity`. The zero value selects
Stokes. `ReMax()` returns the inclusive Reynolds limit, or zero for an unknown
kind. Constructors defer parameter validation until evaluation:

| Rust `DragLaw` variant | Go kind | Go constructor |
|---|---|---|
| `Stokes` | `DragLawStokes` | `NewStokesDragLaw` |
| `Oseen` | `DragLawOseen` | `NewOseenDragLaw` |
| `SchillerNaumann` | `DragLawSchillerNaumann` | `NewSchillerNaumannDragLaw` |
| `CliftGauvin` | `DragLawCliftGauvin` | `NewCliftGauvinDragLaw` |
| `HaiderLevenspiel` | `DragLawHaiderLevenspiel` | `NewHaiderLevenspielDragLaw` |
| `Morrison` | `DragLawMorrison` | `NewMorrisonDragLaw` |
| `Cheng` | `DragLawCheng` | `NewChengDragLaw` |
| `KhanRichardson` | `DragLawKhanRichardson` | `NewKhanRichardsonDragLaw` |
| `SwameeOjha` | `DragLawSwameeOjha` | `NewSwameeOjhaDragLaw` |
| `Rouse` | `DragLawRouse` | `NewRouseDragLaw` |
| `EngelundHansen` | `DragLawEngelundHansen` | `NewEngelundHansenDragLaw` |
| `Graf` | `DragLawGraf` | `NewGrafDragLaw` |
| `MikhailovFreire` | `DragLawMikhailovFreire` | `NewMikhailovFreireDragLaw` |
| `Almedeij` | `DragLawAlmedeij` | `NewAlmedeijDragLaw` |
| `HolzerSommerfeld` | `DragLawHolzerSommerfeld` | `NewHolzerSommerfeldDragLaw` |
| `TranCong` | `DragLawTranCong` | `NewTranCongDragLaw` |
| `HaiderLevenspielShape` | `DragLawHaiderLevenspielShape` | `NewHaiderLevenspielShapeDragLaw` |
| `Ganser` | `DragLawGanser` | `NewGanserDragLaw` |

`NewHolzerSommerfeldDragLaw` takes sphericity and crosswise sphericity;
`NewTranCongDragLaw` takes diameter ratio and circularity.
`NewHaiderLevenspielShapeDragLaw` and `NewGanserDragLaw` each take sphericity.
The other constructors take no parameters. Supply a type argument, for example
`NewStokesDragLaw[float64]()`, when there is no argument from which to infer it.

## Errors

The four sentinels classify errors with `errors.Is`, including errors wrapped
with `%w`. Use `errors.As` to obtain a pointer to the corresponding detail type.
The error strings preserve the Rust `Display` texts:

| Sentinel | Detail type | Fields | Text |
|---|---|---|---|
| `ErrInvalidInput` | `*InvalidInputError` | `Name`, `Reason` | `invalid input {name}: {reason}` |
| `ErrOutOfRange` | `*OutOfRangeError` | `Name`, `Reason` | `out of range {name}: {reason}` |
| `ErrNoValue` | `*NoValueError` | `Reason` | `no value: {reason}` |
| `ErrNoConvergence` | `*NoConvergenceError` | `Reason` | `no convergence: {reason}` |

Inputs are checked in argument order before computation. The first invalid
input supplies `Name` and `Reason`. Calls return their own errors; there is no
shared error slot. The error example below shows both classification and details.

## Results and bits

The Go functions take the steps of the Rust code. Go results are not guaranteed
to be bit-identical to Rust results: Go's `math` transcendental functions use
different algorithms from Rust's `libm`, and the Go `float32` transcendental
operations are computed in `float64` and then rounded back to `float32`.
Results can differ in the last bits.

The Go tests hold every result within the tolerance of its fixture row, using
the same bounds as the Rust tests. Route O uses `|y-o| <= k * eps * scale`;
route X includes the fixture's independent-reference difference `|x-o|`.
Products that feed a sum are written `T(x*y) + z` so that no architecture fuses
those operations into an FMA. This explicit rounding keeps the arithmetic steps
consistent across architectures.

## Tests

The Go tests replay the generated fixtures in `tests/fixtures/`:

- `values.tsv` contains the generated `float64` rows.
- `values_f32.tsv` contains the generated `float32` rows.

The Go tests also replay the supplemental generated tables under `tests/data/`
for the extended correlations and wall factors. These include `settling_numbers`,
`drag_more_curve`, `drag_more_simple`, `drag_more_shape`, `fluid_sphere`,
`wall_factor`, `bed_voidage` and `fluidization_more`, each with `.tsv` and
`_f32.tsv` versions.

The tests check oracle bounds, independent values, monotonicity, input errors,
limits and inverse relations. `TestEveryRustFunctionHasAGoFunction` checks all 62
Rust functions have Go ports. `TestDocsGoNamesEveryFunction` checks the guide
names them. `TestDocsGoHoldsTheExample` checks the marked example source and
output against the document, reporting the line when output differs.

Run the focused examples and document tests from the repository root:

```sh
cd go
go test -race -run 'Example|Docs' -v ./...
```

The project gate is `nice -n 10 tools/gate.sh`. Its Go steps run the following
commands, with `GOTOOLCHAIN=local GOPROXY=off GOWORK=off GOFLAGS=`. Formatting
commands must print nothing. Optional tools print `SKIPPED` when unavailable.
From the repository root:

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

The lint configuration is `go/.golangci.yml` (selected automatically when the
gate runs from `go/`). Without a C compiler, the gate runs ordinary Go tests
with `CGO_ENABLED=0` and skips the race detector. The cross builds include
big-endian linux/s390x; cross builds do not execute tests on those targets.
The gate also checks that the module has no `require` directive and no `go.sum`.

## Example

[`go/example_test.go`](../go/example_test.go) contains five executable Go
examples. Their inputs come from the first successful row of each function in
`values.tsv`; the error example uses its first `InvalidInput:velocity` row.
Values print to 10 significant digits. Go checks every `// Output:` block.

The following marked source blocks run inside example functions. They use the
imports `errors`, `fmt`, `math`, and the `fluidparticles` package shown above.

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
