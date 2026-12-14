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
- Module path: `ricemath.com/fluid-particles`. To use the package in your own program, add `require ricemath.com/fluid-particles v0.0.0` and `replace ricemath.com/fluid-particles => <path to the go folder of the checkout>` to your `go.mod` file.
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
invalid input velocity: velocity must be finite
```

## Functions

Each numerical function returns `(T, error)`. `T` is `float32` or `float64`. Check the error before you use the result. The index below lists every function of the package. Each name with a link has its own section after the index. The functions without a link follow the same rules, and their signatures are in the package documentation.

Each numerical function returns `(T, error)`. `T` is `float32` or `float64`. Check the error before you use the result. The index below lists every function of the package. Each name with a link has its own section after the index. The functions without a link follow the same rules, and their signatures are in the package documentation.

Each numerical function returns `(T, error)`. `T` is `float32` or `float64`.

| Name | Use |
|---|---|
| [[`ParticleReynoldsNumber`](#particlereynoldsnumber)](#particlereynoldsnumber), [[`PackedBedReynoldsNumber`](#packedbedreynoldsnumber)](#packedbedreynoldsnumber), [[`ArchimedesNumber`](#archimedesnumber)](#archimedesnumber), `StokesNumber` | Dimensionless numbers |
| `DimensionlessDiameter`, `DimensionlessVelocity`, `FergusonChurchDimensionlessVelocity` | Dimensionless diameter and velocity |
| [[`StokesDragCoefficient`](#stokesdragcoefficient)](#stokesdragcoefficient), [[`OseenDragCoefficient`](#oseendragcoefficient)](#oseendragcoefficient), [[`SchillerNaumannDragCoefficient`](#schillernaumanndragcoefficient)](#schillernaumanndragcoefficient), [[`CliftGauvinDragCoefficient`](#cliftgauvindragcoefficient)](#cliftgauvindragcoefficient), [[`HaiderLevenspielDragCoefficient`](#haiderlevenspieldragcoefficient)](#haiderlevenspieldragcoefficient), [[`MorrisonDragCoefficient`](#morrisondragcoefficient)](#morrisondragcoefficient), `AlmedeijDragCoefficient`, `CeylanDragCoefficient`, [[`ChengDragCoefficient`](#chengdragcoefficient)](#chengdragcoefficient), [[`KhanRichardsonDragCoefficient`](#khanrichardsondragcoefficient)](#khanrichardsondragcoefficient), [[`SwameeOjhaDragCoefficient`](#swameeojhadragcoefficient)](#swameeojhadragcoefficient), [[`RouseDragCoefficient`](#rousedragcoefficient)](#rousedragcoefficient), `EngelundHansenDragCoefficient`, `GrafDragCoefficient`, `MikhailovFreireDragCoefficient` | Sphere drag coefficients |
| `HadamardRybczynskiFactor`, `HadamardRybczynskiDragCoefficient`, `HadamardRybczynskiTerminalVelocity` | Fluid sphere |
| [[`HaiderLevenspielShapeDragCoefficient`](#haiderlevenspielshapedragcoefficient)](#haiderlevenspielshapedragcoefficient), [[`GanserDragCoefficient`](#ganserdragcoefficient)](#ganserdragcoefficient), `HolzerSommerfeldDragCoefficient`, `TranCongDragCoefficient` | Shape drag coefficients |
| [[`TerminalReynoldsNumber`](#terminalreynoldsnumber)](#terminalreynoldsnumber), [[`TerminalVelocity`](#terminalvelocity)](#terminalvelocity), [[`StokesTerminalVelocity`](#stokesterminalvelocity)](#stokesterminalvelocity) | Terminal velocity |
| [[`StokesRelaxationTime`](#stokesrelaxationtime)](#stokesrelaxationtime), [[`StokesTransientVelocity`](#stokestransientvelocity)](#stokestransientvelocity), [[`StokesTransientDistance`](#stokestransientdistance)](#stokestransientdistance) | Transient settling |
| [[`RichardsonZakiExponent`](#richardsonzakiexponent)](#richardsonzakiexponent), [[`GarsideAlDibouniExponent`](#garsidealdibouniexponent)](#garsidealdibouniexponent), [[`RoweExponent`](#roweexponent)](#roweexponent), [[`HinderedSettlingVelocity`](#hinderedsettlingvelocity)](#hinderedsettlingvelocity), [[`ExpandedBedVoidage`](#expandedbedvoidage)](#expandedbedvoidage) | Hindered settling |
| `FrancisWallFactor`, `HabermanSayreWallFactor`, `MunroeWallFactor`, `DiFeliceWallFactor` | Wall factors |
| [[`ErgunPressureGradient`](#ergunpressuregradient)](#ergunpressuregradient), [[`KtaPressureGradient`](#ktapressuregradient)](#ktapressuregradient), [[`KozenyCarmanPressureGradient`](#kozenycarmanpressuregradient)](#kozenycarmanpressuregradient), [[`ErgunSuperficialVelocity`](#ergunsuperficialvelocity)](#ergunsuperficialvelocity) | Packed beds |
| `WenYuVoidageInertial`, `WenYuVoidageViscous`, `FluidizedBedPressureDrop`, `BedHeightAtVoidage` | Fluidized beds |
| [[`ErgunMinimumFluidizationReynolds`](#ergunminimumfluidizationreynolds)](#ergunminimumfluidizationreynolds), [[`WenYuMinimumFluidizationReynolds`](#wenyuminimumfluidizationreynolds)](#wenyuminimumfluidizationreynolds), [[`ChitesterMinimumFluidizationReynolds`](#chitesterminimumfluidizationreynolds)](#chitesterminimumfluidizationreynolds), [[`GraceMinimumFluidizationReynolds`](#graceminimumfluidizationreynolds)](#graceminimumfluidizationreynolds), `RichardsonMinimumFluidizationReynolds`, `SaxenaVogelMinimumFluidizationReynolds`, `BabuMinimumFluidizationReynolds`, `ThonglimpMinimumFluidizationReynolds` | Minimum fluidization |
| [[`DragCoefficient`](#dragcoefficient)](#dragcoefficient), [[`SettlingVelocity`](#settlingvelocity)](#settlingvelocity), `DragLaw`, `DragLawKind` | Drag law dispatch |
| `Float`, `Version` | Type set and version |

### [`OseenDragCoefficient`](#oseendragcoefficient)

- **In plain words:** Gives the drag on a sphere for slow flow, a little more exact than the Stokes value.
- **Call:** `OseenDragCoefficient[T Float](re T) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `T` | none | the particle Reynolds number | It must be finite, more than 0, and at most 5. |

- **Result:** type `T` (`float32` or `float64`). The drag coefficient `Cd` (no unit).
- **Errors:**
  - `ErrInvalidInput` (`*InvalidInputError`): `re` is not finite, or is 0 or less. Change the input to a valid value.
  - `ErrOutOfRange` (`*OutOfRangeError`): `re` is above 5. The library does not go outside the range of the method. Use an input inside the range of the method.
  - `ErrNoValue` (`*NoValueError`): The result is too large for the number type. Use smaller inputs, or use `float64`.
- **Example:**

```go
value, err := fluidparticles.OseenDragCoefficient[float64](0.5)
fmt.Println(value, err)
```

```text
52.5 <nil>
```

- **Method:** It is the Stokes value with one correction term.
- **Single precision:** call `OseenDragCoefficient[float32]` with `float32` values. The result is a `float32`.

### [`SchillerNaumannDragCoefficient`](#schillernaumanndragcoefficient)

- **In plain words:** Gives the drag on a sphere for flow from slow up to fast but not yet chaotic. It is a good default for many sand and droplet jobs.
- **Call:** `SchillerNaumannDragCoefficient[T Float](re T) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `T` | none | the particle Reynolds number | It must be finite, more than 0, and at most 1000. |

- **Result:** type `T` (`float32` or `float64`). The drag coefficient `Cd` (no unit).
- **Errors:**
  - `ErrInvalidInput` (`*InvalidInputError`): `re` is not finite, or is 0 or less. Change the input to a valid value.
  - `ErrOutOfRange` (`*OutOfRangeError`): `re` is above 1000. The library does not go outside the range of the method. Use an input inside the range of the method.
  - `ErrNoValue` (`*NoValueError`): The result is too large for the number type. Use smaller inputs, or use `float64`.
- **Example:**

```go
value, err := fluidparticles.SchillerNaumannDragCoefficient[float64](0.5)
fmt.Println(value, err)
```

```text
52.47223781442398 <nil>
```

- **Method:** It is the Stokes value with a correction for faster flow.
- **Single precision:** call `SchillerNaumannDragCoefficient[float32]` with `float32` values. The result is a `float32`.

### [`StokesDragCoefficient`](#stokesdragcoefficient)

- **In plain words:** Gives the drag on a sphere when the flow is very slow and smooth. Use it for tiny particles in a thick fluid.
- **Call:** `StokesDragCoefficient[T Float](re T) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `T` | none | the particle Reynolds number | It must be finite, more than 0, and at most 1. |

- **Result:** type `T` (`float32` or `float64`). The drag coefficient `Cd` (no unit).
- **Errors:**
  - `ErrInvalidInput` (`*InvalidInputError`): `re` is not finite, or is 0 or less. Change the input to a valid value.
  - `ErrOutOfRange` (`*OutOfRangeError`): `re` is above 1. The library does not go outside the range of the method. Use an input inside the range of the method.
  - `ErrNoValue` (`*NoValueError`): The result is too large for the number type. Use smaller inputs, or use `float64`.
- **Example:**

```go
value, err := fluidparticles.StokesDragCoefficient[float64](0.5)
fmt.Println(value, err)
```

```text
48 <nil>
```

- **Method:** It divides 24 by the Reynolds number.
- **Single precision:** call `StokesDragCoefficient[float32]` with `float32` values. The result is a `float32`.

### [`CliftGauvinDragCoefficient`](#cliftgauvindragcoefficient)

- **In plain words:** Gives the drag on a sphere over a very wide range of flow speed. Use it when the flow can be fast.
- **Call:** `CliftGauvinDragCoefficient[T Float](re T) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `T` | none | the particle Reynolds number | It must be finite, more than 0, and at most 3e5. |

- **Result:** type `T` (`float32` or `float64`). The drag coefficient `Cd` (no unit).
- **Errors:**
  - `ErrInvalidInput` (`*InvalidInputError`): `re` is not finite, or is 0 or less. Change the input to a valid value.
  - `ErrOutOfRange` (`*OutOfRangeError`): `re` is above 3e5. The library does not go outside the range of the method. Use an input inside the range of the method.
  - `ErrNoValue` (`*NoValueError`): The result is too large for the number type. Use smaller inputs, or use `float64`.
- **Example:**

```go
value, err := fluidparticles.CliftGauvinDragCoefficient[float64](0.5)
fmt.Println(value, err)
```

```text
52.5634321504796 <nil>
```

- **Method:** It uses a published curve fit of measured data.
- **Single precision:** call `CliftGauvinDragCoefficient[float32]` with `float32` values. The result is a `float32`.

### [`HaiderLevenspielDragCoefficient`](#haiderlevenspieldragcoefficient)

- **In plain words:** Gives the drag on a sphere with the sphere form of the Haider and Levenspiel fit.
- **Call:** `HaiderLevenspielDragCoefficient[T Float](re T) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `T` | none | the particle Reynolds number | It must be finite, more than 0, and at most 2.6e5. |

- **Result:** type `T` (`float32` or `float64`). The drag coefficient `Cd` (no unit).
- **Errors:**
  - `ErrInvalidInput` (`*InvalidInputError`): `re` is not finite, or is 0 or less. Change the input to a valid value.
  - `ErrOutOfRange` (`*OutOfRangeError`): `re` is above 2.6e5. The library does not go outside the range of the method. Use an input inside the range of the method.
  - `ErrNoValue` (`*NoValueError`): The result is too large for the number type. Use smaller inputs, or use `float64`.
- **Example:**

```go
value, err := fluidparticles.HaiderLevenspielDragCoefficient[float64](0.5)
fmt.Println(value, err)
```

```text
53.540208769812196 <nil>
```

