# fluidparticles, for Go

**Languages:** [Rust](https://github.com/ricemath/ricemath-fluid-particles/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fluid-particles/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fluid-particles/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-fluid-particles/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-fluid-particles/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-fluid-particles/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-fluid-particles/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-fluid-particles/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-fluid-particles/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-fluid-particles/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-fluid-particles/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-fluid-particles/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-fluid-particles/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-fluid-particles/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-fluid-particles/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-fluid-particles/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-fluid-particles/blob/main/docs/pages/under-construction.md#vb)

This library calculates how small particles move through a fluid. A fluid is a gas or a liquid. For example, you can ask how fast a grain of sand sinks in a river. You can also ask how much pressure you lose when water flows through a tube that is full of gravel. Engineers, scientists and students use it to size filters, settling tanks and fluidized beds. You give it sizes, densities and fluid properties in SI units (metres, kilograms, seconds). It gives you a number back, or an error that says what is wrong with your input. It never guesses outside the range where a published method is valid.

The package is `fluidparticles`. It is pure Go, it uses only the standard library, and it needs no cgo and no other module.

## Install

The Go package is not released yet, so `go get` does not work today. Build it from a checkout of the repository:

```sh
git clone https://github.com/ricemath/ricemath-fluid-particles.git
cd ricemath-fluid-particles/go
go test ./...
```

- Go version: 1.24 or later.
- Platforms: any platform that Go supports. The package needs no cgo.
- Module path: `ricemath.com/fluid-particles`. To use the package in your own program, add a `require` line for this module with version `v0.0.0` to your `go.mod` file. Add a `replace` line that points the module to the go folder of the checkout.
- Import line:

```go
import fluidparticles "ricemath.com/fluid-particles"
```

## Quick start

This program calculates the drag coefficient of a sphere in slow, smooth flow. `Cd` is the drag coefficient.

```go
package main

import (
	"fmt"

	fluidparticles "ricemath.com/fluid-particles"
)

func main() {
	value, err := fluidparticles.StokesDragCoefficient[float64](0.5)
	if err != nil {
		fmt.Printf("error: %v\n", err)
		return
	}
	fmt.Printf("Stokes Cd: %.10g\n", value)
}
```

```text
Stokes Cd: 48
```

This program gives an error. The flow speed is `NaN` (not a number), so the function rejects it. The program tests the error with `errors.Is` and `errors.As`.

```go
package main

import (
	"errors"
	"fmt"
	"math"

	fluidparticles "ricemath.com/fluid-particles"
)

func main() {
	_, err := fluidparticles.ParticleReynoldsNumber[float64](math.NaN(), 0.001, 1000.0, 0.001)
	var detail *fluidparticles.InvalidInputError
	fmt.Println(errors.Is(err, fluidparticles.ErrInvalidInput), errors.As(err, &detail))
	fmt.Println(detail.Name)
	fmt.Println(err)
}
```

```text
true true
velocity
invalid input velocity: must be finite
```

## Functions

Each numerical function returns `(T, error)`. `T` is `float32` or `float64`.

| Name | Use |
|---|---|
| [`ParticleReynoldsNumber`](#particlereynoldsnumber), [`PackedBedReynoldsNumber`](#packedbedreynoldsnumber), [`ArchimedesNumber`](#archimedesnumber), `StokesNumber` | Dimensionless numbers |
| `DimensionlessDiameter`, `DimensionlessVelocity`, `FergusonChurchDimensionlessVelocity` | Dimensionless diameter and velocity |
| [`StokesDragCoefficient`](#stokesdragcoefficient), [`OseenDragCoefficient`](#oseendragcoefficient), [`SchillerNaumannDragCoefficient`](#schillernaumanndragcoefficient), [`CliftGauvinDragCoefficient`](#cliftgauvindragcoefficient), [`HaiderLevenspielDragCoefficient`](#haiderlevenspieldragcoefficient), [`MorrisonDragCoefficient`](#morrisondragcoefficient), `AlmedeijDragCoefficient`, `CeylanDragCoefficient`, [`ChengDragCoefficient`](#chengdragcoefficient), [`KhanRichardsonDragCoefficient`](#khanrichardsondragcoefficient), [`SwameeOjhaDragCoefficient`](#swameeojhadragcoefficient), [`RouseDragCoefficient`](#rousedragcoefficient), `EngelundHansenDragCoefficient`, `GrafDragCoefficient`, `MikhailovFreireDragCoefficient` | Sphere drag coefficients |
| `HadamardRybczynskiFactor`, `HadamardRybczynskiDragCoefficient`, `HadamardRybczynskiTerminalVelocity` | Fluid sphere |
| [`HaiderLevenspielShapeDragCoefficient`](#haiderlevenspielshapedragcoefficient), [`GanserDragCoefficient`](#ganserdragcoefficient), `HolzerSommerfeldDragCoefficient`, `TranCongDragCoefficient` | Shape drag coefficients |
| [`TerminalReynoldsNumber`](#terminalreynoldsnumber), [`TerminalVelocity`](#terminalvelocity), [`StokesTerminalVelocity`](#stokesterminalvelocity) | Terminal velocity |
| [`StokesRelaxationTime`](#stokesrelaxationtime), [`StokesTransientVelocity`](#stokestransientvelocity), [`StokesTransientDistance`](#stokestransientdistance) | Transient settling |
| [`RichardsonZakiExponent`](#richardsonzakiexponent), [`GarsideAlDibouniExponent`](#garsidealdibouniexponent), [`RoweExponent`](#roweexponent), [`HinderedSettlingVelocity`](#hinderedsettlingvelocity), [`ExpandedBedVoidage`](#expandedbedvoidage) | Hindered settling |
| `FrancisWallFactor`, `HabermanSayreWallFactor`, `MunroeWallFactor`, `DiFeliceWallFactor` | Wall factors |
| [`ErgunPressureGradient`](#ergunpressuregradient), [`KtaPressureGradient`](#ktapressuregradient), [`KozenyCarmanPressureGradient`](#kozenycarmanpressuregradient), [`ErgunSuperficialVelocity`](#ergunsuperficialvelocity) | Packed beds |
| `WenYuVoidageInertial`, `WenYuVoidageViscous`, `FluidizedBedPressureDrop`, `BedHeightAtVoidage` | Fluidized beds |
| [`ErgunMinimumFluidizationReynolds`](#ergunminimumfluidizationreynolds), [`WenYuMinimumFluidizationReynolds`](#wenyuminimumfluidizationreynolds), [`ChitesterMinimumFluidizationReynolds`](#chitesterminimumfluidizationreynolds), [`GraceMinimumFluidizationReynolds`](#graceminimumfluidizationreynolds), `RichardsonMinimumFluidizationReynolds`, `SaxenaVogelMinimumFluidizationReynolds`, `BabuMinimumFluidizationReynolds`, `ThonglimpMinimumFluidizationReynolds` | Minimum fluidization |
| [`DragCoefficient`](#dragcoefficient), [`SettlingVelocity`](#settlingvelocity), `DragLaw`, `DragLawKind` | Drag law dispatch |
| `Float`, `Version` | Type set and version |

## Errors

Each numerical function returns the result and an error. If the error is not `nil`, the result is 0 and you must not use it. Test the error with `errors.Is` and the four sentinel values. Use `errors.As` to get the detail.

| Sentinel | Detail type | Fields | Text |
|---|---|---|---|
| `ErrInvalidInput` | `*InvalidInputError` | `Name`, `Reason` | `invalid input {name}: {reason}` |
| `ErrOutOfRange` | `*OutOfRangeError` | `Name`, `Reason` | `out of range {name}: {reason}` |
| `ErrNoValue` | `*NoValueError` | `Reason` | `no value: {reason}` |
| `ErrNoConvergence` | `*NoConvergenceError` | `Reason` | `no convergence: {reason}` |

- `ErrInvalidInput`: an input is not a finite number, or it is outside its basic limit (for example, a diameter of 0 or less).
- `ErrOutOfRange`: the input is valid, but outside the range where the method is valid. The library does not extrapolate.
- `ErrNoValue`: the result is too large for the number type, or it does not exist.
- `ErrNoConvergence`: a repeated search did not find an answer.
- The functions check the inputs in argument order. The first invalid input gives `Name` and `Reason`.
- You can wrap an error with `%w`. `errors.Is` and `errors.As` still find it.
- No function stores an error state.

## Number types

- `Float` is the type set `~float32 | ~float64`. Each numerical function is generic over `Float`.
- Go infers the type from the arguments. You can also give it, as in `StokesDragCoefficient[float32]`.
- A named type with the underlying type `float32` or `float64` also works.
- Use one consistent set of units in each call, for example SI: m, m/s, kg/m^3, Pa s, m/s^2, s and Pa/m.
- Reynolds numbers, Archimedes numbers, drag coefficients, voidage, sphericity and exponents have no unit.
- `DragLaw` holds a chosen drag law and its shape values. Make one with a constructor such as `NewSchillerNaumannDragLaw[float64]()`.

## Accuracy

Each result of the Go package was compared with reference values that a separate tool made with high precision (70 digits). The tests hold every result within the tolerance of its row. The bounds are the same as for the Rust library.

The largest error of the Rust library is 39.34 units of `eps * scale` (`eps` is the smallest relative step of the number type). It is for `khan_richardson_drag_coefficient` with `float64`. The Go package has no separate largest error.

Results can differ from the Rust library in the last bits. Go `math` functions use other algorithms than the Rust `libm`. Go computes `float32` transcendental operations (for example `exp` and `log`) in `float64` and then rounds.

## Release notes

Newest first. Only the changes that a Go user can see are here. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-fluid-particles/blob/main/go/CHANGELOG.md).

- 0.1.1 (2026-12-13): the first Go version.
  - The package has all 62 public functions of the Rust library: dimensionless numbers, sphere and shape drag coefficients, terminal velocity, transient settling, hindered settling, wall factors, packed beds, fluidization and drag law dispatch.
  - It has the error types `InvalidInputError`, `OutOfRangeError`, `NoValueError` and `NoConvergenceError`, with their sentinel values.
  - It is not released yet. `go get` does not work. Build it from a checkout, as the Install section shows.
- 0.1.0 (2026-12-08): the Rust library only. There was no Go package.

## Help

Report a problem or ask a question on the [issues page](https://github.com/ricemath/ricemath-fluid-particles/issues).


## Technical notes

This part is for people who maintain the package.

- Each release is a git tag of the form `go/vX.Y.Z`. The version is the version of the Rust library. Version v0 makes no stability promise.
- The package ports the steps of the Rust code. Products that feed a sum are written `T(x*y) + z`, so no processor fuses them into one multiply-add.
- The tests of the package check every function against the reference values, check the examples of this page, and check that the page names all 62 functions.
- More text: [docs/go.md](https://github.com/ricemath/ricemath-fluid-particles/blob/main/docs/go.md) and the package documentation in `go/doc.go`.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-fluid-particles/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-fluid-particles/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
