# Visual Basic: ricemath-fluid-particles

**Languages:** [Rust](https://github.com/ricemath/ricemath-fluid-particles/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fluid-particles/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fluid-particles/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-fluid-particles/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-fluid-particles/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-fluid-particles/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-fluid-particles/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-fluid-particles/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-fluid-particles/blob/main/docs/ada.md) | [COBOL](https://github.com/ricemath/ricemath-fluid-particles/blob/main/cobol/README.md) | [Kotlin](https://github.com/ricemath/ricemath-fluid-particles/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-fluid-particles/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-fluid-particles/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-fluid-particles/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-fluid-particles/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-fluid-particles/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-fluid-particles/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-fluid-particles/blob/main/vb/README.md)

This library calculates particle drag, settling speed and pressure loss in packed beds.
A Visual Basic program calls the C# assembly `RiceMath.FluidParticles`. It gives the same results in
`Double` and `Single` precision. There is no second wrapper.

This page is for VB.NET with .NET 10 or newer. VBA in Office is not covered: for Excel, use the page
[Excel](https://github.com/ricemath/ricemath-fluid-particles/blob/main/docs/excel.md).

## Install

The package is not on a package index. Build it from the source folder:

1. Build the C library: `cargo build --release -p ricemath-fluid-particles-capi`.
2. In your project file, add a project reference to the assembly:
   `<ProjectReference Include="csharp/src/RiceMath.FluidParticles.csproj" />`
   (or run `dotnet add reference csharp/src/RiceMath.FluidParticles.csproj`).
3. Set the environment variable `RICEMATH_FLUID_PARTICLES_LIB` to the full path of the C library
   (from `target/release/`) before you run your program.

The example project is `vb/example/Example.vbproj`. Use `Option Strict On` and `Option Explicit On`.

## Complete example

Save this as `Program.vb` in a project that references the assembly:

```vb
Imports System
Imports RiceMath.FluidParticles

Module Example
    Sub Main()
        Console.WriteLine(FluidParticles.StokesDragCoefficient(0.5))
        Try
            FluidParticles.StokesDragCoefficient(-1.0)
        Catch ex As FluidParticlesException
            Console.WriteLine("{0}: {1}", ex.Kind, ex.Field)
        End Try
        Dim result As MeasuredResult = FluidParticles.StokesDragCoefficient(New Measured(0.99, 0.01))
        Console.WriteLine(result)
        Console.WriteLine("{0} +/- {1}", result.Value, result.StdDev)
        For Each note As String In result.Warnings
            Console.WriteLine("Note: {0}", note)
        Next
    End Sub
End Module
```

Output:

```text
48
InvalidInput: re
stokes_drag_coefficient = 24.242424242424242 +/- 0.24487297214569942 [near_limit at re]
24.242424242424242 +/- 0.24487297214569942
Note: near_limit at re
```

## Errors

A failed call throws `FluidParticlesException`. Read `Kind` for the category (`ErrorKind`) and `Field`
for the name of the input that the library rejected. `Position` is the zero-based position of that
input, or `Nothing`. `Reason` is a short text. The example catches an invalid Reynolds number: it
prints `InvalidInput: re`. The program goes on after the exception.

## Numbers with an uncertainty

Each calculation function also takes one `Measured(value, stdDev)` for each plain argument, in the same
order. Use `Measured.Exact(x)` for an input with no uncertainty. The result is a `MeasuredResult`
with `Value`, `StdDev`, `Gradient` and `Warnings`. The standard deviation uses the unit of the input.
`Value` has the same bits as the plain result.

A `Warnings` entry is a note. The note `near_limit at re` says that the input `re` is near the end
of the range of the method. A note is not a failure. A negative, infinite or NaN standard deviation
throws `FluidParticlesException` with `Kind` equal to `ErrorKind.BadStdDev`.

For correlated inputs call the method with the ending `Propagate`. Give it arrays of values and standard
deviations, and a correlation matrix (`Double(,)`, or `Nothing` for independent inputs). When
`IsAvailable` is false, `Reason` tells why, and reading `Value` throws an exception with
`Kind` equal to `ErrorKind.Unavailable`.

## Functions

All methods are shared members of `FluidParticles`. Use `Double` arguments for a `Double` result,
or `Single` arguments for a `Single` result. The `law` input is a `DragLaw` value. Use one consistent
unit system for each call. The units below are SI. Every numeric input must be finite and must meet
the limits of its function. An input outside its domain throws `InvalidInput`. A result too large
for its number type throws `NoValue`.

Each function has one section below, with its inputs, its unit and its result. The names are the same as
in the page [C# and .NET](https://github.com/ricemath/ricemath-fluid-particles/blob/main/csharp/README.md).
Two functions of the C header, `error_kind` and `error_kind_name`, have no method: the exception
already has the kind.

Not in this language: batch_kernel, stokes_drag_coefficient_batch, oseen_drag_coefficient_batch, rouse_drag_coefficient_batch.

These four Rust batch helpers have no C function. Call the scalar method in a loop.

### ParticleReynoldsNumber

**In plain words:** Tells you if the flow around a moving particle is smooth or turbulent. You need it before you pick a drag law.

**Inputs:**
- `velocity`: speed of the particle against the fluid, in m/s. It must be finite.
- `diameter`: particle diameter, in m. It must be more than 0.
- `rhoFluid`: fluid density, in kg/m^3. It must be more than 0.
- `mu`: fluid viscosity, in Pa s. It must be more than 0.

**Result:** The Reynolds number `Re` (no unit).

### PackedBedReynoldsNumber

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

### ArchimedesNumber

**In plain words:** Tells you how strongly gravity drives a particle through a fluid, compared with the drag of the fluid. You need it to find the terminal speed.

**Inputs:**
- `diameter`: particle diameter, in m. It must be more than 0.
- `rhoParticle`: particle density, in kg/m^3. It must be more than 0.
- `rhoFluid`: fluid density, in kg/m^3. It must be more than 0.
- `mu`: fluid viscosity, in Pa s. It must be more than 0.
- `g`: gravity, in m/s^2. It must be more than 0.

**Result:** The Archimedes number `Ar` (no unit).

### StokesDragCoefficient

**In plain words:** Gives the drag on a sphere when the flow is very slow and smooth. Use it for tiny particles in a thick fluid.

**Inputs:**
- `re`: the particle Reynolds number (no unit). It must be finite, more than 0, and at most 1.

**Result:** The drag coefficient `Cd` (no unit).

**It fails when:**
- `re` is not finite, or is 0 or less (`InvalidInput`).
- `re` is above 1 (`OutOfRange`). The crate does not go outside the range of the method.

### OseenDragCoefficient

**In plain words:** Gives the drag on a sphere for slow flow, a little more exact than the Stokes value.

**Inputs:**
- `re`: the particle Reynolds number (no unit). It must be finite, more than 0, and at most 5.

**Result:** The drag coefficient `Cd` (no unit).

**It fails when:**
- `re` is not finite, or is 0 or less (`InvalidInput`).
- `re` is above 5 (`OutOfRange`). The crate does not go outside the range of the method.

### SchillerNaumannDragCoefficient

**In plain words:** Gives the drag on a sphere for flow from slow up to fast but not yet chaotic. It is a good default for many sand and droplet jobs.

**Inputs:**
- `re`: the particle Reynolds number (no unit). It must be finite, more than 0, and at most 1000.

**Result:** The drag coefficient `Cd` (no unit).

**It fails when:**
- `re` is not finite, or is 0 or less (`InvalidInput`).
- `re` is above 1000 (`OutOfRange`). The crate does not go outside the range of the method.

### CliftGauvinDragCoefficient

**In plain words:** Gives the drag on a sphere over a very wide range of flow speed. Use it when the flow can be fast.

**Inputs:**
- `re`: the particle Reynolds number (no unit). It must be finite, more than 0, and at most 3e5.

**Result:** The drag coefficient `Cd` (no unit).

**It fails when:**
- `re` is not finite, or is 0 or less (`InvalidInput`).
- `re` is above 3e5 (`OutOfRange`). The crate does not go outside the range of the method.

### HaiderLevenspielDragCoefficient

**In plain words:** Gives the drag on a sphere with the sphere form of the Haider and Levenspiel fit.

**Inputs:**
- `re`: the particle Reynolds number (no unit). It must be finite, more than 0, and at most 2.6e5.

**Result:** The drag coefficient `Cd` (no unit).

**It fails when:**
- `re` is not finite, or is 0 or less (`InvalidInput`).
- `re` is above 2.6e5 (`OutOfRange`). The crate does not go outside the range of the method.

### MorrisonDragCoefficient

**In plain words:** Gives the drag on a sphere for the widest range of the sphere fits of this library.

**Inputs:**
- `re`: the particle Reynolds number (no unit). It must be finite, more than 0, and at most 1e6.

**Result:** The drag coefficient `Cd` (no unit).

**It fails when:**
- `re` is not finite, or is 0 or less (`InvalidInput`).
- `re` is above 1e6 (`OutOfRange`). The crate does not go outside the range of the method.

### AlmedeijDragCoefficient

**In plain words:** Computes the Almedeij dimensionless result (1).

**Inputs:** `re` (no unit).

**Result:** A single or double precision value with no unit. Invalid inputs, out-of-range inputs and non-finite results raise `FluidParticlesException`.

### CeylanDragCoefficient

**In plain words:** Computes the Ceylan dimensionless result (1).

**Inputs:** `re` (no unit).

**Result:** A single or double precision value with no unit. Invalid inputs, out-of-range inputs and non-finite results raise `FluidParticlesException`.

### ChengDragCoefficient

**In plain words:** Gives the drag on a sphere with a short formula by Cheng. Use it when you want a simple explicit formula.

**Inputs:**
- `re`: the particle Reynolds number (no unit). It must be finite, more than 0, and at most 2e5.

**Result:** The drag coefficient `Cd` (no unit).

**It fails when:**
- `re` is not finite, or is 0 or less (`InvalidInput`).
- `re` is above 2e5 (`OutOfRange`). The crate does not go outside the range of the method.

### KhanRichardsonDragCoefficient

**In plain words:** Gives the drag on a sphere with a short formula by Khan and Richardson.

**Inputs:**
- `re`: the particle Reynolds number (no unit). It must be finite, more than 0, and at most 1e5.

**Result:** The drag coefficient `Cd` (no unit).

**It fails when:**
- `re` is not finite, or is 0 or less (`InvalidInput`).
- `re` is above 1e5 (`OutOfRange`). The crate does not go outside the range of the method.

### SwameeOjhaDragCoefficient

**In plain words:** Gives the drag on a sphere with a short formula by Swamee and Ojha.

**Inputs:**
- `re`: the particle Reynolds number (no unit). It must be finite, more than 0, and at most 1.5e5.

**Result:** The drag coefficient `Cd` (no unit).

**It fails when:**
- `re` is not finite, or is 0 or less (`InvalidInput`).
- `re` is above 1.5e5 (`OutOfRange`). The crate does not go outside the range of the method.

### RouseDragCoefficient

**In plain words:** Gives the drag on a sphere with the simple formula that Rouse proposed.

**Inputs:**
- `re`: the particle Reynolds number (no unit). It must be finite, more than 0, and at most 2e5.

**Result:** The drag coefficient `Cd` (no unit).

**It fails when:**
- `re` is not finite, or is 0 or less (`InvalidInput`).
- `re` is above 2e5 (`OutOfRange`). The crate does not go outside the range of the method.

### EngelundHansenDragCoefficient

**In plain words:** Computes the Engelund hansen dimensionless result (1).

**Inputs:** `re` (no unit).

**Result:** A single or double precision value with no unit. Invalid inputs, out-of-range inputs and non-finite results raise `FluidParticlesException`.

### GrafDragCoefficient

**In plain words:** Computes the Graf dimensionless result (1).

**Inputs:** `re` (no unit).

**Result:** A single or double precision value with no unit. Invalid inputs, out-of-range inputs and non-finite results raise `FluidParticlesException`.

### MikhailovFreireDragCoefficient

**In plain words:** Computes the Mikhailov freire dimensionless result (1).

**Inputs:** `re` (no unit).

**Result:** A single or double precision value with no unit. Invalid inputs, out-of-range inputs and non-finite results raise `FluidParticlesException`.

### HaiderLevenspielShapeDragCoefficient

**In plain words:** Gives the drag on a grain that is not round, when you know its sphericity.

**Inputs:**
- `re`: the particle Reynolds number (no unit). It must be finite, more than 0, and at most 2.6e5.
- `sphericity`: how close the particle is to a sphere (no unit). 1 is a sphere. It must be at least 0.026 and at most 1.

**Result:** The drag coefficient `Cd` (no unit).

**It fails when:**
- `re` or `sphericity` is not finite, or is 0 or less, or `sphericity` is above 1 (`InvalidInput`).
- `re` is above 2.6e5 (`OutOfRange`).
- `sphericity` is below 0.026 (`OutOfRange`).

### GanserDragCoefficient

**In plain words:** Gives the drag on a grain of about equal size in all directions (such as a cube or a rounded stone), when you know its sphericity.

**Inputs:**
- `re`: the particle Reynolds number (no unit). It must be finite, more than 0, and at most 1e5.
- `sphericity`: how close the particle is to a sphere (no unit). 1 is a sphere. It must be at least 0.1 and at most 1.

**Result:** The drag coefficient `Cd` (no unit).

**It fails when:**
- `re` or `sphericity` is not finite, or is 0 or less, or `sphericity` is above 1 (`InvalidInput`).
- `re` is above 1e5 (`OutOfRange`).
- `sphericity` is below 0.1 (`OutOfRange`).

### ErgunMinimumFluidizationReynolds

**In plain words:** Tells you at which flow the bed starts to float, when you know the grain shape and the bed voidage.

**Inputs:**
- `ar`: the Archimedes number (no unit). It must be finite and 0 or more.
- `voidage`: the empty part of the bed at that point (no unit). It must be more than 0 and less than 1.
- `sphericity`: how close the grain is to a sphere (no unit). It must be more than 0 and at most 1.

**Result:** The Reynolds number at minimum fluidization (no unit).

**It fails when:**
- An input is not finite or is out of its limits (`InvalidInput`).

### WenYuMinimumFluidizationReynolds

**In plain words:** Tells you at which flow the bed starts to float, with the fit of Wen and Yu. You only need the Archimedes number.

**Inputs:**
- `ar`: the Archimedes number (no unit). It must be finite and 0 or more.

**Result:** The Reynolds number at minimum fluidization (no unit).

**It fails when:**
- `ar` is not finite or is negative (`InvalidInput`).

### ChitesterMinimumFluidizationReynolds

**In plain words:** Tells you at which flow the bed starts to float, with the fit of Chitester and others. You only need the Archimedes number.

**Inputs:**
- `ar`: the Archimedes number (no unit). It must be finite and 0 or more.

**Result:** The Reynolds number at minimum fluidization (no unit).

**It fails when:**
- `ar` is not finite or is negative (`InvalidInput`).

### GraceMinimumFluidizationReynolds

**In plain words:** Tells you at which flow the bed starts to float, with the fit of Grace. You only need the Archimedes number.

**Inputs:**
- `ar`: the Archimedes number (no unit). It must be finite and 0 or more.

**Result:** The Reynolds number at minimum fluidization (no unit).

**It fails when:**
- `ar` is not finite or is negative (`InvalidInput`).

### WenYuVoidageInertial

**In plain words:** Computes the Wen yu voidage inertial dimensionless result (1).

**Inputs:** `sphericity` (no unit).

**Result:** A single or double precision value with no unit. Invalid inputs, out-of-range inputs and non-finite results raise `FluidParticlesException`.

### WenYuVoidageViscous

**In plain words:** Computes the Wen yu voidage viscous dimensionless result (1).

**Inputs:** `sphericity` (no unit).

**Result:** A single or double precision value with no unit. Invalid inputs, out-of-range inputs and non-finite results raise `FluidParticlesException`.

### RichardsonZakiExponent

**In plain words:** Gives the exponent that tells how strongly a crowd of particles slows the settling. It also counts the effect of the tube wall.

**Inputs:**
- `re`: the particle Reynolds number (no unit). It must be finite and 0 or more.
- `wallRatio`: particle diameter divided by tube diameter (no unit). It must be 0 or more and less than 1.

**Result:** The exponent `n` (no unit).

**It fails when:**
- `re` or `wallRatio` is not finite or is out of its limits (`InvalidInput`).

### GarsideAlDibouniExponent

**In plain words:** Gives the exponent for the slowdown of a crowd of particles, with the method of Garside and Al-Dibouni.

**Inputs:**
- `re`: the particle Reynolds number (no unit). It must be finite and 0 or more.

**Result:** The exponent `n` (no unit).

**It fails when:**
- `re` is not finite or is negative (`InvalidInput`).

### RoweExponent

**In plain words:** Gives the exponent for the slowdown of a crowd of particles, with the method of Rowe.

**Inputs:**
- `re`: the particle Reynolds number (no unit). It must be finite and 0 or more.

**Result:** The exponent `n` (no unit).

**It fails when:**
- `re` is not finite or is negative (`InvalidInput`).

### HinderedSettlingVelocity

**In plain words:** Tells you how fast a particle settles in a crowd, when you know how fast it settles alone.

**Inputs:**
- `vTerminal`: the speed of one particle alone, in m/s. It must be finite.
- `voidage`: the part of the volume that is fluid (no unit). It must be more than 0 and at most 1.
- `n`: the exponent from one of the exponent functions (no unit). It must be 0 or more.

**Result:** The hindered speed, in m/s.

**It fails when:**
- An input is not finite or is out of its limits (`InvalidInput`).

### ExpandedBedVoidage

**In plain words:** Tells you how open a bed of particles becomes when fluid flows up through it at a given speed.

**Inputs:**
- `velocity`: the upward fluid speed, in m/s. It must be finite and 0 or more.
- `vTerminal`: the speed of one particle alone, in m/s. It must be more than 0.
- `n`: the exponent (no unit). It must be more than 0.

**Result:** The voidage (no unit).

**It fails when:**
- An input is not finite or is out of its limits (`InvalidInput`).
- `velocity` is above `vTerminal` (`NoValue`).

### ErgunPressureGradient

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

### KtaPressureGradient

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

### KozenyCarmanPressureGradient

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

### ErgunSuperficialVelocity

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

### StokesRelaxationTime

**In plain words:** Tells you how long a particle needs to adjust to a new fluid speed. A short time means that it follows the fluid fast.

**Inputs:**
- `diameter`: particle diameter, in m. It must be more than 0.
- `rhoParticle`: particle density, in kg/m^3. It must be more than 0.
- `mu`: fluid viscosity, in Pa s. It must be more than 0.

**Result:** The relaxation time `tau`, in s.

### StokesTransientVelocity

**In plain words:** Tells you how fast a particle moves some time after it starts to fall or to slow down.

**Inputs:**
- `time`: time since the start, in s. It must be 0 or more.
- `tau`: the relaxation time, in s. It must be more than 0.
- `v0`: the speed at the start, in m/s. It must be finite.
- `vTerminal`: the steady speed, in m/s. It must be finite.

**Result:** The speed at `time`, in m/s.

**It fails when:**
- An input is not finite, `time` is negative, or `tau` is 0 or less (`InvalidInput`).

### StokesTransientDistance

**In plain words:** Tells you how far a particle has moved some time after it starts to fall or to slow down.

**Inputs:**
- `time`: time since the start, in s. It must be 0 or more.
- `tau`: the relaxation time, in s. It must be more than 0.
- `v0`: the speed at the start, in m/s. It must be finite.
- `vTerminal`: the steady speed, in m/s. It must be finite.

**Result:** The distance moved, in m.

**It fails when:**
- An input is not finite, `time` is negative, or `tau` is 0 or less (`InvalidInput`).

### StokesTerminalVelocity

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

### FluidizedBedPressureDrop

**In plain words:** Computes the pressure drop across a fluidized bed.

**Inputs:** `height` (m), `voidage` (no unit), `rhoParticle` (kg/m^3), `rhoFluid` (kg/m^3), `g` (m/s^2).

**Result:** A single or double precision value in Pa. Invalid inputs, out-of-range inputs and non-finite results raise `FluidParticlesException`.

### BedHeightAtVoidage

**In plain words:** Computes the bed height after expansion.

**Inputs:** `height0` (m), `voidage0` (no unit), `voidage` (no unit).

**Result:** A single or double precision value in m. Invalid inputs, out-of-range inputs and non-finite results raise `FluidParticlesException`.

### RichardsonMinimumFluidizationReynolds

**In plain words:** Computes the Richardson dimensionless minimum fluidization Reynolds number.

**Inputs:** `ar` (no unit).

**Result:** A single or double precision value with no unit. Invalid inputs, out-of-range inputs and non-finite results raise `FluidParticlesException`.

### SaxenaVogelMinimumFluidizationReynolds

**In plain words:** Computes the Saxena Vogel dimensionless minimum fluidization Reynolds number.

**Inputs:** `ar` (no unit).

**Result:** A single or double precision value with no unit. Invalid inputs, out-of-range inputs and non-finite results raise `FluidParticlesException`.

### BabuMinimumFluidizationReynolds

**In plain words:** Computes the Babu dimensionless minimum fluidization Reynolds number.

**Inputs:** `ar` (no unit).

**Result:** A single or double precision value with no unit. Invalid inputs, out-of-range inputs and non-finite results raise `FluidParticlesException`.

### ThonglimpMinimumFluidizationReynolds

**In plain words:** Computes the Thonglimp dimensionless minimum fluidization Reynolds number.

**Inputs:** `ar` (no unit).

**Result:** A single or double precision value with no unit. Invalid inputs, out-of-range inputs and non-finite results raise `FluidParticlesException`.

### DragCoefficient

**In plain words:** Gives the drag coefficient with the law that you choose. Use it when the law is a setting of your program.

**Inputs:**
- `law`: a drag law code from 0 to 11 (no unit).
- `sphericity`: particle sphericity (no unit), in (0, 1] for codes 10 and 11. Other codes ignore it.
- `re`: the particle Reynolds number (no unit). It must be more than 0 and in the range of the law.

**Result:** The drag coefficient `Cd` (no unit).

**It fails when:**
- An input is not valid for the law (`InvalidInput`).
- An input is outside the range of the law (`OutOfRange`).

### SettlingVelocity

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

### TerminalReynoldsNumber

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

### BassetHistoryForce

**In plain words:** Gives the Basset history force on a particle, in N, from samples of the relative velocity between fluid and particle.

**Inputs:**
- `relativeVelocity`: the samples of the relative velocity, in m/s. A span of `double` or `float`.
- `dt`: time step, in s. It must be more than 0.
- `diameter`: particle diameter, in m. It must be more than 0.
- `rhoFluid`: fluid density, in kg/m^3. It must be more than 0.
- `mu`: fluid viscosity, in Pa s. It must be more than 0.

An invalid input throws `FluidParticlesException`.

### ParticleTrajectoryStep

**In plain words:** Moves a particle by one time step in two dimensions. It returns the new state `[x, y, vx, vy]` as an array of four values.

**Inputs:**
- `drag`: your drag function. It takes `Re` (no unit) and returns `Cd` (no unit), or throws an unchecked exception. The exception comes back to the caller after the C call ends.
- `state`: four values `x`, `y`, `vx`, `vy`, in m and m/s.
- `diameter`: particle diameter, in m. It must be more than 0.
- `rhoParticle`: particle density, in kg/m^3. It must be more than 0.
- `rhoFluid`: fluid density, in kg/m^3. It must be more than 0.
- `mu`: fluid viscosity, in Pa s. It must be more than 0.
- `g`: gravity, in m/s^2.
- `fluidVelocity`: two values, in m/s.
- `dt`: time step, in s. It must be more than 0.

A wrong length of `state` or `fluidVelocity` throws `ArgumentException`. Other invalid input throws `FluidParticlesException`.

### TerminalVelocity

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

### FrancisWallFactor

**In plain words:** Computes the Francis wall factor (1).

**Inputs:** `wallRatio` (no unit).

**Result:** A single or double precision value with no unit. Invalid inputs, out-of-range inputs and non-finite results raise `FluidParticlesException`.

### HabermanSayreWallFactor

**In plain words:** Computes the Haberman-Sayre wall factor (1).

**Inputs:** `wallRatio` (no unit).

**Result:** A single or double precision value with no unit. Invalid inputs, out-of-range inputs and non-finite results raise `FluidParticlesException`.

### MunroeWallFactor

**In plain words:** Computes the Munroe wall factor (1).

**Inputs:** `wallRatio` (no unit).

**Result:** A single or double precision value with no unit. Invalid inputs, out-of-range inputs and non-finite results raise `FluidParticlesException`.

### DiFeliceWallFactor

**In plain words:** Computes the Di Felice wall factor (1).

**Inputs:** `re` (no unit), `wallRatio` (no unit).

**Result:** A single or double precision value with no unit. Invalid inputs, out-of-range inputs and non-finite results raise `FluidParticlesException`.

### DimensionlessDiameter

**In plain words:** Computes the dimensionless diameter (1).

**Inputs:** `diameter` (m), `rhoParticle` (kg/m^3), `rhoFluid` (kg/m^3), `mu` (Pa s), `g` (m/s^2).

**Result:** A single or double precision value with no unit. Invalid inputs, out-of-range inputs and non-finite results raise `FluidParticlesException`.

### DimensionlessVelocity

**In plain words:** Computes the dimensionless velocity (1).

**Inputs:** `velocity` (m/s), `rhoParticle` (kg/m^3), `rhoFluid` (kg/m^3), `mu` (Pa s), `g` (m/s^2).

**Result:** A single or double precision value with no unit. Invalid inputs, out-of-range inputs and non-finite results raise `FluidParticlesException`.

### StokesNumber

**In plain words:** Computes the Stokes number (1).

**Inputs:** `velocity` (m/s), `diameter` (m), `rhoParticle` (kg/m^3), `mu` (Pa s), `length` (m).

**Result:** A single or double precision value with no unit. Invalid inputs, out-of-range inputs and non-finite results raise `FluidParticlesException`.

### FergusonChurchDimensionlessVelocity

**In plain words:** Computes the Ferguson-Church dimensionless velocity (1).

**Inputs:** `dStar` (no unit), `c1` (no unit), `c2` (no unit).

**Result:** A single or double precision value with no unit. Invalid inputs, out-of-range inputs and non-finite results raise `FluidParticlesException`.

### HadamardRybczynskiFactor

**In plain words:** Computes the Hadamard-Rybczynski factor (1).

**Inputs:** `viscosityRatio` (no unit).

**Result:** A single or double precision value with no unit. Invalid inputs, out-of-range inputs and non-finite results raise `FluidParticlesException`.

### HadamardRybczynskiDragCoefficient

**In plain words:** Computes the Hadamard-Rybczynski drag coefficient (1).

**Inputs:** `re` (no unit), `viscosityRatio` (no unit).

**Result:** A single or double precision value with no unit. Invalid inputs, out-of-range inputs and non-finite results raise `FluidParticlesException`.

### HadamardRybczynskiTerminalVelocity

**In plain words:** Computes the Hadamard-Rybczynski terminal velocity (m/s).

**Inputs:** `diameter` (m), `rhoParticle` (kg/m^3), `rhoFluid` (kg/m^3), `mu` (Pa s), `muParticle` (Pa s), `g` (m/s^2).

**Result:** A single or double precision value in m/s. Invalid inputs, out-of-range inputs and non-finite results raise `FluidParticlesException`.

### HolzerSommerfeldDragCoefficient

**In plain words:** Computes the Holzer-Sommerfeld drag coefficient (1).

**Inputs:** `re` (no unit), `sphericity` (no unit), `crosswiseSphericity` (no unit).

**Result:** A single or double precision value with no unit. Invalid inputs, out-of-range inputs and non-finite results raise `FluidParticlesException`.

### TranCongDragCoefficient

**In plain words:** Computes the Tran-Cong drag coefficient (1).

**Inputs:** `re` (no unit), `diameterRatio` (no unit), `circularity` (no unit).

**Result:** A single or double precision value with no unit. Invalid inputs, out-of-range inputs and non-finite results raise `FluidParticlesException`.

### PowerLawParticleReynoldsNumber

**In plain words:** Computes the power-law particle Reynolds number.

**Inputs:** `velocity` (m/s), `diameter` (m), `rhoFluid` (kg/m^3), `consistency` (Pa s^flowIndex), `flowIndex` (no unit).

**Result:** A single or double precision value with no unit. Invalid inputs, out-of-range inputs and non-finite results raise `FluidParticlesException`.

### PowerLawDragCoefficientAmu

**In plain words:** Computes the power-law drag coefficient (AMU form).

**Inputs:** `re` (no unit), `flowIndex` (no unit).

**Result:** A single or double precision value with no unit. Invalid inputs, out-of-range inputs and non-finite results raise `FluidParticlesException`.

### PowerLawDragCoefficientKmy

**In plain words:** Computes the power-law drag coefficient (KMY form).

**Inputs:** `re` (no unit), `flowIndex` (no unit).

**Result:** A single or double precision value with no unit. Invalid inputs, out-of-range inputs and non-finite results raise `FluidParticlesException`.

### PowerLawTerminalVelocityAmu

**In plain words:** Computes the power-law terminal velocity (AMU form).

**Inputs:** `diameter` (m), `rhoParticle` (kg/m^3), `rhoFluid` (kg/m^3), `consistency` (Pa s^flowIndex), `flowIndex` (no unit), `g` (m/s^2).

**Result:** A single or double precision value in m/s. Invalid inputs, out-of-range inputs and non-finite results raise `FluidParticlesException`.

### PowerLawTerminalVelocityKmy

**In plain words:** Computes the power-law terminal velocity (KMY form).

**Inputs:** `diameter` (m), `rhoParticle` (kg/m^3), `rhoFluid` (kg/m^3), `consistency` (Pa s^flowIndex), `flowIndex` (no unit), `g` (m/s^2).

**Result:** A single or double precision value in m/s. Invalid inputs, out-of-range inputs and non-finite results raise `FluidParticlesException`.

### GravityYieldNumber

**In plain words:** Computes the dimensionless gravity yield number.

**Inputs:** `yieldStress` (Pa), `diameter` (m), `rhoParticle` (kg/m^3), `rhoFluid` (kg/m^3), `g` (m/s^2).

**Result:** A single or double precision value with no unit. Invalid inputs, out-of-range inputs and non-finite results raise `FluidParticlesException`.

### EotvosNumber

**In plain words:** Computes the dimensionless Eotvos number.

**Inputs:** `diameter` (m), `rhoParticle` (kg/m^3), `rhoFluid` (kg/m^3), `surfaceTension` (N/m), `g` (m/s^2).

**Result:** A single or double precision value with no unit. Invalid inputs, out-of-range inputs and non-finite results raise `FluidParticlesException`.

### MortonNumber

**In plain words:** Computes the dimensionless Morton number.

**Inputs:** `rhoParticle` (kg/m^3), `rhoFluid` (kg/m^3), `mu` (Pa s), `surfaceTension` (N/m), `g` (m/s^2).

**Result:** A single or double precision value with no unit. Invalid inputs, out-of-range inputs and non-finite results raise `FluidParticlesException`.

### MendelsonBubbleVelocity

**In plain words:** Computes the Mendelson bubble rise velocity.

**Inputs:** `diameter` (m), `rhoFluid` (kg/m^3), `surfaceTension` (N/m), `g` (m/s^2).

**Result:** A single or double precision value in m/s. Invalid inputs, out-of-range inputs and non-finite results raise `FluidParticlesException`.

### DaviesTaylorBubbleVelocity

**In plain words:** Computes the Davies-Taylor bubble rise velocity.

**Inputs:** `curvatureRadius` (m), `g` (m/s^2).

**Result:** A single or double precision value in m/s. Invalid inputs, out-of-range inputs and non-finite results raise `FluidParticlesException`.

### BubbleDragCoefficientTomiyamaClean

**In plain words:** Computes the Tomiyama bubble drag coefficient, clean liquid.

**Inputs:** `re` (no unit), `eotvos` (no unit).

**Result:** A single or double precision value with no unit. Invalid inputs, out-of-range inputs and non-finite results raise `FluidParticlesException`.

### BubbleDragCoefficientTomiyamaContaminated

**In plain words:** Computes the Tomiyama bubble drag coefficient, contaminated liquid.

**Inputs:** `re` (no unit), `eotvos` (no unit).

**Result:** A single or double precision value with no unit. Invalid inputs, out-of-range inputs and non-finite results raise `FluidParticlesException`.

### DistortedDragCoefficientIshiiZuber

**In plain words:** Computes the Ishii-Zuber distorted-bubble drag coefficient.

**Inputs:** `eotvos` (no unit).

**Result:** A single or double precision value with no unit. Invalid inputs, out-of-range inputs and non-finite results raise `FluidParticlesException`.

### GraceTerminalVelocity

**In plain words:** Computes the Grace terminal velocity of a bubble or drop.

**Inputs:** `diameter` (m), `rhoParticle` (kg/m^3), `rhoFluid` (kg/m^3), `mu` (Pa s), `surfaceTension` (N/m), `g` (m/s^2).

**Result:** A single or double precision value in m/s. Invalid inputs, out-of-range inputs and non-finite results raise `FluidParticlesException`.

### RandomBedVoidageJeschar

**In plain words:** Computes the Jeschar random-bed voidage.

**Inputs:** `diameterRatio` (no unit).

**Result:** A single or double precision value with no unit. Invalid inputs, out-of-range inputs and non-finite results raise `FluidParticlesException`.

### RandomBedVoidageDixon

**In plain words:** Computes the Dixon random-bed voidage.

**Inputs:** `diameterRatio` (no unit).

**Result:** A single or double precision value with no unit. Invalid inputs, out-of-range inputs and non-finite results raise `FluidParticlesException`.

### Version

Returns the C library version as a string. It has no inputs.


## Release notes

No release yet. The Visual Basic package is the C# assembly with this page, an example and tests.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-fluid-particles/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-fluid-particles/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