- **Method:** It uses a published curve fit of measured data.
- **Single precision:** call `HaiderLevenspielDragCoefficient[float32]` with `float32` values. The result is a `float32`.

### [`MorrisonDragCoefficient`](#morrisondragcoefficient)

- **In plain words:** Gives the drag on a sphere for the widest range of the sphere fits of this library.
- **Call:** `MorrisonDragCoefficient[T Float](re T) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `T` | none | the particle Reynolds number | It must be finite, more than 0, and at most 1e6. |

- **Result:** type `T` (`float32` or `float64`). The drag coefficient `Cd` (no unit).
- **Errors:**
  - `ErrInvalidInput` (`*InvalidInputError`): `re` is not finite, or is 0 or less. Change the input to a valid value.
  - `ErrOutOfRange` (`*OutOfRangeError`): `re` is above 1e6. The library does not go outside the range of the method. Use an input inside the range of the method.
  - `ErrNoValue` (`*NoValueError`): The result is too large for the number type. Use smaller inputs, or use `float64`.
- **Example:**

```go
value, err := fluidparticles.MorrisonDragCoefficient[float64](0.5)
fmt.Println(value, err)
```

```text
48.43883825398966 <nil>
```

- **Method:** It uses a published curve fit of measured data.
- **Single precision:** call `MorrisonDragCoefficient[float32]` with `float32` values. The result is a `float32`.

### [`GanserDragCoefficient`](#ganserdragcoefficient)

- **In plain words:** Gives the drag on a grain of about equal size in all directions (such as a cube or a rounded stone), when you know its sphericity.
- **Call:** `GanserDragCoefficient[T Float](re, sphericity T) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `T` | none | the particle Reynolds number | It must be finite, more than 0, and at most 1e5. |
| `sphericity` | `T` | none | how close the particle is to a sphere | 1 is a sphere. It must be at least 0.1 and at most 1. |

- **Result:** type `T` (`float32` or `float64`). The drag coefficient `Cd` (no unit).
- **Errors:**
  - `ErrInvalidInput` (`*InvalidInputError`): `re` or `sphericity` is not finite, or is 0 or less, or `sphericity` is above 1. Change the input to a valid value.
  - `ErrOutOfRange` (`*OutOfRangeError`): `re` is above 1e5. Use an input inside the range of the method.
  - `ErrOutOfRange` (`*OutOfRangeError`): `sphericity` is below 0.1. Use an input inside the range of the method.
  - `ErrNoValue` (`*NoValueError`): The result is too large for the number type. Use smaller inputs, or use `float64`.
- **Example:**

```go
value, err := fluidparticles.GanserDragCoefficient[float64](10, 0.8)
fmt.Println(value, err)
```

```text
5.1615544752116 <nil>
```

- **Method:** It uses a published curve fit for isometric particles.
- **Single precision:** call `GanserDragCoefficient[float32]` with `float32` values. The result is a `float32`.

### [`HaiderLevenspielShapeDragCoefficient`](#haiderlevenspielshapedragcoefficient)

- **In plain words:** Gives the drag on a grain that is not round, when you know its sphericity.
- **Call:** `HaiderLevenspielShapeDragCoefficient[T Float](re, sphericity T) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `T` | none | the particle Reynolds number | It must be finite, more than 0, and at most 2.6e5. |
| `sphericity` | `T` | none | how close the particle is to a sphere | 1 is a sphere. It must be at least 0.026 and at most 1. |

- **Result:** type `T` (`float32` or `float64`). The drag coefficient `Cd` (no unit).
- **Errors:**
  - `ErrInvalidInput` (`*InvalidInputError`): `re` or `sphericity` is not finite, or is 0 or less, or `sphericity` is above 1. Change the input to a valid value.
  - `ErrOutOfRange` (`*OutOfRangeError`): `re` is above 2.6e5. Use an input inside the range of the method.
  - `ErrOutOfRange` (`*OutOfRangeError`): `sphericity` is below 0.026. Use an input inside the range of the method.
  - `ErrNoValue` (`*NoValueError`): The result is too large for the number type. Use smaller inputs, or use `float64`.
- **Example:**

```go
value, err := fluidparticles.HaiderLevenspielShapeDragCoefficient[float64](10, 0.8)
fmt.Println(value, err)
```

```text
4.773521886024261 <nil>
```

- **Method:** It uses a published curve fit that has the sphericity as a parameter.
- **Single precision:** call `HaiderLevenspielShapeDragCoefficient[float32]` with `float32` values. The result is a `float32`.

### [`ChengDragCoefficient`](#chengdragcoefficient)

- **In plain words:** Gives the drag on a sphere with a short formula by Cheng. Use it when you want a simple explicit formula.
- **Call:** `ChengDragCoefficient[T Float](re T) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `T` | none | the particle Reynolds number | It must be finite, more than 0, and at most 2e5. |

- **Result:** type `T` (`float32` or `float64`). The drag coefficient `Cd` (no unit).
- **Errors:**
  - `ErrInvalidInput` (`*InvalidInputError`): `re` is not finite, or is 0 or less. Change the input to a valid value.
  - `ErrOutOfRange` (`*OutOfRangeError`): `re` is above 2e5. The library does not go outside the range of the method. Use an input inside the range of the method.
  - `ErrNoValue` (`*NoValueError`): The result is too large for the number type. Use smaller inputs, or use `float64`.
- **Example:**

```go
value, err := fluidparticles.ChengDragCoefficient[float64](0.5)
fmt.Println(value, err)
```

```text
50.70039475350972 <nil>
```

- **Method:** It adds two simple terms that follow the Reynolds number.
- **Single precision:** call `ChengDragCoefficient[float32]` with `float32` values. The result is a `float32`.

### [`KhanRichardsonDragCoefficient`](#khanrichardsondragcoefficient)

- **In plain words:** Gives the drag on a sphere with a short formula by Khan and Richardson.
- **Call:** `KhanRichardsonDragCoefficient[T Float](re T) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `T` | none | the particle Reynolds number | It must be finite, more than 0, and at most 1e5. |

- **Result:** type `T` (`float32` or `float64`). The drag coefficient `Cd` (no unit).
- **Errors:**
  - `ErrInvalidInput` (`*InvalidInputError`): `re` is not finite, or is 0 or less. Change the input to a valid value.
  - `ErrOutOfRange` (`*OutOfRangeError`): `re` is above 1e5. The library does not go outside the range of the method. Use an input inside the range of the method.
  - `ErrNoValue` (`*NoValueError`): The result is too large for the number type. Use smaller inputs, or use `float64`.
- **Example:**

```go
value, err := fluidparticles.KhanRichardsonDragCoefficient[float64](0.5)
fmt.Println(value, err)
```

```text
51.32679447944559 <nil>
```

- **Method:** It uses a published explicit curve fit.
- **Single precision:** call `KhanRichardsonDragCoefficient[float32]` with `float32` values. The result is a `float32`.

### [`RouseDragCoefficient`](#rousedragcoefficient)

- **In plain words:** Gives the drag on a sphere with the simple formula that Rouse proposed.
- **Call:** `RouseDragCoefficient[T Float](re T) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `T` | none | the particle Reynolds number | It must be finite, more than 0, and at most 2e5. |

- **Result:** type `T` (`float32` or `float64`). The drag coefficient `Cd` (no unit).
- **Errors:**
  - `ErrInvalidInput` (`*InvalidInputError`): `re` is not finite, or is 0 or less. Change the input to a valid value.
  - `ErrOutOfRange` (`*OutOfRangeError`): `re` is above 2e5. The library does not go outside the range of the method. Use an input inside the range of the method.
  - `ErrNoValue` (`*NoValueError`): The result is too large for the number type. Use smaller inputs, or use `float64`.
- **Example:**

```go
value, err := fluidparticles.RouseDragCoefficient[float64](0.5)
fmt.Println(value, err)
```

```text
52.58264068711929 <nil>
```

- **Method:** It uses a published explicit curve fit.
- **Single precision:** call `RouseDragCoefficient[float32]` with `float32` values. The result is a `float32`.

### [`SwameeOjhaDragCoefficient`](#swameeojhadragcoefficient)

- **In plain words:** Gives the drag on a sphere with a short formula by Swamee and Ojha.
- **Call:** `SwameeOjhaDragCoefficient[T Float](re T) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `T` | none | the particle Reynolds number | It must be finite, more than 0, and at most 1.5e5. |

- **Result:** type `T` (`float32` or `float64`). The drag coefficient `Cd` (no unit).
- **Errors:**
  - `ErrInvalidInput` (`*InvalidInputError`): `re` is not finite, or is 0 or less. Change the input to a valid value.
  - `ErrOutOfRange` (`*OutOfRangeError`): `re` is above 1.5e5. The library does not go outside the range of the method. Use an input inside the range of the method.
  - `ErrNoValue` (`*NoValueError`): The result is too large for the number type. Use smaller inputs, or use `float64`.
- **Example:**

```go
value, err := fluidparticles.SwameeOjhaDragCoefficient[float64](0.5)
fmt.Println(value, err)
```

```text
51.289693205494174 <nil>
```

- **Method:** It uses a published explicit curve fit.
- **Single precision:** call `SwameeOjhaDragCoefficient[float32]` with `float32` values. The result is a `float32`.

### [`ChitesterMinimumFluidizationReynolds`](#chitesterminimumfluidizationreynolds)

- **In plain words:** Tells you at which flow the bed starts to float, with the fit of Chitester and others. You only need the Archimedes number.
- **Call:** `ChitesterMinimumFluidizationReynolds[T Float](ar T) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ar` | `T` | none | the Archimedes number | It must be finite and 0 or more. |

- **Result:** type `T` (`float32` or `float64`). The Reynolds number at minimum fluidization (no unit).
- **Errors:**
  - `ErrInvalidInput` (`*InvalidInputError`): `ar` is not finite or is negative. Change the input to a valid value.
- **Example:**

```go
value, err := fluidparticles.ChitesterMinimumFluidizationReynolds[float64](1000)
fmt.Println(value, err)
```

```text
0.8480963853849645 <nil>
```

- **Method:** It uses a published curve fit.
- **Single precision:** call `ChitesterMinimumFluidizationReynolds[float32]` with `float32` values. The result is a `float32`.

### [`ErgunMinimumFluidizationReynolds`](#ergunminimumfluidizationreynolds)

- **In plain words:** Tells you at which flow the bed starts to float, when you know the grain shape and the bed voidage.
- **Call:** `ErgunMinimumFluidizationReynolds[T Float](ar, voidage, sphericity T) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ar` | `T` | none | the Archimedes number | It must be finite and 0 or more. |
| `voidage` | `T` | none | the empty part of the bed at that point | It must be more than 0 and less than 1. |
| `sphericity` | `T` | none | how close the grain is to a sphere | It must be more than 0 and at most 1. |

- **Result:** type `T` (`float32` or `float64`). The Reynolds number at minimum fluidization (no unit).
- **Errors:**
  - `ErrInvalidInput` (`*InvalidInputError`): An input is not finite or is out of its limits. Change the input to a valid value.
- **Example:**

```go
value, err := fluidparticles.ErgunMinimumFluidizationReynolds[float64](1000, 0.45, 0.8)
fmt.Println(value, err)
```

```text
0.6986265375212073 <nil>
```

- **Method:** It solves the Ergun balance between the weight of the bed and the pressure drop.
- **Single precision:** call `ErgunMinimumFluidizationReynolds[float32]` with `float32` values. The result is a `float32`.

### [`GraceMinimumFluidizationReynolds`](#graceminimumfluidizationreynolds)

- **In plain words:** Tells you at which flow the bed starts to float, with the fit of Grace. You only need the Archimedes number.
- **Call:** `GraceMinimumFluidizationReynolds[T Float](ar T) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ar` | `T` | none | the Archimedes number | It must be finite and 0 or more. |

- **Result:** type `T` (`float32` or `float64`). The Reynolds number at minimum fluidization (no unit).
- **Errors:**
  - `ErrInvalidInput` (`*InvalidInputError`): `ar` is not finite or is negative. Change the input to a valid value.
- **Example:**

```go
value, err := fluidparticles.GraceMinimumFluidizationReynolds[float64](1000)
fmt.Println(value, err)
```

```text
0.739935576160515 <nil>
```

- **Method:** It uses a published curve fit.
- **Single precision:** call `GraceMinimumFluidizationReynolds[float32]` with `float32` values. The result is a `float32`.

### [`WenYuMinimumFluidizationReynolds`](#wenyuminimumfluidizationreynolds)

- **In plain words:** Tells you at which flow the bed starts to float, with the fit of Wen and Yu. You only need the Archimedes number.
- **Call:** `WenYuMinimumFluidizationReynolds[T Float](ar T) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ar` | `T` | none | the Archimedes number | It must be finite and 0 or more. |

- **Result:** type `T` (`float32` or `float64`). The Reynolds number at minimum fluidization (no unit).
- **Errors:**
  - `ErrInvalidInput` (`*InvalidInputError`): `ar` is not finite or is negative. Change the input to a valid value.
- **Example:**

```go
value, err := fluidparticles.WenYuMinimumFluidizationReynolds[float64](1000)
fmt.Println(value, err)
```

```text
0.6000000000000001 <nil>
```

- **Method:** It uses a published curve fit.
- **Single precision:** call `WenYuMinimumFluidizationReynolds[float32]` with `float32` values. The result is a `float32`.

### [`ExpandedBedVoidage`](#expandedbedvoidage)

- **In plain words:** Tells you how open a bed of particles becomes when fluid flows up through it at a given speed.
- **Call:** `ExpandedBedVoidage[T Float](velocity, vTerminal, n T) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `velocity` | `T` | m/s | the upward fluid speed | It must be finite and 0 or more. |
| `vTerminal` | `T` | m/s | the speed of one particle alone | It must be more than 0. |
| `n` | `T` | none | the exponent | It must be more than 0. |

