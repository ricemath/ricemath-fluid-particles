# fluidparticles

[![Go Reference](https://pkg.go.dev/badge/ricemath.com/fluid-particles.svg)](https://pkg.go.dev/ricemath.com/fluid-particles)

This package calculates particle drag, settling, packed-bed and fluidization quantities. It is a port of the Rust crate of this repository. It uses the standard library only.

## Install

```sh
go get ricemath.com/fluid-particles@latest
```

Use Go 1.24 or later. The package needs no cgo and no other module.

## Example

```go
package main

import (
	"fmt"

	fluidparticles "ricemath.com/fluid-particles"
)

func main() {
	value, err := fluidparticles.StokesDragCoefficient[float64](1e-38)
	if err != nil {
		fmt.Printf("error: %v\n", err)
		return
	}
	fmt.Printf("Stokes Cd: %.10g\n", value)
}
```

```text
Stokes Cd: 2.4e+39
```

## Functions

Each numerical function returns `(T, error)`. `T` is `float32` or `float64`.

| Name | Use |
|---|---|
| `ParticleReynoldsNumber`, `PackedBedReynoldsNumber`, `ArchimedesNumber`, `StokesNumber` | Dimensionless numbers |
| `DimensionlessDiameter`, `DimensionlessVelocity`, `FergusonChurchDimensionlessVelocity` | Dimensionless diameter and velocity |
| `StokesDragCoefficient`, `OseenDragCoefficient`, `SchillerNaumannDragCoefficient`, `CliftGauvinDragCoefficient`, `HaiderLevenspielDragCoefficient`, `MorrisonDragCoefficient`, `AlmedeijDragCoefficient`, `CeylanDragCoefficient`, `ChengDragCoefficient`, `KhanRichardsonDragCoefficient`, `SwameeOjhaDragCoefficient`, `RouseDragCoefficient`, `EngelundHansenDragCoefficient`, `GrafDragCoefficient`, `MikhailovFreireDragCoefficient` | Sphere drag coefficients |
| `HadamardRybczynskiFactor`, `HadamardRybczynskiDragCoefficient`, `HadamardRybczynskiTerminalVelocity` | Fluid sphere |
| `HaiderLevenspielShapeDragCoefficient`, `GanserDragCoefficient`, `HolzerSommerfeldDragCoefficient`, `TranCongDragCoefficient` | Shape drag coefficients |
| `TerminalReynoldsNumber`, `TerminalVelocity`, `StokesTerminalVelocity` | Terminal velocity |
| `StokesRelaxationTime`, `StokesTransientVelocity`, `StokesTransientDistance` | Transient settling |
| `RichardsonZakiExponent`, `GarsideAlDibouniExponent`, `RoweExponent`, `HinderedSettlingVelocity`, `ExpandedBedVoidage` | Hindered settling |
| `FrancisWallFactor`, `HabermanSayreWallFactor`, `MunroeWallFactor`, `DiFeliceWallFactor` | Wall factors |
| `ErgunPressureGradient`, `KtaPressureGradient`, `KozenyCarmanPressureGradient`, `ErgunSuperficialVelocity` | Packed beds |
| `WenYuVoidageInertial`, `WenYuVoidageViscous`, `FluidizedBedPressureDrop`, `BedHeightAtVoidage` | Fluidized beds |
| `ErgunMinimumFluidizationReynolds`, `WenYuMinimumFluidizationReynolds`, `ChitesterMinimumFluidizationReynolds`, `GraceMinimumFluidizationReynolds`, `RichardsonMinimumFluidizationReynolds`, `SaxenaVogelMinimumFluidizationReynolds`, `BabuMinimumFluidizationReynolds`, `ThonglimpMinimumFluidizationReynolds` | Minimum fluidization |
| `DragCoefficient`, `SettlingVelocity`, `DragLaw`, `DragLawKind` | Drag law dispatch |
| `Float`, `Version` | Type set and version |

## Errors

Use `errors.Is` with `ErrInvalidInput`, `ErrOutOfRange`, `ErrNoValue` and `ErrNoConvergence`. Use `errors.As` to get `*InvalidInputError`, `*OutOfRangeError`, `*NoValueError` or `*NoConvergenceError`. The functions check the inputs in argument order. The first invalid input gives `Name` and `Reason`.

## Accuracy

The tests hold every result within the tolerance of its fixture row. Results can differ from the Rust crate in the last bits. Go `math` functions use other algorithms than `libm`. Go computes `float32` transcendental operations in `float64`.

## Versions

Each release is a git tag of the form `go/vX.Y.Z`. The version is the version of the Rust crate. Version v0 makes no stability promise. See [CHANGELOG.md](CHANGELOG.md).

## Documentation

- https://pkg.go.dev/ricemath.com/fluid-particles
- https://github.com/ricemath/ricemath-fluid-particles/blob/HEAD/docs/go.md

## Licence

MIT OR Apache-2.0. See [LICENSE-MIT](LICENSE-MIT) and [LICENSE-APACHE](LICENSE-APACHE).