- **Result:** type `T` (`float32` or `float64`). The voidage (no unit).
- **Errors:**
  - `ErrInvalidInput` (`*InvalidInputError`): An input is not finite or is out of its limits. Change the input to a valid value.
  - `ErrNoValue` (`*NoValueError`): `velocity` is above `v_terminal`. Use smaller inputs, or use `float64`.
- **Example:**

```go
value, err := fluidparticles.ExpandedBedVoidage[float64](0.005, 0.01, 4.65)
fmt.Println(value, err)
```

```text
0.8615140539504876 <nil>
```

- **Method:** It reverses the hindered settling formula: the voidage is the speed ratio to the power 1 over `n`.
- **Single precision:** call `ExpandedBedVoidage[float32]` with `float32` values. The result is a `float32`.

### [`GarsideAlDibouniExponent`](#garsidealdibouniexponent)

- **In plain words:** Gives the exponent for the slowdown of a crowd of particles, with the method of Garside and Al-Dibouni.
- **Call:** `GarsideAlDibouniExponent[T Float](re T) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `T` | none | the particle Reynolds number | It must be finite and 0 or more. |

- **Result:** type `T` (`float32` or `float64`). The exponent `n` (no unit).
- **Errors:**
  - `ErrInvalidInput` (`*InvalidInputError`): `re` is not finite or is negative. Change the input to a valid value.
- **Example:**

```go
value, err := fluidparticles.GarsideAlDibouniExponent[float64](10)
fmt.Println(value, err)
```

```text
4.037547921029502 <nil>
```

- **Method:** It uses the published Garside and Al-Dibouni fit.
- **Single precision:** call `GarsideAlDibouniExponent[float32]` with `float32` values. The result is a `float32`.

### [`HinderedSettlingVelocity`](#hinderedsettlingvelocity)

- **In plain words:** Tells you how fast a particle settles in a crowd, when you know how fast it settles alone.
- **Call:** `HinderedSettlingVelocity[T Float](vTerminal, voidage, n T) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `vTerminal` | `T` | m/s | the speed of one particle alone | It must be finite. |
| `voidage` | `T` | none | the part of the volume that is fluid | It must be more than 0 and at most 1. |
| `n` | `T` | none | the exponent from one of the exponent functions | It must be 0 or more. |

- **Result:** type `T` (`float32` or `float64`). The hindered speed, in m/s.
- **Errors:**
  - `ErrInvalidInput` (`*InvalidInputError`): An input is not finite or is out of its limits. Change the input to a valid value.
- **Example:**

```go
value, err := fluidparticles.HinderedSettlingVelocity[float64](0.01, 0.6, 4.65)
fmt.Println(value, err)
```

```text
0.0009298294864783892 <nil>
```

- **Method:** It multiplies the single-particle speed by the voidage to the power `n`.
- **Single precision:** call `HinderedSettlingVelocity[float32]` with `float32` values. The result is a `float32`.

### [`RichardsonZakiExponent`](#richardsonzakiexponent)

- **In plain words:** Gives the exponent that tells how strongly a crowd of particles slows the settling. It also counts the effect of the tube wall.
- **Call:** `RichardsonZakiExponent[T Float](re, wallRatio T) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `T` | none | the particle Reynolds number | It must be finite and 0 or more. |
| `wallRatio` | `T` | none | particle diameter divided by tube diameter | It must be 0 or more and less than 1. |

- **Result:** type `T` (`float32` or `float64`). The exponent `n` (no unit).
- **Errors:**
  - `ErrInvalidInput` (`*InvalidInputError`): `re` or `wall_ratio` is not finite or is out of its limits. Change the input to a valid value.
- **Example:**

```go
value, err := fluidparticles.RichardsonZakiExponent[float64](10, 0.01)
fmt.Println(value, err)
```

```text
3.677739726773423 <nil>
```

- **Method:** It uses the published Richardson and Zaki fit.
- **Single precision:** call `RichardsonZakiExponent[float32]` with `float32` values. The result is a `float32`.

### [`RoweExponent`](#roweexponent)

- **In plain words:** Gives the exponent for the slowdown of a crowd of particles, with the method of Rowe.
- **Call:** `RoweExponent[T Float](re T) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `T` | none | the particle Reynolds number | It must be finite and 0 or more. |

- **Result:** type `T` (`float32` or `float64`). The exponent `n` (no unit).
- **Errors:**
  - `ErrInvalidInput` (`*InvalidInputError`): `re` is not finite or is negative. Change the input to a valid value.
- **Example:**

```go
value, err := fluidparticles.RoweExponent[float64](10)
fmt.Println(value, err)
```

```text
3.530874905127059 <nil>
```

- **Method:** It uses the published Rowe fit.
- **Single precision:** call `RoweExponent[float32]` with `float32` values. The result is a `float32`.

### [`DragCoefficient`](#dragcoefficient)

- **In plain words:** Gives the drag coefficient with the law that you choose. Use it when the law is a setting of your program.
- **Call:** `DragCoefficient[T Float](law DragLaw[T], re T) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `law` | `DragLaw[T]` | none | the drag law (`DragLaw`) | Some laws carry a sphericity or other shape values. |
| `re` | `T` | none | the particle Reynolds number | It must be more than 0 and in the range of the law. |

- **Result:** type `T` (`float32` or `float64`). The drag coefficient `Cd` (no unit).
- **Errors:**
  - `ErrInvalidInput` (`*InvalidInputError`): An input is not valid for the law. Change the input to a valid value.
  - `ErrOutOfRange` (`*OutOfRangeError`): An input is outside the range of the law. Use an input inside the range of the method.
- **Example:**

```go
value, err := fluidparticles.DragCoefficient(fluidparticles.NewSchillerNaumannDragLaw[float64](), 10)
fmt.Println(value, err)
```

```text
4.151065940489262 <nil>
```

- **Method:** It calls the function of the law that you choose.
- **Single precision:** call `DragCoefficient[float32]` with `float32` values. The result is a `float32`.

### [`SettlingVelocity`](#settlingvelocity)

- **In plain words:** Tells you how fast a particle falls at a steady speed, with the drag law that you choose.
- **Call:** `SettlingVelocity[T Float](law DragLaw[T], diameter, rhoParticle, rhoFluid, mu, g T) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `law` | `DragLaw[T]` | none | the drag law (`DragLaw`) | The law `Ceylan` is not allowed here. |
| `diameter` | `T` | m | particle diameter | It must be more than 0. |
| `rhoParticle` | `T` | kg/m^3 | particle density | It must be more than 0. |
| `rhoFluid` | `T` | kg/m^3 | fluid density | It must be more than 0. |
| `mu` | `T` | Pa s | fluid viscosity | It must be more than 0. |
| `g` | `T` | m/s^2 | gravity | It must be more than 0. |

- **Result:** type `T` (`float32` or `float64`). The steady speed, in m/s.
- **Errors:**
  - `ErrInvalidInput` (`*InvalidInputError`): An input is not valid. Change the input to a valid value.
  - `ErrOutOfRange` (`*OutOfRangeError`): The answer is outside the range of the law. Use an input inside the range of the method.
- **Example:**

```go
value, err := fluidparticles.SettlingVelocity(fluidparticles.NewSchillerNaumannDragLaw[float64](), 0.001, 2650, 1000, 0.001, 9.81)
fmt.Println(value, err)
```

```text
0.15510134231318198 <nil>
```

- **Method:** It runs the terminal velocity solver with the drag function of the law.
- **Single precision:** call `SettlingVelocity[float32]` with `float32` values. The result is a `float32`.

### [`ArchimedesNumber`](#archimedesnumber)

- **In plain words:** Tells you how strongly gravity drives a particle through a fluid, compared with the drag of the fluid. You need it to find the terminal speed.
- **Call:** `ArchimedesNumber[T Float](diameter, rhoParticle, rhoFluid, mu, g T) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `diameter` | `T` | m | particle diameter | It must be more than 0. |
| `rhoParticle` | `T` | kg/m^3 | particle density | It must be more than 0. |
| `rhoFluid` | `T` | kg/m^3 | fluid density | It must be more than 0. |
| `mu` | `T` | Pa s | fluid viscosity | It must be more than 0. |
| `g` | `T` | m/s^2 | gravity | It must be more than 0. |

- **Result:** type `T` (`float32` or `float64`). The Archimedes number `Ar` (no unit).
- **Errors:**
  - `ErrInvalidInput` (`*InvalidInputError`): An input is not finite, or is 0 or less. Change the input to a valid value.
  - `ErrNoValue` (`*NoValueError`): The result is too large for the number type. Use smaller inputs, or use `float64`.
- **Example:**

```go
value, err := fluidparticles.ArchimedesNumber[float64](0.0001, 2650, 1000, 0.001, 9.81)
fmt.Println(value, err)
```

```text
16.186500000000002 <nil>
```

- **Method:** It combines the density difference, gravity, diameter and viscosity in one number.
- **Single precision:** call `ArchimedesNumber[float32]` with `float32` values. The result is a `float32`.

### [`PackedBedReynoldsNumber`](#packedbedreynoldsnumber)

- **In plain words:** Tells you if the flow between the grains of a packed bed is smooth or turbulent. Use it for a bed of particles, not for one particle.
- **Call:** `PackedBedReynoldsNumber[T Float](velocity, diameter, rhoFluid, mu, voidage T) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `velocity` | `T` | m/s | speed of the fluid if the bed were empty | It must be finite. |
| `diameter` | `T` | m | grain diameter | It must be more than 0. |
| `rhoFluid` | `T` | kg/m^3 | fluid density | It must be more than 0. |
| `mu` | `T` | Pa s | fluid viscosity | It must be more than 0. |
| `voidage` | `T` | none | the part of the bed volume that is empty | It must be more than 0 and less than 1. |

- **Result:** type `T` (`float32` or `float64`). The bed Reynolds number `Re'` (no unit).
- **Errors:**
  - `ErrInvalidInput` (`*InvalidInputError`): An input is not finite, or a positive input is 0 or less. Change the input to a valid value.
  - `ErrInvalidInput` (`*InvalidInputError`): `voidage` is 0 or less, or 1 or more. Change the input to a valid value.
  - `ErrNoValue` (`*NoValueError`): The result is too large for the number type. Use smaller inputs, or use `float64`.
- **Example:**

```go
value, err := fluidparticles.PackedBedReynoldsNumber[float64](0.05, 0.002, 1000, 0.001, 0.4)
fmt.Println(value, err)
```

```text
166.66666666666669 <nil>
```

- **Method:** It takes the particle Reynolds number and divides it by one minus the voidage.
- **Single precision:** call `PackedBedReynoldsNumber[float32]` with `float32` values. The result is a `float32`.

### [`ParticleReynoldsNumber`](#particlereynoldsnumber)

- **In plain words:** Tells you if the flow around a moving particle is smooth or turbulent. You need it before you pick a drag law.
- **Call:** `ParticleReynoldsNumber[T Float](velocity, diameter, rhoFluid, mu T) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `velocity` | `T` | m/s | speed of the particle against the fluid | It must be finite. |
| `diameter` | `T` | m | particle diameter | It must be more than 0. |
| `rhoFluid` | `T` | kg/m^3 | fluid density | It must be more than 0. |
| `mu` | `T` | Pa s | fluid viscosity | It must be more than 0. |

- **Result:** type `T` (`float32` or `float64`). The Reynolds number `Re` (no unit).
- **Errors:**
  - `ErrInvalidInput` (`*InvalidInputError`): An input is not finite, or a positive input is 0 or less. Change the input to a valid value.
  - `ErrNoValue` (`*NoValueError`): The result is too large for the number type. Use smaller inputs, or use `float64`.
- **Example:**

```go
value, err := fluidparticles.ParticleReynoldsNumber[float64](0.5, 0.0001, 1000, 0.001)
fmt.Println(value, err)
```

```text
50 <nil>
```

- **Method:** It multiplies density, speed and diameter, and divides by the viscosity.
- **Single precision:** call `ParticleReynoldsNumber[float32]` with `float32` values. The result is a `float32`.

### [`ErgunPressureGradient`](#ergunpressuregradient)

- **In plain words:** Tells you how much pressure you lose for each metre of a packed bed. Use it to size a pump or a column.
- **Call:** `ErgunPressureGradient[T Float](diameter, voidage, velocity, rhoFluid, mu T) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `diameter` | `T` | m | grain diameter | It must be more than 0. |
| `voidage` | `T` | none | the part of the bed volume that is empty | It must be more than 0 and less than 1. |
| `velocity` | `T` | m/s | speed of the fluid if the bed were empty | It must be 0 or more. |
| `rhoFluid` | `T` | kg/m^3 | fluid density | It must be more than 0. |
| `mu` | `T` | Pa s | fluid viscosity | It must be more than 0. |

- **Result:** type `T` (`float32` or `float64`). The pressure drop for each metre of bed, in Pa/m.
- **Errors:**
  - `ErrInvalidInput` (`*InvalidInputError`): An input is not finite or is out of its limits. Change the input to a valid value.
- **Example:**

```go
value, err := fluidparticles.ErgunPressureGradient[float64](0.002, 0.4, 0.05, 1000, 0.001)
fmt.Println(value, err)
```

```text
31054.687499999993 <nil>
```

- **Method:** It adds a viscous term and an inertial term (the Ergun equation).
- **Single precision:** call `ErgunPressureGradient[float32]` with `float32` values. The result is a `float32`.

### [`ErgunSuperficialVelocity`](#ergunsuperficialvelocity)

- **In plain words:** Tells you how fast the fluid can flow through a packed bed for a pressure loss that you allow.
- **Call:** `ErgunSuperficialVelocity[T Float](diameter, voidage, gradient, rhoFluid, mu T) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `diameter` | `T` | m | grain diameter | It must be more than 0. |
| `voidage` | `T` | none | the part of the bed volume that is empty | It must be more than 0 and less than 1. |
| `gradient` | `T` | Pa/m | the allowed pressure drop for each metre | It must be 0 or more. |
| `rhoFluid` | `T` | kg/m^3 | fluid density | It must be more than 0. |
| `mu` | `T` | Pa s | fluid viscosity | It must be more than 0. |

- **Result:** type `T` (`float32` or `float64`). The speed of the fluid if the bed were empty, in m/s.
- **Errors:**
  - `ErrInvalidInput` (`*InvalidInputError`): An input is not finite or is out of its limits. Change the input to a valid value.
- **Example:**

```go
value, err := fluidparticles.ErgunSuperficialVelocity[float64](0.002, 0.4, 5000, 1000, 0.001)
fmt.Println(value, err)
```

```text
0.014978624277477112 <nil>
```

- **Method:** It solves the Ergun equation for the speed.
- **Single precision:** call `ErgunSuperficialVelocity[float32]` with `float32` values. The result is a `float32`.

### [`KozenyCarmanPressureGradient`](#kozenycarmanpressuregradient)

- **In plain words:** Tells you the pressure loss for each metre of a packed bed when the flow is slow.
- **Call:** `KozenyCarmanPressureGradient[T Float](diameter, voidage, velocity, rhoFluid, mu T) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `diameter` | `T` | m | grain diameter | It must be more than 0. |
| `voidage` | `T` | none | the part of the bed volume that is empty | It must be more than 0 and less than 1. |
| `velocity` | `T` | m/s | speed of the fluid if the bed were empty | It must be 0 or more. |
| `rhoFluid` | `T` | kg/m^3 | fluid density | It must be more than 0. |
| `mu` | `T` | Pa s | fluid viscosity | It must be more than 0. |

- **Result:** type `T` (`float32` or `float64`). The pressure drop for each metre of bed, in Pa/m.
- **Errors:**
  - `ErrInvalidInput` (`*InvalidInputError`): An input is not finite or is out of its limits. Change the input to a valid value.
  - `ErrOutOfRange` (`*OutOfRangeError`): The bed Reynolds number is above 10. Use an input inside the range of the method.
- **Example:**

```go
value, err := fluidparticles.KozenyCarmanPressureGradient[float64](0.002, 0.4, 0.0005, 1000, 0.001)
fmt.Println(value, err)
```

```text
126.56249999999997 <nil>
```

- **Method:** It uses the Kozeny-Carman equation, which holds for slow flow.
- **Single precision:** call `KozenyCarmanPressureGradient[float32]` with `float32` values. The result is a `float32`.

### [`KtaPressureGradient`](#ktapressuregradient)

- **In plain words:** Tells you the pressure loss for each metre of a packed bed, with the KTA rule. Use it for beds with a voidage in a narrow band.
- **Call:** `KtaPressureGradient[T Float](diameter, voidage, velocity, rhoFluid, mu T) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `diameter` | `T` | m | grain diameter | It must be more than 0. |
| `voidage` | `T` | none | the part of the bed volume that is empty | It must be more than 0 and less than 1. |
| `velocity` | `T` | m/s | speed of the fluid if the bed were empty | It must be 0 or more. |
| `rhoFluid` | `T` | kg/m^3 | fluid density | It must be more than 0. |
| `mu` | `T` | Pa s | fluid viscosity | It must be more than 0. |

- **Result:** type `T` (`float32` or `float64`). The pressure drop for each metre of bed, in Pa/m.
- **Errors:**
  - `ErrInvalidInput` (`*InvalidInputError`): An input is not finite or is out of its limits. Change the input to a valid value.
  - `ErrOutOfRange` (`*OutOfRangeError`): `voidage` is below 0.36 or above 0.42. Use an input inside the range of the method.
  - `ErrOutOfRange` (`*OutOfRangeError`): The bed Reynolds number is outside 1 to 1e5. Use an input inside the range of the method.
- **Example:**

```go
value, err := fluidparticles.KtaPressureGradient[float64](0.002, 0.4, 0.05, 1000, 0.001)
fmt.Println(value, err)
```

```text
32327.430656165372 <nil>
```

- **Method:** It uses the KTA correlation.
- **Single precision:** call `KtaPressureGradient[float32]` with `float32` values. The result is a `float32`.

### [`StokesTerminalVelocity`](#stokesterminalvelocity)

- **In plain words:** Tells you how fast a small particle falls in a thick fluid. It is the quick closed formula for slow flow.
- **Call:** `StokesTerminalVelocity[T Float](diameter, rhoParticle, rhoFluid, mu, g T) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `diameter` | `T` | m | particle diameter | It must be more than 0. |
| `rhoParticle` | `T` | kg/m^3 | particle density | It must be more than 0. |
| `rhoFluid` | `T` | kg/m^3 | fluid density | It must be more than 0. |
| `mu` | `T` | Pa s | fluid viscosity | It must be more than 0. |
| `g` | `T` | m/s^2 | gravity | It must be more than 0. |

- **Result:** type `T` (`float32` or `float64`). The steady speed, in m/s.
- **Errors:**
  - `ErrInvalidInput` (`*InvalidInputError`): An input is not finite, or is 0 or less. Change the input to a valid value.
  - `ErrOutOfRange` (`*OutOfRangeError`): The particle Reynolds number of the answer is above 1. Use an input inside the range of the method.
- **Example:**

```go
value, err := fluidparticles.StokesTerminalVelocity[float64](0.0001, 2650, 1000, 0.001, 9.81)
fmt.Println(value, err)
```

```text
0.0089925 <nil>
```

- **Method:** It uses the Stokes formula: gravity times diameter squared times the density difference, divided by 18 times the viscosity.
- **Single precision:** call `StokesTerminalVelocity[float32]` with `float32` values. The result is a `float32`.

### [`TerminalReynoldsNumber`](#terminalreynoldsnumber)

- **In plain words:** Finds the Reynolds number of a particle that falls at its steady speed. Use it when you pick the drag law yourself.
- **Call:** `TerminalReynoldsNumber[T Float](ar, reMax T, drag func(T) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ar` | `T` | none | the Archimedes number | It must be finite and 0 or more. |
| `reMax` | `T` | none | the largest Reynolds number that your drag law accepts | It must be finite and more than 0. |
| `drag` | `func(T` | none | your drag function | It takes `Re` and gives `Cd`, or an error. |

- **Result:** type `T` (`float32` or `float64`). The Reynolds number at the steady speed (no unit).
- **Errors:**
  - `ErrInvalidInput` (`*InvalidInputError`): `ar` or `re_max` is not valid. Change the input to a valid value.
  - `ErrOutOfRange` (`*OutOfRangeError`): The answer is above `re_max`. Use an input inside the range of the method.
  - The error of your drag function, unchanged: your drag function gives an error. Correct the drag function.
- **Example:**

```go
value, err := fluidparticles.TerminalReynoldsNumber[float64](100, 100000, fluidparticles.SchillerNaumannDragCoefficient[float64])
fmt.Println(value, err)
```

```text
4.000257503202129 <nil>
```

- **Method:** It solves the balance of gravity and drag by bracketing and bisection.
- **Single precision:** call `TerminalReynoldsNumber[float32]` with `float32` values. The result is a `float32`.

### [`TerminalVelocity`](#terminalvelocity)

- **In plain words:** Tells you how fast a particle falls at a steady speed in a fluid, with the drag law that you give. Use it for sand in water, dust in air and similar jobs.
- **Call:** `TerminalVelocity[T Float](diameter, rhoParticle, rhoFluid, mu, g, reMax T, drag func(T) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `diameter` | `T` | m | particle diameter | It must be more than 0. |
| `rhoParticle` | `T` | kg/m^3 | particle density | It must be more than 0. |
| `rhoFluid` | `T` | kg/m^3 | fluid density | It must be more than 0. |
| `mu` | `T` | Pa s | fluid viscosity | It must be more than 0. |
| `g` | `T` | m/s^2 | gravity | It must be more than 0. |
| `reMax` | `T` | none | the largest Reynolds number that your drag law accepts | It must be more than 0. |
| `drag` | `func(T` | none | your drag function | It takes `Re` and gives `Cd`, or an error. |

- **Result:** type `T` (`float32` or `float64`). The steady speed, in m/s.
- **Errors:**
  - `ErrInvalidInput` (`*InvalidInputError`): An input is not finite, or is 0 or less. Change the input to a valid value.
  - `ErrOutOfRange` (`*OutOfRangeError`): The answer is above `re_max`. Use an input inside the range of the method.
  - The error of your drag function, unchanged: your drag function gives an error. Correct the drag function.
- **Example:**

```go
value, err := fluidparticles.TerminalVelocity[float64](0.001, 2650, 1000, 0.001, 9.81, 100000, fluidparticles.SchillerNaumannDragCoefficient[float64])
fmt.Println(value, err)
```

```text
0.15510134231318198 <nil>
```

- **Method:** It finds the Reynolds number from the force balance, then turns it into a speed.
- **Single precision:** call `TerminalVelocity[float32]` with `float32` values. The result is a `float32`.

### [`StokesRelaxationTime`](#stokesrelaxationtime)

- **In plain words:** Tells you how long a particle needs to adjust to a new fluid speed. A short time means that it follows the fluid fast.
- **Call:** `StokesRelaxationTime[T Float](diameter, rhoParticle, mu T) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `diameter` | `T` | m | particle diameter | It must be more than 0. |
| `rhoParticle` | `T` | kg/m^3 | particle density | It must be more than 0. |
| `mu` | `T` | Pa s | fluid viscosity | It must be more than 0. |

- **Result:** type `T` (`float32` or `float64`). The relaxation time `tau`, in s.
- **Errors:**
  - `ErrInvalidInput` (`*InvalidInputError`): An input is not finite, or is 0 or less. Change the input to a valid value.
- **Example:**

```go
value, err := fluidparticles.StokesRelaxationTime[float64](0.0001, 2650, 0.001)
fmt.Println(value, err)
```

```text
0.0014722222222222224 <nil>
```

- **Method:** It uses the Stokes formula: density times diameter squared, divided by 18 times the viscosity.
- **Single precision:** call `StokesRelaxationTime[float32]` with `float32` values. The result is a `float32`.

### [`StokesTransientDistance`](#stokestransientdistance)

- **In plain words:** Tells you how far a particle has moved some time after it starts to fall or to slow down.
- **Call:** `StokesTransientDistance[T Float](time, tau, v0, vTerminal T) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `time` | `T` | s | time since the start | It must be 0 or more. |
| `tau` | `T` | s | the relaxation time | It must be more than 0. |
| `v0` | `T` | m/s | the speed at the start | It must be finite. |
| `vTerminal` | `T` | m/s | the steady speed | It must be finite. |

- **Result:** type `T` (`float32` or `float64`). The distance moved, in m.
- **Errors:**
  - `ErrInvalidInput` (`*InvalidInputError`): An input is not finite, `time` is negative, or `tau` is 0 or less. Change the input to a valid value.
- **Example:**

```go
value, err := fluidparticles.StokesTransientDistance[float64](0.005, 0.0007, 0, 0.009)
fmt.Println(value, err)
```

```text
3.870498008903565e-05 <nil>
```

- **Method:** It adds up the speed over time in closed form.
- **Single precision:** call `StokesTransientDistance[float32]` with `float32` values. The result is a `float32`.

### [`StokesTransientVelocity`](#stokestransientvelocity)

- **In plain words:** Tells you how fast a particle moves some time after it starts to fall or to slow down.
- **Call:** `StokesTransientVelocity[T Float](time, tau, v0, vTerminal T) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `time` | `T` | s | time since the start | It must be 0 or more. |
| `tau` | `T` | s | the relaxation time | It must be more than 0. |
| `v0` | `T` | m/s | the speed at the start | It must be finite. |
| `vTerminal` | `T` | m/s | the steady speed | It must be finite. |

- **Result:** type `T` (`float32` or `float64`). The speed at `time`, in m/s.
- **Errors:**
  - `ErrInvalidInput` (`*InvalidInputError`): An input is not finite, `time` is negative, or `tau` is 0 or less. Change the input to a valid value.
- **Example:**

```go
value, err := fluidparticles.StokesTransientVelocity[float64](0.005, 0.0007, 0, 0.009)
fmt.Println(value, err)
```

```text
0.00899288558709192 <nil>
```

- **Method:** The speed moves from `v0` to `v_terminal` with an exponential decay.
- **Single precision:** call `StokesTransientVelocity[float32]` with `float32` values. The result is a `float32`.

### `OseenDragCoefficient`

- **In plain words:** Gives the drag on a sphere for slow flow, a little more exact than the Stokes value.

- **Call:** `OseenDragCoefficient[T Float](re T) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `T` | none | the particle Reynolds number | It must be finite, more than 0, and at most 5. |

- **Result:** type `T` (`float32` or `float64`). The drag coefficient `Cd` (no unit).
- **Errors:**
  - `ErrInvalidInput` (`*InvalidInputError`): `re` is not finite, or is 0 or less. Change the input to a valid value.
  - `ErrOutOfRange` (`*OutOfRangeError`): `re` is above 5. The library does not go outside the range of the method. Use an input inside the range of the method.
  - `ErrNoValue` (`*NoValueError`): The result is too large for the number type. Use smaller inputs, or use `float64`.
- **Example:**

```go
value, err := fluidparticles.OseenDragCoefficient[float64](0.5)
fmt.Println(value, err)
```

```text
52.5 <nil>
```

- **Method:** It is the Stokes value with one correction term.
- **Single precision:** call `OseenDragCoefficient[float32]` with `float32` values. The result is a `float32`.

### `SchillerNaumannDragCoefficient`

- **In plain words:** Gives the drag on a sphere for flow from slow up to fast but not yet chaotic. It is a good default for many sand and droplet jobs.

- **Call:** `SchillerNaumannDragCoefficient[T Float](re T) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `T` | none | the particle Reynolds number | It must be finite, more than 0, and at most 1000. |

- **Result:** type `T` (`float32` or `float64`). The drag coefficient `Cd` (no unit).
- **Errors:**
  - `ErrInvalidInput` (`*InvalidInputError`): `re` is not finite, or is 0 or less. Change the input to a valid value.
  - `ErrOutOfRange` (`*OutOfRangeError`): `re` is above 1000. The library does not go outside the range of the method. Use an input inside the range of the method.
  - `ErrNoValue` (`*NoValueError`): The result is too large for the number type. Use smaller inputs, or use `float64`.
- **Example:**

```go
value, err := fluidparticles.SchillerNaumannDragCoefficient[float64](0.5)
fmt.Println(value, err)
```

```text
52.47223781442398 <nil>
```

- **Method:** It is the Stokes value with a correction for faster flow.
- **Single precision:** call `SchillerNaumannDragCoefficient[float32]` with `float32` values. The result is a `float32`.

### `StokesDragCoefficient`

- **In plain words:** Gives the drag on a sphere when the flow is very slow and smooth. Use it for tiny particles in a thick fluid.

- **Call:** `StokesDragCoefficient[T Float](re T) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `T` | none | the particle Reynolds number | It must be finite, more than 0, and at most 1. |

- **Result:** type `T` (`float32` or `float64`). The drag coefficient `Cd` (no unit).
- **Errors:**
  - `ErrInvalidInput` (`*InvalidInputError`): `re` is not finite, or is 0 or less. Change the input to a valid value.
  - `ErrOutOfRange` (`*OutOfRangeError`): `re` is above 1. The library does not go outside the range of the method. Use an input inside the range of the method.
  - `ErrNoValue` (`*NoValueError`): The result is too large for the number type. Use smaller inputs, or use `float64`.
- **Example:**

```go
value, err := fluidparticles.StokesDragCoefficient[float64](0.5)
fmt.Println(value, err)
```

```text
48 <nil>
```

- **Method:** It divides 24 by the Reynolds number.
- **Single precision:** call `StokesDragCoefficient[float32]` with `float32` values. The result is a `float32`.

### `CliftGauvinDragCoefficient`

- **In plain words:** Gives the drag on a sphere over a very wide range of flow speed. Use it when the flow can be fast.

- **Call:** `CliftGauvinDragCoefficient[T Float](re T) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `T` | none | the particle Reynolds number | It must be finite, more than 0, and at most 3e5. |

- **Result:** type `T` (`float32` or `float64`). The drag coefficient `Cd` (no unit).
- **Errors:**
  - `ErrInvalidInput` (`*InvalidInputError`): `re` is not finite, or is 0 or less. Change the input to a valid value.
  - `ErrOutOfRange` (`*OutOfRangeError`): `re` is above 3e5. The library does not go outside the range of the method. Use an input inside the range of the method.
  - `ErrNoValue` (`*NoValueError`): The result is too large for the number type. Use smaller inputs, or use `float64`.
- **Example:**

```go
value, err := fluidparticles.CliftGauvinDragCoefficient[float64](0.5)
fmt.Println(value, err)
```

```text
52.5634321504796 <nil>
```

- **Method:** It uses a published curve fit of measured data.
- **Single precision:** call `CliftGauvinDragCoefficient[float32]` with `float32` values. The result is a `float32`.

### `HaiderLevenspielDragCoefficient`

- **In plain words:** Gives the drag on a sphere with the sphere form of the Haider and Levenspiel fit.

- **Call:** `HaiderLevenspielDragCoefficient[T Float](re T) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `T` | none | the particle Reynolds number | It must be finite, more than 0, and at most 2.6e5. |

- **Result:** type `T` (`float32` or `float64`). The drag coefficient `Cd` (no unit).
- **Errors:**
  - `ErrInvalidInput` (`*InvalidInputError`): `re` is not finite, or is 0 or less. Change the input to a valid value.
  - `ErrOutOfRange` (`*OutOfRangeError`): `re` is above 2.6e5. The library does not go outside the range of the method. Use an input inside the range of the method.
  - `ErrNoValue` (`*NoValueError`): The result is too large for the number type. Use smaller inputs, or use `float64`.
- **Example:**

```go
value, err := fluidparticles.HaiderLevenspielDragCoefficient[float64](0.5)
fmt.Println(value, err)
```

```text
53.540208769812196 <nil>
```

- **Method:** It uses a published curve fit of measured data.
- **Single precision:** call `HaiderLevenspielDragCoefficient[float32]` with `float32` values. The result is a `float32`.

### `MorrisonDragCoefficient`

- **In plain words:** Gives the drag on a sphere for the widest range of the sphere fits of this library.

- **Call:** `MorrisonDragCoefficient[T Float](re T) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `T` | none | the particle Reynolds number | It must be finite, more than 0, and at most 1e6. |

- **Result:** type `T` (`float32` or `float64`). The drag coefficient `Cd` (no unit).
- **Errors:**
  - `ErrInvalidInput` (`*InvalidInputError`): `re` is not finite, or is 0 or less. Change the input to a valid value.
  - `ErrOutOfRange` (`*OutOfRangeError`): `re` is above 1e6. The library does not go outside the range of the method. Use an input inside the range of the method.
  - `ErrNoValue` (`*NoValueError`): The result is too large for the number type. Use smaller inputs, or use `float64`.
- **Example:**

```go
value, err := fluidparticles.MorrisonDragCoefficient[float64](0.5)
fmt.Println(value, err)
```

```text
48.43883825398966 <nil>
```

- **Method:** It uses a published curve fit of measured data.
- **Single precision:** call `MorrisonDragCoefficient[float32]` with `float32` values. The result is a `float32`.

### `GanserDragCoefficient`

- **In plain words:** Gives the drag on a grain of about equal size in all directions (such as a cube or a rounded stone), when you know its sphericity.

- **Call:** `GanserDragCoefficient[T Float](re, sphericity T) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `T` | none | the particle Reynolds number | It must be finite, more than 0, and at most 1e5. |
| `sphericity` | `T` | none | how close the particle is to a sphere | 1 is a sphere. It must be at least 0.1 and at most 1. |

- **Result:** type `T` (`float32` or `float64`). The drag coefficient `Cd` (no unit).
- **Errors:**
  - `ErrInvalidInput` (`*InvalidInputError`): `re` or `sphericity` is not finite, or is 0 or less, or `sphericity` is above 1. Change the input to a valid value.
  - `ErrOutOfRange` (`*OutOfRangeError`): `re` is above 1e5. Use an input inside the range of the method.
  - `ErrOutOfRange` (`*OutOfRangeError`): `sphericity` is below 0.1. Use an input inside the range of the method.
  - `ErrNoValue` (`*NoValueError`): The result is too large for the number type. Use smaller inputs, or use `float64`.
- **Example:**

```go
value, err := fluidparticles.GanserDragCoefficient[float64](10, 0.8)
fmt.Println(value, err)
```

```text
5.1615544752116 <nil>
```

- **Method:** It uses a published curve fit for isometric particles.
- **Single precision:** call `GanserDragCoefficient[float32]` with `float32` values. The result is a `float32`.

### `HaiderLevenspielShapeDragCoefficient`

- **In plain words:** Gives the drag on a grain that is not round, when you know its sphericity.

- **Call:** `HaiderLevenspielShapeDragCoefficient[T Float](re, sphericity T) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `T` | none | the particle Reynolds number | It must be finite, more than 0, and at most 2.6e5. |
| `sphericity` | `T` | none | how close the particle is to a sphere | 1 is a sphere. It must be at least 0.026 and at most 1. |

- **Result:** type `T` (`float32` or `float64`). The drag coefficient `Cd` (no unit).
- **Errors:**
  - `ErrInvalidInput` (`*InvalidInputError`): `re` or `sphericity` is not finite, or is 0 or less, or `sphericity` is above 1. Change the input to a valid value.
  - `ErrOutOfRange` (`*OutOfRangeError`): `re` is above 2.6e5. Use an input inside the range of the method.
  - `ErrOutOfRange` (`*OutOfRangeError`): `sphericity` is below 0.026. Use an input inside the range of the method.
  - `ErrNoValue` (`*NoValueError`): The result is too large for the number type. Use smaller inputs, or use `float64`.
- **Example:**

```go
value, err := fluidparticles.HaiderLevenspielShapeDragCoefficient[float64](10, 0.8)
fmt.Println(value, err)
```

```text
4.773521886024261 <nil>
```

- **Method:** It uses a published curve fit that has the sphericity as a parameter.
- **Single precision:** call `HaiderLevenspielShapeDragCoefficient[float32]` with `float32` values. The result is a `float32`.

### `ChengDragCoefficient`

- **In plain words:** Gives the drag on a sphere with a short formula by Cheng. Use it when you want a simple explicit formula.

- **Call:** `ChengDragCoefficient[T Float](re T) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `T` | none | the particle Reynolds number | It must be finite, more than 0, and at most 2e5. |

- **Result:** type `T` (`float32` or `float64`). The drag coefficient `Cd` (no unit).
- **Errors:**
  - `ErrInvalidInput` (`*InvalidInputError`): `re` is not finite, or is 0 or less. Change the input to a valid value.
  - `ErrOutOfRange` (`*OutOfRangeError`): `re` is above 2e5. The library does not go outside the range of the method. Use an input inside the range of the method.
  - `ErrNoValue` (`*NoValueError`): The result is too large for the number type. Use smaller inputs, or use `float64`.
- **Example:**

```go
value, err := fluidparticles.ChengDragCoefficient[float64](0.5)
fmt.Println(value, err)
```

```text
50.70039475350972 <nil>
```

- **Method:** It adds two simple terms that follow the Reynolds number.
- **Single precision:** call `ChengDragCoefficient[float32]` with `float32` values. The result is a `float32`.

### `KhanRichardsonDragCoefficient`

- **In plain words:** Gives the drag on a sphere with a short formula by Khan and Richardson.

- **Call:** `KhanRichardsonDragCoefficient[T Float](re T) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `T` | none | the particle Reynolds number | It must be finite, more than 0, and at most 1e5. |

- **Result:** type `T` (`float32` or `float64`). The drag coefficient `Cd` (no unit).
- **Errors:**
  - `ErrInvalidInput` (`*InvalidInputError`): `re` is not finite, or is 0 or less. Change the input to a valid value.
  - `ErrOutOfRange` (`*OutOfRangeError`): `re` is above 1e5. The library does not go outside the range of the method. Use an input inside the range of the method.
  - `ErrNoValue` (`*NoValueError`): The result is too large for the number type. Use smaller inputs, or use `float64`.
- **Example:**

```go
value, err := fluidparticles.KhanRichardsonDragCoefficient[float64](0.5)
fmt.Println(value, err)
```

```text
51.32679447944559 <nil>
```

- **Method:** It uses a published explicit curve fit.
- **Single precision:** call `KhanRichardsonDragCoefficient[float32]` with `float32` values. The result is a `float32`.

### `RouseDragCoefficient`

- **In plain words:** Gives the drag on a sphere with the simple formula that Rouse proposed.

- **Call:** `RouseDragCoefficient[T Float](re T) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `T` | none | the particle Reynolds number | It must be finite, more than 0, and at most 2e5. |

- **Result:** type `T` (`float32` or `float64`). The drag coefficient `Cd` (no unit).
- **Errors:**
  - `ErrInvalidInput` (`*InvalidInputError`): `re` is not finite, or is 0 or less. Change the input to a valid value.
  - `ErrOutOfRange` (`*OutOfRangeError`): `re` is above 2e5. The library does not go outside the range of the method. Use an input inside the range of the method.
  - `ErrNoValue` (`*NoValueError`): The result is too large for the number type. Use smaller inputs, or use `float64`.
- **Example:**

```go
value, err := fluidparticles.RouseDragCoefficient[float64](0.5)
fmt.Println(value, err)
```

```text
52.58264068711929 <nil>
```

- **Method:** It uses a published explicit curve fit.
- **Single precision:** call `RouseDragCoefficient[float32]` with `float32` values. The result is a `float32`.

### `SwameeOjhaDragCoefficient`

- **In plain words:** Gives the drag on a sphere with a short formula by Swamee and Ojha.

- **Call:** `SwameeOjhaDragCoefficient[T Float](re T) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `T` | none | the particle Reynolds number | It must be finite, more than 0, and at most 1.5e5. |

- **Result:** type `T` (`float32` or `float64`). The drag coefficient `Cd` (no unit).
- **Errors:**
  - `ErrInvalidInput` (`*InvalidInputError`): `re` is not finite, or is 0 or less. Change the input to a valid value.
  - `ErrOutOfRange` (`*OutOfRangeError`): `re` is above 1.5e5. The library does not go outside the range of the method. Use an input inside the range of the method.
  - `ErrNoValue` (`*NoValueError`): The result is too large for the number type. Use smaller inputs, or use `float64`.
- **Example:**

```go
value, err := fluidparticles.SwameeOjhaDragCoefficient[float64](0.5)
fmt.Println(value, err)
```

```text
51.289693205494174 <nil>
```

- **Method:** It uses a published explicit curve fit.
- **Single precision:** call `SwameeOjhaDragCoefficient[float32]` with `float32` values. The result is a `float32`.

### `ChitesterMinimumFluidizationReynolds`

- **In plain words:** Tells you at which flow the bed starts to float, with the fit of Chitester and others. You only need the Archimedes number.

- **Call:** `ChitesterMinimumFluidizationReynolds[T Float](ar T) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ar` | `T` | none | the Archimedes number | It must be finite and 0 or more. |

- **Result:** type `T` (`float32` or `float64`). The Reynolds number at minimum fluidization (no unit).
- **Errors:**
  - `ErrInvalidInput` (`*InvalidInputError`): `ar` is not finite or is negative. Change the input to a valid value.
- **Example:**

```go
value, err := fluidparticles.ChitesterMinimumFluidizationReynolds[float64](1000)
fmt.Println(value, err)
```

```text
0.8480963853849645 <nil>
```

- **Method:** It uses a published curve fit.
- **Single precision:** call `ChitesterMinimumFluidizationReynolds[float32]` with `float32` values. The result is a `float32`.

### `ErgunMinimumFluidizationReynolds`

- **In plain words:** Tells you at which flow the bed starts to float, when you know the grain shape and the bed voidage.

- **Call:** `ErgunMinimumFluidizationReynolds[T Float](ar, voidage, sphericity T) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ar` | `T` | none | the Archimedes number | It must be finite and 0 or more. |
| `voidage` | `T` | none | the empty part of the bed at that point | It must be more than 0 and less than 1. |
| `sphericity` | `T` | none | how close the grain is to a sphere | It must be more than 0 and at most 1. |

- **Result:** type `T` (`float32` or `float64`). The Reynolds number at minimum fluidization (no unit).
- **Errors:**
  - `ErrInvalidInput` (`*InvalidInputError`): An input is not finite or is out of its limits. Change the input to a valid value.
- **Example:**

```go
value, err := fluidparticles.ErgunMinimumFluidizationReynolds[float64](1000, 0.45, 0.8)
fmt.Println(value, err)
```

```text
0.6986265375212073 <nil>
```

- **Method:** It solves the Ergun balance between the weight of the bed and the pressure drop.
- **Single precision:** call `ErgunMinimumFluidizationReynolds[float32]` with `float32` values. The result is a `float32`.

### `GraceMinimumFluidizationReynolds`

- **In plain words:** Tells you at which flow the bed starts to float, with the fit of Grace. You only need the Archimedes number.

- **Call:** `GraceMinimumFluidizationReynolds[T Float](ar T) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ar` | `T` | none | the Archimedes number | It must be finite and 0 or more. |

- **Result:** type `T` (`float32` or `float64`). The Reynolds number at minimum fluidization (no unit).
- **Errors:**
  - `ErrInvalidInput` (`*InvalidInputError`): `ar` is not finite or is negative. Change the input to a valid value.
- **Example:**

```go
value, err := fluidparticles.GraceMinimumFluidizationReynolds[float64](1000)
fmt.Println(value, err)
```

```text
0.739935576160515 <nil>
```

- **Method:** It uses a published curve fit.
- **Single precision:** call `GraceMinimumFluidizationReynolds[float32]` with `float32` values. The result is a `float32`.

### `WenYuMinimumFluidizationReynolds`

- **In plain words:** Tells you at which flow the bed starts to float, with the fit of Wen and Yu. You only need the Archimedes number.

- **Call:** `WenYuMinimumFluidizationReynolds[T Float](ar T) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ar` | `T` | none | the Archimedes number | It must be finite and 0 or more. |

- **Result:** type `T` (`float32` or `float64`). The Reynolds number at minimum fluidization (no unit).
- **Errors:**
  - `ErrInvalidInput` (`*InvalidInputError`): `ar` is not finite or is negative. Change the input to a valid value.
- **Example:**

```go
value, err := fluidparticles.WenYuMinimumFluidizationReynolds[float64](1000)
fmt.Println(value, err)
```

```text
0.6000000000000001 <nil>
```

- **Method:** It uses a published curve fit.
- **Single precision:** call `WenYuMinimumFluidizationReynolds[float32]` with `float32` values. The result is a `float32`.

### `ExpandedBedVoidage`

- **In plain words:** Tells you how open a bed of particles becomes when fluid flows up through it at a given speed.

- **Call:** `ExpandedBedVoidage[T Float](velocity, vTerminal, n T) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `velocity` | `T` | m/s | the upward fluid speed | It must be finite and 0 or more. |
| `vTerminal` | `T` | m/s | the speed of one particle alone | It must be more than 0. |
| `n` | `T` | none | the exponent | It must be more than 0. |

- **Result:** type `T` (`float32` or `float64`). The voidage (no unit).
- **Errors:**
  - `ErrInvalidInput` (`*InvalidInputError`): An input is not finite or is out of its limits. Change the input to a valid value.
  - `ErrNoValue` (`*NoValueError`): `velocity` is above `v_terminal`. Use smaller inputs, or use `float64`.
- **Example:**

```go
value, err := fluidparticles.ExpandedBedVoidage[float64](0.005, 0.01, 4.65)
fmt.Println(value, err)
```

```text
0.8615140539504876 <nil>
```

- **Method:** It reverses the hindered settling formula: the voidage is the speed ratio to the power 1 over `n`.
- **Single precision:** call `ExpandedBedVoidage[float32]` with `float32` values. The result is a `float32`.

### `GarsideAlDibouniExponent`

- **In plain words:** Gives the exponent for the slowdown of a crowd of particles, with the method of Garside and Al-Dibouni.

- **Call:** `GarsideAlDibouniExponent[T Float](re T) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `T` | none | the particle Reynolds number | It must be finite and 0 or more. |

- **Result:** type `T` (`float32` or `float64`). The exponent `n` (no unit).
- **Errors:**
  - `ErrInvalidInput` (`*InvalidInputError`): `re` is not finite or is negative. Change the input to a valid value.
- **Example:**

```go
value, err := fluidparticles.GarsideAlDibouniExponent[float64](10)
fmt.Println(value, err)
```

```text
4.037547921029502 <nil>
```

- **Method:** It uses the published Garside and Al-Dibouni fit.
- **Single precision:** call `GarsideAlDibouniExponent[float32]` with `float32` values. The result is a `float32`.

### `HinderedSettlingVelocity`

- **In plain words:** Tells you how fast a particle settles in a crowd, when you know how fast it settles alone.

- **Call:** `HinderedSettlingVelocity[T Float](vTerminal, voidage, n T) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `vTerminal` | `T` | m/s | the speed of one particle alone | It must be finite. |
| `voidage` | `T` | none | the part of the volume that is fluid | It must be more than 0 and at most 1. |
| `n` | `T` | none | the exponent from one of the exponent functions | It must be 0 or more. |

- **Result:** type `T` (`float32` or `float64`). The hindered speed, in m/s.
- **Errors:**
  - `ErrInvalidInput` (`*InvalidInputError`): An input is not finite or is out of its limits. Change the input to a valid value.
- **Example:**

```go
value, err := fluidparticles.HinderedSettlingVelocity[float64](0.01, 0.6, 4.65)
fmt.Println(value, err)
```

```text
0.0009298294864783892 <nil>
```

- **Method:** It multiplies the single-particle speed by the voidage to the power `n`.
- **Single precision:** call `HinderedSettlingVelocity[float32]` with `float32` values. The result is a `float32`.

### `RichardsonZakiExponent`

- **In plain words:** Gives the exponent that tells how strongly a crowd of particles slows the settling. It also counts the effect of the tube wall.

- **Call:** `RichardsonZakiExponent[T Float](re, wallRatio T) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `T` | none | the particle Reynolds number | It must be finite and 0 or more. |
| `wallRatio` | `T` | none | particle diameter divided by tube diameter | It must be 0 or more and less than 1. |

- **Result:** type `T` (`float32` or `float64`). The exponent `n` (no unit).
- **Errors:**
  - `ErrInvalidInput` (`*InvalidInputError`): `re` or `wall_ratio` is not finite or is out of its limits. Change the input to a valid value.
- **Example:**

```go
value, err := fluidparticles.RichardsonZakiExponent[float64](10, 0.01)
fmt.Println(value, err)
```

```text
3.677739726773423 <nil>
```

- **Method:** It uses the published Richardson and Zaki fit.
- **Single precision:** call `RichardsonZakiExponent[float32]` with `float32` values. The result is a `float32`.

### `RoweExponent`

- **In plain words:** Gives the exponent for the slowdown of a crowd of particles, with the method of Rowe.

- **Call:** `RoweExponent[T Float](re T) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `T` | none | the particle Reynolds number | It must be finite and 0 or more. |

- **Result:** type `T` (`float32` or `float64`). The exponent `n` (no unit).
- **Errors:**
  - `ErrInvalidInput` (`*InvalidInputError`): `re` is not finite or is negative. Change the input to a valid value.
- **Example:**

```go
value, err := fluidparticles.RoweExponent[float64](10)
fmt.Println(value, err)
```

```text
3.530874905127059 <nil>
```

- **Method:** It uses the published Rowe fit.
- **Single precision:** call `RoweExponent[float32]` with `float32` values. The result is a `float32`.

### `DragCoefficient`

- **In plain words:** Gives the drag coefficient with the law that you choose. Use it when the law is a setting of your program.

- **Call:** `DragCoefficient[T Float](law DragLaw[T], re T) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `law` | `DragLaw[T]` | none | the drag law (`DragLaw`) | Some laws carry a sphericity or other shape values. |
| `re` | `T` | none | the particle Reynolds number | It must be more than 0 and in the range of the law. |

- **Result:** type `T` (`float32` or `float64`). The drag coefficient `Cd` (no unit).
- **Errors:**
  - `ErrInvalidInput` (`*InvalidInputError`): An input is not valid for the law. Change the input to a valid value.
  - `ErrOutOfRange` (`*OutOfRangeError`): An input is outside the range of the law. Use an input inside the range of the method.
- **Example:**

```go
value, err := fluidparticles.DragCoefficient(fluidparticles.NewSchillerNaumannDragLaw[float64](), 10)
fmt.Println(value, err)
```

```text
4.151065940489262 <nil>
```

- **Method:** It calls the function of the law that you choose.
- **Single precision:** call `DragCoefficient[float32]` with `float32` values. The result is a `float32`.

### `SettlingVelocity`

- **In plain words:** Tells you how fast a particle falls at a steady speed, with the drag law that you choose.

- **Call:** `SettlingVelocity[T Float](law DragLaw[T], diameter, rhoParticle, rhoFluid, mu, g T) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `law` | `DragLaw[T]` | none | the drag law (`DragLaw`) | The law `Ceylan` is not allowed here. |
| `diameter` | `T` | m | particle diameter | It must be more than 0. |
| `rhoParticle` | `T` | kg/m^3 | particle density | It must be more than 0. |
| `rhoFluid` | `T` | kg/m^3 | fluid density | It must be more than 0. |
| `mu` | `T` | Pa s | fluid viscosity | It must be more than 0. |
| `g` | `T` | m/s^2 | gravity | It must be more than 0. |

- **Result:** type `T` (`float32` or `float64`). The steady speed, in m/s.
- **Errors:**
  - `ErrInvalidInput` (`*InvalidInputError`): An input is not valid. Change the input to a valid value.
  - `ErrOutOfRange` (`*OutOfRangeError`): The answer is outside the range of the law. Use an input inside the range of the method.
- **Example:**

```go
value, err := fluidparticles.SettlingVelocity(fluidparticles.NewSchillerNaumannDragLaw[float64](), 0.001, 2650, 1000, 0.001, 9.81)
fmt.Println(value, err)
```

```text
0.15510134231318198 <nil>
```

- **Method:** It runs the terminal velocity solver with the drag function of the law.
- **Single precision:** call `SettlingVelocity[float32]` with `float32` values. The result is a `float32`.

### `ArchimedesNumber`

- **In plain words:** Tells you how strongly gravity drives a particle through a fluid, compared with the drag of the fluid. You need it to find the terminal speed.

- **Call:** `ArchimedesNumber[T Float](diameter, rhoParticle, rhoFluid, mu, g T) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `diameter` | `T` | m | particle diameter | It must be more than 0. |
| `rhoParticle` | `T` | kg/m^3 | particle density | It must be more than 0. |
| `rhoFluid` | `T` | kg/m^3 | fluid density | It must be more than 0. |
| `mu` | `T` | Pa s | fluid viscosity | It must be more than 0. |
| `g` | `T` | m/s^2 | gravity | It must be more than 0. |

- **Result:** type `T` (`float32` or `float64`). The Archimedes number `Ar` (no unit).
- **Errors:**
  - `ErrInvalidInput` (`*InvalidInputError`): An input is not finite, or is 0 or less. Change the input to a valid value.
  - `ErrNoValue` (`*NoValueError`): The result is too large for the number type. Use smaller inputs, or use `float64`.
- **Example:**

```go
value, err := fluidparticles.ArchimedesNumber[float64](0.0001, 2650, 1000, 0.001, 9.81)
fmt.Println(value, err)
```

```text
16.186500000000002 <nil>
```

- **Method:** It combines the density difference, gravity, diameter and viscosity in one number.
- **Single precision:** call `ArchimedesNumber[float32]` with `float32` values. The result is a `float32`.

### `PackedBedReynoldsNumber`

- **In plain words:** Tells you if the flow between the grains of a packed bed is smooth or turbulent. Use it for a bed of particles, not for one particle.

- **Call:** `PackedBedReynoldsNumber[T Float](velocity, diameter, rhoFluid, mu, voidage T) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `velocity` | `T` | m/s | speed of the fluid if the bed were empty | It must be finite. |
| `diameter` | `T` | m | grain diameter | It must be more than 0. |
| `rhoFluid` | `T` | kg/m^3 | fluid density | It must be more than 0. |
| `mu` | `T` | Pa s | fluid viscosity | It must be more than 0. |
| `voidage` | `T` | none | the part of the bed volume that is empty | It must be more than 0 and less than 1. |

- **Result:** type `T` (`float32` or `float64`). The bed Reynolds number `Re'` (no unit).
- **Errors:**
  - `ErrInvalidInput` (`*InvalidInputError`): An input is not finite, or a positive input is 0 or less. Change the input to a valid value.
  - `ErrInvalidInput` (`*InvalidInputError`): `voidage` is 0 or less, or 1 or more. Change the input to a valid value.
  - `ErrNoValue` (`*NoValueError`): The result is too large for the number type. Use smaller inputs, or use `float64`.
- **Example:**

```go
value, err := fluidparticles.PackedBedReynoldsNumber[float64](0.05, 0.002, 1000, 0.001, 0.4)
fmt.Println(value, err)
```

```text
166.66666666666669 <nil>
```

- **Method:** It takes the particle Reynolds number and divides it by one minus the voidage.
- **Single precision:** call `PackedBedReynoldsNumber[float32]` with `float32` values. The result is a `float32`.

### `ParticleReynoldsNumber`

- **In plain words:** Tells you if the flow around a moving particle is smooth or turbulent. You need it before you pick a drag law.

- **Call:** `ParticleReynoldsNumber[T Float](velocity, diameter, rhoFluid, mu T) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `velocity` | `T` | m/s | speed of the particle against the fluid | It must be finite. |
| `diameter` | `T` | m | particle diameter | It must be more than 0. |
| `rhoFluid` | `T` | kg/m^3 | fluid density | It must be more than 0. |
| `mu` | `T` | Pa s | fluid viscosity | It must be more than 0. |

- **Result:** type `T` (`float32` or `float64`). The Reynolds number `Re` (no unit).
- **Errors:**
  - `ErrInvalidInput` (`*InvalidInputError`): An input is not finite, or a positive input is 0 or less. Change the input to a valid value.
  - `ErrNoValue` (`*NoValueError`): The result is too large for the number type. Use smaller inputs, or use `float64`.
- **Example:**

```go
value, err := fluidparticles.ParticleReynoldsNumber[float64](0.5, 0.0001, 1000, 0.001)
fmt.Println(value, err)
```

```text
50 <nil>
```

- **Method:** It multiplies density, speed and diameter, and divides by the viscosity.
- **Single precision:** call `ParticleReynoldsNumber[float32]` with `float32` values. The result is a `float32`.

### `ErgunPressureGradient`

- **In plain words:** Tells you how much pressure you lose for each metre of a packed bed. Use it to size a pump or a column.

- **Call:** `ErgunPressureGradient[T Float](diameter, voidage, velocity, rhoFluid, mu T) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `diameter` | `T` | m | grain diameter | It must be more than 0. |
| `voidage` | `T` | none | the part of the bed volume that is empty | It must be more than 0 and less than 1. |
| `velocity` | `T` | m/s | speed of the fluid if the bed were empty | It must be 0 or more. |
| `rhoFluid` | `T` | kg/m^3 | fluid density | It must be more than 0. |
| `mu` | `T` | Pa s | fluid viscosity | It must be more than 0. |

- **Result:** type `T` (`float32` or `float64`). The pressure drop for each metre of bed, in Pa/m.
- **Errors:**
  - `ErrInvalidInput` (`*InvalidInputError`): An input is not finite or is out of its limits. Change the input to a valid value.
- **Example:**

```go
value, err := fluidparticles.ErgunPressureGradient[float64](0.002, 0.4, 0.05, 1000, 0.001)
fmt.Println(value, err)
```

```text
31054.687499999993 <nil>
```

- **Method:** It adds a viscous term and an inertial term (the Ergun equation).
- **Single precision:** call `ErgunPressureGradient[float32]` with `float32` values. The result is a `float32`.

### `ErgunSuperficialVelocity`

- **In plain words:** Tells you how fast the fluid can flow through a packed bed for a pressure loss that you allow.

- **Call:** `ErgunSuperficialVelocity[T Float](diameter, voidage, gradient, rhoFluid, mu T) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `diameter` | `T` | m | grain diameter | It must be more than 0. |
| `voidage` | `T` | none | the part of the bed volume that is empty | It must be more than 0 and less than 1. |
| `gradient` | `T` | Pa/m | the allowed pressure drop for each metre | It must be 0 or more. |
| `rhoFluid` | `T` | kg/m^3 | fluid density | It must be more than 0. |
| `mu` | `T` | Pa s | fluid viscosity | It must be more than 0. |

- **Result:** type `T` (`float32` or `float64`). The speed of the fluid if the bed were empty, in m/s.
- **Errors:**
  - `ErrInvalidInput` (`*InvalidInputError`): An input is not finite or is out of its limits. Change the input to a valid value.
- **Example:**

```go
value, err := fluidparticles.ErgunSuperficialVelocity[float64](0.002, 0.4, 5000, 1000, 0.001)
fmt.Println(value, err)
```

```text
0.014978624277477112 <nil>
```

- **Method:** It solves the Ergun equation for the speed.
- **Single precision:** call `ErgunSuperficialVelocity[float32]` with `float32` values. The result is a `float32`.

### `KozenyCarmanPressureGradient`

- **In plain words:** Tells you the pressure loss for each metre of a packed bed when the flow is slow.

- **Call:** `KozenyCarmanPressureGradient[T Float](diameter, voidage, velocity, rhoFluid, mu T) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `diameter` | `T` | m | grain diameter | It must be more than 0. |
| `voidage` | `T` | none | the part of the bed volume that is empty | It must be more than 0 and less than 1. |
| `velocity` | `T` | m/s | speed of the fluid if the bed were empty | It must be 0 or more. |
| `rhoFluid` | `T` | kg/m^3 | fluid density | It must be more than 0. |
| `mu` | `T` | Pa s | fluid viscosity | It must be more than 0. |

- **Result:** type `T` (`float32` or `float64`). The pressure drop for each metre of bed, in Pa/m.
- **Errors:**
  - `ErrInvalidInput` (`*InvalidInputError`): An input is not finite or is out of its limits. Change the input to a valid value.
  - `ErrOutOfRange` (`*OutOfRangeError`): The bed Reynolds number is above 10. Use an input inside the range of the method.
- **Example:**

```go
value, err := fluidparticles.KozenyCarmanPressureGradient[float64](0.002, 0.4, 0.0005, 1000, 0.001)
fmt.Println(value, err)
```

```text
126.56249999999997 <nil>
```

- **Method:** It uses the Kozeny-Carman equation, which holds for slow flow.
- **Single precision:** call `KozenyCarmanPressureGradient[float32]` with `float32` values. The result is a `float32`.

### `KtaPressureGradient`

- **In plain words:** Tells you the pressure loss for each metre of a packed bed, with the KTA rule. Use it for beds with a voidage in a narrow band.

- **Call:** `KtaPressureGradient[T Float](diameter, voidage, velocity, rhoFluid, mu T) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `diameter` | `T` | m | grain diameter | It must be more than 0. |
| `voidage` | `T` | none | the part of the bed volume that is empty | It must be more than 0 and less than 1. |
| `velocity` | `T` | m/s | speed of the fluid if the bed were empty | It must be 0 or more. |
| `rhoFluid` | `T` | kg/m^3 | fluid density | It must be more than 0. |
| `mu` | `T` | Pa s | fluid viscosity | It must be more than 0. |

- **Result:** type `T` (`float32` or `float64`). The pressure drop for each metre of bed, in Pa/m.
- **Errors:**
  - `ErrInvalidInput` (`*InvalidInputError`): An input is not finite or is out of its limits. Change the input to a valid value.
  - `ErrOutOfRange` (`*OutOfRangeError`): `voidage` is below 0.36 or above 0.42. Use an input inside the range of the method.
  - `ErrOutOfRange` (`*OutOfRangeError`): The bed Reynolds number is outside 1 to 1e5. Use an input inside the range of the method.
- **Example:**

```go
value, err := fluidparticles.KtaPressureGradient[float64](0.002, 0.4, 0.05, 1000, 0.001)
fmt.Println(value, err)
```

```text
32327.430656165372 <nil>
```

- **Method:** It uses the KTA correlation.
- **Single precision:** call `KtaPressureGradient[float32]` with `float32` values. The result is a `float32`.

### `StokesTerminalVelocity`

- **In plain words:** Tells you how fast a small particle falls in a thick fluid. It is the quick closed formula for slow flow.

- **Call:** `StokesTerminalVelocity[T Float](diameter, rhoParticle, rhoFluid, mu, g T) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `diameter` | `T` | m | particle diameter | It must be more than 0. |
| `rhoParticle` | `T` | kg/m^3 | particle density | It must be more than 0. |
| `rhoFluid` | `T` | kg/m^3 | fluid density | It must be more than 0. |
| `mu` | `T` | Pa s | fluid viscosity | It must be more than 0. |
| `g` | `T` | m/s^2 | gravity | It must be more than 0. |

- **Result:** type `T` (`float32` or `float64`). The steady speed, in m/s.
- **Errors:**
  - `ErrInvalidInput` (`*InvalidInputError`): An input is not finite, or is 0 or less. Change the input to a valid value.
  - `ErrOutOfRange` (`*OutOfRangeError`): The particle Reynolds number of the answer is above 1. Use an input inside the range of the method.
- **Example:**

```go
value, err := fluidparticles.StokesTerminalVelocity[float64](0.0001, 2650, 1000, 0.001, 9.81)
fmt.Println(value, err)
```

```text
0.0089925 <nil>
```

- **Method:** It uses the Stokes formula: gravity times diameter squared times the density difference, divided by 18 times the viscosity.
- **Single precision:** call `StokesTerminalVelocity[float32]` with `float32` values. The result is a `float32`.

### `TerminalReynoldsNumber`

- **In plain words:** Finds the Reynolds number of a particle that falls at its steady speed. Use it when you pick the drag law yourself.

- **Call:** `TerminalReynoldsNumber[T Float](ar, reMax T, drag func(T) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ar` | `T` | none | the Archimedes number | It must be finite and 0 or more. |
| `reMax` | `T` | none | the largest Reynolds number that your drag law accepts | It must be finite and more than 0. |
| `drag` | `func(T` | none | your drag function | It takes `Re` and gives `Cd`, or an error. |

- **Result:** type `T` (`float32` or `float64`). The Reynolds number at the steady speed (no unit).
- **Errors:**
  - `ErrInvalidInput` (`*InvalidInputError`): `ar` or `re_max` is not valid. Change the input to a valid value.
  - `ErrOutOfRange` (`*OutOfRangeError`): The answer is above `re_max`. Use an input inside the range of the method.
  - The error of your drag function, unchanged: your drag function gives an error. Correct the drag function.
- **Example:**

```go
value, err := fluidparticles.TerminalReynoldsNumber[float64](100, 100000, fluidparticles.SchillerNaumannDragCoefficient[float64])
fmt.Println(value, err)
```

```text
4.000257503202129 <nil>
```

- **Method:** It solves the balance of gravity and drag by bracketing and bisection.
- **Single precision:** call `TerminalReynoldsNumber[float32]` with `float32` values. The result is a `float32`.

### `TerminalVelocity`

- **In plain words:** Tells you how fast a particle falls at a steady speed in a fluid, with the drag law that you give. Use it for sand in water, dust in air and similar jobs.

- **Call:** `TerminalVelocity[T Float](diameter, rhoParticle, rhoFluid, mu, g, reMax T, drag func(T) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `diameter` | `T` | m | particle diameter | It must be more than 0. |
| `rhoParticle` | `T` | kg/m^3 | particle density | It must be more than 0. |
| `rhoFluid` | `T` | kg/m^3 | fluid density | It must be more than 0. |
| `mu` | `T` | Pa s | fluid viscosity | It must be more than 0. |
| `g` | `T` | m/s^2 | gravity | It must be more than 0. |
| `reMax` | `T` | none | the largest Reynolds number that your drag law accepts | It must be more than 0. |
| `drag` | `func(T` | none | your drag function | It takes `Re` and gives `Cd`, or an error. |

- **Result:** type `T` (`float32` or `float64`). The steady speed, in m/s.
- **Errors:**
  - `ErrInvalidInput` (`*InvalidInputError`): An input is not finite, or is 0 or less. Change the input to a valid value.
  - `ErrOutOfRange` (`*OutOfRangeError`): The answer is above `re_max`. Use an input inside the range of the method.
  - The error of your drag function, unchanged: your drag function gives an error. Correct the drag function.
- **Example:**

```go
value, err := fluidparticles.TerminalVelocity[float64](0.001, 2650, 1000, 0.001, 9.81, 100000, fluidparticles.SchillerNaumannDragCoefficient[float64])
fmt.Println(value, err)
```

```text
0.15510134231318198 <nil>
```

- **Method:** It finds the Reynolds number from the force balance, then turns it into a speed.
- **Single precision:** call `TerminalVelocity[float32]` with `float32` values. The result is a `float32`.

### `StokesRelaxationTime`

- **In plain words:** Tells you how long a particle needs to adjust to a new fluid speed. A short time means that it follows the fluid fast.

- **Call:** `StokesRelaxationTime[T Float](diameter, rhoParticle, mu T) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `diameter` | `T` | m | particle diameter | It must be more than 0. |
| `rhoParticle` | `T` | kg/m^3 | particle density | It must be more than 0. |
| `mu` | `T` | Pa s | fluid viscosity | It must be more than 0. |

- **Result:** type `T` (`float32` or `float64`). The relaxation time `tau`, in s.
- **Errors:**
  - `ErrInvalidInput` (`*InvalidInputError`): An input is not finite, or is 0 or less. Change the input to a valid value.
- **Example:**

```go
value, err := fluidparticles.StokesRelaxationTime[float64](0.0001, 2650, 0.001)
fmt.Println(value, err)
```

```text
0.0014722222222222224 <nil>
```

- **Method:** It uses the Stokes formula: density times diameter squared, divided by 18 times the viscosity.
- **Single precision:** call `StokesRelaxationTime[float32]` with `float32` values. The result is a `float32`.

### `StokesTransientDistance`

- **In plain words:** Tells you how far a particle has moved some time after it starts to fall or to slow down.

- **Call:** `StokesTransientDistance[T Float](time, tau, v0, vTerminal T) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `time` | `T` | s | time since the start | It must be 0 or more. |
| `tau` | `T` | s | the relaxation time | It must be more than 0. |
| `v0` | `T` | m/s | the speed at the start | It must be finite. |
| `vTerminal` | `T` | m/s | the steady speed | It must be finite. |

- **Result:** type `T` (`float32` or `float64`). The distance moved, in m.
- **Errors:**
  - `ErrInvalidInput` (`*InvalidInputError`): An input is not finite, `time` is negative, or `tau` is 0 or less. Change the input to a valid value.
- **Example:**

```go
value, err := fluidparticles.StokesTransientDistance[float64](0.005, 0.0007, 0, 0.009)
fmt.Println(value, err)
```

```text
3.870498008903565e-05 <nil>
```

- **Method:** It adds up the speed over time in closed form.
- **Single precision:** call `StokesTransientDistance[float32]` with `float32` values. The result is a `float32`.

### `StokesTransientVelocity`

- **In plain words:** Tells you how fast a particle moves some time after it starts to fall or to slow down.

- **Call:** `StokesTransientVelocity[T Float](time, tau, v0, vTerminal T) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `time` | `T` | s | time since the start | It must be 0 or more. |
| `tau` | `T` | s | the relaxation time | It must be more than 0. |
| `v0` | `T` | m/s | the speed at the start | It must be finite. |
| `vTerminal` | `T` | m/s | the steady speed | It must be finite. |

- **Result:** type `T` (`float32` or `float64`). The speed at `time`, in m/s.
- **Errors:**
  - `ErrInvalidInput` (`*InvalidInputError`): An input is not finite, `time` is negative, or `tau` is 0 or less. Change the input to a valid value.
- **Example:**

```go
value, err := fluidparticles.StokesTransientVelocity[float64](0.005, 0.0007, 0, 0.009)
fmt.Println(value, err)
```

```text
0.00899288558709192 <nil>
```

- **Method:** The speed moves from `v0` to `v_terminal` with an exponential decay.
- **Single precision:** call `StokesTransientVelocity[float32]` with `float32` values. The result is a `float32`.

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
