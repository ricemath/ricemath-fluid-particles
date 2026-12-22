# Java: ricemath-fluid-particles

**Languages:** [Rust](https://github.com/ricemath/ricemath-fluid-particles/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fluid-particles/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fluid-particles/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-fluid-particles/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-fluid-particles/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-fluid-particles/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-fluid-particles/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-fluid-particles/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-fluid-particles/blob/main/docs/ada.md) | [COBOL](https://github.com/ricemath/ricemath-fluid-particles/blob/main/cobol/README.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-fluid-particles/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-fluid-particles/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-fluid-particles/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-fluid-particles/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-fluid-particles/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-fluid-particles/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-fluid-particles/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-fluid-particles/blob/main/docs/pages/under-construction.md#vb)

This library calculates particle drag, settling speed and pressure loss in packed beds.
It calls the C library and gives the same results in `double` and `float` precision.
Use Java 22 or newer. No third-party Java package is needed.

## Install

Build the C library and compile the Java package from the
[Java source](https://github.com/ricemath/ricemath-fluid-particles/tree/main/java):

```sh
cargo build --offline --locked --release -p ricemath-fluid-particles-capi
mkdir -p target/java/classes
javac --release 22 -d target/java/classes java/src/main/java/com/ricemath/fluidparticles/*.java
jar --create --file target/java/fluid-particles.jar -C target/java/classes .
```

Put `fluid-particles.jar` on your class path. The C shared library must match your operating
system and processor. On Linux its file name is `libricemath_fluid_particles_capi.so`;
on macOS it is `libricemath_fluid_particles_capi.dylib`; on Windows it is
`ricemath_fluid_particles_capi.dll`.

The loader uses `-Dricemath.fluid-particles.lib=/absolute/path/to/library` first,
then `RICEMATH_FLUID_PARTICLES_LIB`, then a library inside the jar, then the system
library path (`-Djava.library.path=/library/directory`). A bad explicit path raises
an error; it does not select a different library. Inside a jar, the file may be at
the root or under `native/<platform>/<file>`. The platform is the lowercase
`os.name` with non-alphanumeric characters removed, a hyphen, then `os.arch`
(for example `linux-amd64`). Packed files are copied to a temporary file and
removed when the JVM exits. This source jar does not include a native library.

Enable native access on each run with `--enable-native-access=ALL-UNNAMED`.

## Complete example

Save this as `Example.java`:

```java
import com.ricemath.fluidparticles.FluidParticles;
import com.ricemath.fluidparticles.FluidParticlesException;

/** A complete library call and a recoverable input error. */
public final class Example {
    private Example() {}

    /** Run the example.
     * @param args unused
     */
    public static void main(String[] args) {
        System.out.println(FluidParticles.stokesDragCoefficient(0.5));
        try {
            FluidParticles.stokesDragCoefficient(-1.0);
        } catch (FluidParticlesException error) {
            System.out.println(error.kind() + ": " + error.detail().field());
        }
    }
}
```

Compile and run on Linux, with the shared library built above:

```sh
javac --release 22 -cp target/java/fluid-particles.jar Example.java
java --enable-native-access=ALL-UNNAMED -Dricemath.fluid-particles.lib="$PWD/target/release/libricemath_fluid_particles_capi.so" -cp target/java/fluid-particles.jar:. Example
```

Output:

```text
48.0
INVALID_INPUT: re
```

## Errors and callbacks

A failed calculation throws `FluidParticlesException`. Read `kind()` for the enum,
`position()` for the zero-based C argument position (or -1), and `detail()` for a
record containing `code`, `set`, `expected`, `found`, `index`, `expectedValue`,
`foundValue`, `field` and `reason`. The example catches an invalid Reynolds number.
`getMessage()` includes the kind, argument position, field and reason.
The `set` bits are 1, 2, 4, 8 and 16 for the five numeric detail fields in that order.
A numeric detail is valid only when its bit is set. Unsigned 64-bit fields retain
their bits in Java `long`; use `Long.toUnsignedString` to display large counts.
Error kinds are `INVALID_INPUT`, `OUT_OF_RANGE`, `NO_VALUE`, `NO_CONVERGENCE`,
`NULL_POINTER`, `PANIC` and `UNKNOWN_ERROR`. Successful calls return values.

Each call owns its memory and copies the result before returning. Calls may run
on separate threads. Callbacks run synchronously on the calling thread. Use
`FluidParticles.DragFunction` for doubles and `FluidParticles.DragFunctionF32` for
floats. Type a lambda explicitly when choosing a callback overload:

```java
double re = FluidParticles.terminalReynoldsNumber(
    (FluidParticles.DragFunction) r -> 24.0 / r, 1.0, 1.0);
```

If a callback throws, the solve receives NaN and stops. The same unchecked exception
or error is thrown again after the C call returns. No Java exception crosses C.
Callbacks must be safe for the threads from which you call the solver.

## Functions

All methods below are static members of `FluidParticles`. Use all `double`
arguments for a `double` result, or all `float` arguments for a `float` result.
The `law` input stays an `int`. Its codes are 0 Stokes, 1 Oseen, 2 Schiller-Naumann,
3 Clift-Gauvin, 4 Haider-Levenspiel, 5 Morrison, 6 Cheng, 7 Khan-Richardson,
8 Swamee-Ojha, 9 Rouse, 10 Haider-Levenspiel shape and 11 Ganser.
Only codes 10 and 11 use `sphericity`; pass `NaN` for other codes.
Use one consistent unit system per call. The units below are SI.
All functions in the C header have Java methods. There are no excluded functions.
The header has no slice inputs or numerical struct results in this version.

Not in this language: batch_kernel, stokes_drag_coefficient_batch, oseen_drag_coefficient_batch, rouse_drag_coefficient_batch.

These four Rust batch helpers have no C entry point. Call the scalar Java methods in a loop.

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

Signature: `double particleReynoldsNumber(double velocity, double diameter, double rhoFluid, double mu)`.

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

Signature: `double packedBedReynoldsNumber(double velocity, double diameter, double rhoFluid, double mu, double voidage)`.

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

Signature: `double archimedesNumber(double diameter, double rhoParticle, double rhoFluid, double mu, double g)`.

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

Signature: `double stokesDragCoefficient(double re)`.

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

Signature: `double oseenDragCoefficient(double re)`.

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

Signature: `double schillerNaumannDragCoefficient(double re)`.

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

Signature: `double cliftGauvinDragCoefficient(double re)`.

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

Signature: `double haiderLevenspielDragCoefficient(double re)`.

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

Signature: `double morrisonDragCoefficient(double re)`.

### `almedeijDragCoefficient`

**In plain words:** Computes the Almedeij dimensionless result (1).

**Inputs:** `re` (no unit).

**Result:** A single or double precision value with no unit. Invalid inputs, out-of-range inputs and non-finite results raise `FluidParticlesException`.

Signature: `double almedeijDragCoefficient(double re)`.

### `ceylanDragCoefficient`

**In plain words:** Computes the Ceylan dimensionless result (1).

**Inputs:** `re` (no unit).

**Result:** A single or double precision value with no unit. Invalid inputs, out-of-range inputs and non-finite results raise `FluidParticlesException`.

Signature: `double ceylanDragCoefficient(double re)`.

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

Signature: `double chengDragCoefficient(double re)`.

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

Signature: `double khanRichardsonDragCoefficient(double re)`.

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

Signature: `double swameeOjhaDragCoefficient(double re)`.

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

Signature: `double rouseDragCoefficient(double re)`.

### `engelundHansenDragCoefficient`

**In plain words:** Computes the Engelund hansen dimensionless result (1).

**Inputs:** `re` (no unit).

**Result:** A single or double precision value with no unit. Invalid inputs, out-of-range inputs and non-finite results raise `FluidParticlesException`.

Signature: `double engelundHansenDragCoefficient(double re)`.

### `grafDragCoefficient`

**In plain words:** Computes the Graf dimensionless result (1).

**Inputs:** `re` (no unit).

**Result:** A single or double precision value with no unit. Invalid inputs, out-of-range inputs and non-finite results raise `FluidParticlesException`.

Signature: `double grafDragCoefficient(double re)`.

### `mikhailovFreireDragCoefficient`

**In plain words:** Computes the Mikhailov freire dimensionless result (1).

**Inputs:** `re` (no unit).

**Result:** A single or double precision value with no unit. Invalid inputs, out-of-range inputs and non-finite results raise `FluidParticlesException`.

Signature: `double mikhailovFreireDragCoefficient(double re)`.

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

Signature: `double haiderLevenspielShapeDragCoefficient(double re, double sphericity)`.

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

Signature: `double ganserDragCoefficient(double re, double sphericity)`.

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

Signature: `double ergunMinimumFluidizationReynolds(double ar, double voidage, double sphericity)`.

### `wenYuMinimumFluidizationReynolds`

**In plain words:** Tells you at which flow the bed starts to float, with the fit of Wen and Yu. You only need the Archimedes number.

**Inputs:**
- `ar`: the Archimedes number (no unit). It must be finite and 0 or more.

**Result:** The Reynolds number at minimum fluidization (no unit).

**It fails when:**
- `ar` is not finite or is negative (`InvalidInput`).

**Method:** It uses a published curve fit.

Signature: `double wenYuMinimumFluidizationReynolds(double ar)`.

### `chitesterMinimumFluidizationReynolds`

**In plain words:** Tells you at which flow the bed starts to float, with the fit of Chitester and others. You only need the Archimedes number.

**Inputs:**
- `ar`: the Archimedes number (no unit). It must be finite and 0 or more.

**Result:** The Reynolds number at minimum fluidization (no unit).

**It fails when:**
- `ar` is not finite or is negative (`InvalidInput`).

**Method:** It uses a published curve fit.

Signature: `double chitesterMinimumFluidizationReynolds(double ar)`.

### `graceMinimumFluidizationReynolds`

**In plain words:** Tells you at which flow the bed starts to float, with the fit of Grace. You only need the Archimedes number.

**Inputs:**
- `ar`: the Archimedes number (no unit). It must be finite and 0 or more.

**Result:** The Reynolds number at minimum fluidization (no unit).

**It fails when:**
- `ar` is not finite or is negative (`InvalidInput`).

**Method:** It uses a published curve fit.

Signature: `double graceMinimumFluidizationReynolds(double ar)`.

### `wenYuVoidageInertial`

**In plain words:** Computes the Wen yu voidage inertial dimensionless result (1).

**Inputs:** `sphericity` (no unit).

**Result:** A single or double precision value with no unit. Invalid inputs, out-of-range inputs and non-finite results raise `FluidParticlesException`.

Signature: `double wenYuVoidageInertial(double sphericity)`.

### `wenYuVoidageViscous`

**In plain words:** Computes the Wen yu voidage viscous dimensionless result (1).

**Inputs:** `sphericity` (no unit).

**Result:** A single or double precision value with no unit. Invalid inputs, out-of-range inputs and non-finite results raise `FluidParticlesException`.

Signature: `double wenYuVoidageViscous(double sphericity)`.

### `richardsonZakiExponent`

**In plain words:** Gives the exponent that tells how strongly a crowd of particles slows the settling. It also counts the effect of the tube wall.

**Inputs:**
- `re`: the particle Reynolds number (no unit). It must be finite and 0 or more.
- `wallRatio`: particle diameter divided by tube diameter (no unit). It must be 0 or more and less than 1.

**Result:** The exponent `n` (no unit).

**It fails when:**
- `re` or `wallRatio` is not finite or is out of its limits (`InvalidInput`).

**Method:** It uses the published Richardson and Zaki fit.

Signature: `double richardsonZakiExponent(double re, double wallRatio)`.

### `garsideAlDibouniExponent`

**In plain words:** Gives the exponent for the slowdown of a crowd of particles, with the method of Garside and Al-Dibouni.

**Inputs:**
- `re`: the particle Reynolds number (no unit). It must be finite and 0 or more.

**Result:** The exponent `n` (no unit).

**It fails when:**
- `re` is not finite or is negative (`InvalidInput`).

**Method:** It uses the published Garside and Al-Dibouni fit.

Signature: `double garsideAlDibouniExponent(double re)`.

### `roweExponent`

**In plain words:** Gives the exponent for the slowdown of a crowd of particles, with the method of Rowe.

**Inputs:**
- `re`: the particle Reynolds number (no unit). It must be finite and 0 or more.

**Result:** The exponent `n` (no unit).

**It fails when:**
- `re` is not finite or is negative (`InvalidInput`).

**Method:** It uses the published Rowe fit.

Signature: `double roweExponent(double re)`.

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

Signature: `double hinderedSettlingVelocity(double vTerminal, double voidage, double n)`.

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

**Method:** It reverses the hindered settling formula: the voidage is the speed ratio to the power 1 over `n`.

Signature: `double expandedBedVoidage(double velocity, double vTerminal, double n)`.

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

Signature: `double ergunPressureGradient(double diameter, double voidage, double velocity, double rhoFluid, double mu)`.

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

Signature: `double ktaPressureGradient(double diameter, double voidage, double velocity, double rhoFluid, double mu)`.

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

Signature: `double kozenyCarmanPressureGradient(double diameter, double voidage, double velocity, double rhoFluid, double mu)`.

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

Signature: `double ergunSuperficialVelocity(double diameter, double voidage, double gradient, double rhoFluid, double mu)`.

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

Signature: `double stokesRelaxationTime(double diameter, double rhoParticle, double mu)`.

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

**Method:** The speed moves from `v0` to `vTerminal` with an exponential decay.

Signature: `double stokesTransientVelocity(double time, double tau, double v0, double vTerminal)`.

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

Signature: `double stokesTransientDistance(double time, double tau, double v0, double vTerminal)`.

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

Signature: `double stokesTerminalVelocity(double diameter, double rhoParticle, double rhoFluid, double mu, double g)`.

### `fluidizedBedPressureDrop`

**In plain words:** Computes the pressure drop across a fluidized bed.

**Inputs:** `height` (m), `voidage` (no unit), `rhoParticle` (kg/m^3), `rhoFluid` (kg/m^3), `g` (m/s^2).

**Result:** A single or double precision value in Pa. Invalid inputs, out-of-range inputs and non-finite results raise `FluidParticlesException`.

Signature: `double fluidizedBedPressureDrop(double height, double voidage, double rhoParticle, double rhoFluid, double g)`.

### `bedHeightAtVoidage`

**In plain words:** Computes the bed height after expansion.

**Inputs:** `height0` (m), `voidage0` (no unit), `voidage` (no unit).

**Result:** A single or double precision value in m. Invalid inputs, out-of-range inputs and non-finite results raise `FluidParticlesException`.

Signature: `double bedHeightAtVoidage(double height0, double voidage0, double voidage)`.

### `richardsonMinimumFluidizationReynolds`

**In plain words:** Computes the Richardson dimensionless minimum fluidization Reynolds number.

**Inputs:** `ar` (no unit).

**Result:** A single or double precision value with no unit. Invalid inputs, out-of-range inputs and non-finite results raise `FluidParticlesException`.

Signature: `double richardsonMinimumFluidizationReynolds(double ar)`.

### `saxenaVogelMinimumFluidizationReynolds`

**In plain words:** Computes the Saxena Vogel dimensionless minimum fluidization Reynolds number.

**Inputs:** `ar` (no unit).

**Result:** A single or double precision value with no unit. Invalid inputs, out-of-range inputs and non-finite results raise `FluidParticlesException`.

Signature: `double saxenaVogelMinimumFluidizationReynolds(double ar)`.

### `babuMinimumFluidizationReynolds`

**In plain words:** Computes the Babu dimensionless minimum fluidization Reynolds number.

**Inputs:** `ar` (no unit).

**Result:** A single or double precision value with no unit. Invalid inputs, out-of-range inputs and non-finite results raise `FluidParticlesException`.

Signature: `double babuMinimumFluidizationReynolds(double ar)`.

### `thonglimpMinimumFluidizationReynolds`

**In plain words:** Computes the Thonglimp dimensionless minimum fluidization Reynolds number.

**Inputs:** `ar` (no unit).

**Result:** A single or double precision value with no unit. Invalid inputs, out-of-range inputs and non-finite results raise `FluidParticlesException`.

Signature: `double thonglimpMinimumFluidizationReynolds(double ar)`.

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

**Method:** It calls the function of the law that you choose.

Signature: `double dragCoefficient(int law, double sphericity, double re)`.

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

**Method:** It runs the terminal velocity solver with the drag function of the law.

Signature: `double settlingVelocity(int law, double sphericity, double diameter, double rhoParticle, double rhoFluid, double mu, double g)`.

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

**Method:** It solves the balance of gravity and drag by bracketing and bisection.

Signature: `double terminalReynoldsNumber(DragFunction drag, double ar, double reMax)`.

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
- An input is not finite, or is 0 or less (`InvalidInput`).
- The answer is above `reMax` (`OutOfRange`).
- Your drag function gives an error. The function passes that error on.

**Method:** It finds the Reynolds number from the force balance, then turns it into a speed.

Signature: `double terminalVelocity(DragFunction drag, double diameter, double rhoParticle, double rhoFluid, double mu, double g, double reMax)`.

### `francisWallFactor`

**In plain words:** Computes the Francis wall factor (1).

**Inputs:** `wallRatio` (no unit).

**Result:** A single or double precision value with no unit. Invalid inputs, out-of-range inputs and non-finite results raise `FluidParticlesException`.

Signature: `double francisWallFactor(double wallRatio)`.

### `habermanSayreWallFactor`

**In plain words:** Computes the Haberman-Sayre wall factor (1).

**Inputs:** `wallRatio` (no unit).

**Result:** A single or double precision value with no unit. Invalid inputs, out-of-range inputs and non-finite results raise `FluidParticlesException`.

Signature: `double habermanSayreWallFactor(double wallRatio)`.

### `munroeWallFactor`

**In plain words:** Computes the Munroe wall factor (1).

**Inputs:** `wallRatio` (no unit).

**Result:** A single or double precision value with no unit. Invalid inputs, out-of-range inputs and non-finite results raise `FluidParticlesException`.

Signature: `double munroeWallFactor(double wallRatio)`.

### `diFeliceWallFactor`

**In plain words:** Computes the Di Felice wall factor (1).

**Inputs:** `re` (no unit), `wallRatio` (no unit).

**Result:** A single or double precision value with no unit. Invalid inputs, out-of-range inputs and non-finite results raise `FluidParticlesException`.

Signature: `double diFeliceWallFactor(double re, double wallRatio)`.

### `dimensionlessDiameter`

**In plain words:** Computes the dimensionless diameter (1).

**Inputs:** `diameter` (m), `rhoParticle` (kg/m^3), `rhoFluid` (kg/m^3), `mu` (Pa s), `g` (m/s^2).

**Result:** A single or double precision value with no unit. Invalid inputs, out-of-range inputs and non-finite results raise `FluidParticlesException`.

Signature: `double dimensionlessDiameter(double diameter, double rhoParticle, double rhoFluid, double mu, double g)`.

### `dimensionlessVelocity`

**In plain words:** Computes the dimensionless velocity (1).

**Inputs:** `velocity` (m/s), `rhoParticle` (kg/m^3), `rhoFluid` (kg/m^3), `mu` (Pa s), `g` (m/s^2).

**Result:** A single or double precision value with no unit. Invalid inputs, out-of-range inputs and non-finite results raise `FluidParticlesException`.

Signature: `double dimensionlessVelocity(double velocity, double rhoParticle, double rhoFluid, double mu, double g)`.

### `stokesNumber`

**In plain words:** Computes the Stokes number (1).

**Inputs:** `velocity` (m/s), `diameter` (m), `rhoParticle` (kg/m^3), `mu` (Pa s), `length` (m).

**Result:** A single or double precision value with no unit. Invalid inputs, out-of-range inputs and non-finite results raise `FluidParticlesException`.

Signature: `double stokesNumber(double velocity, double diameter, double rhoParticle, double mu, double length)`.

### `fergusonChurchDimensionlessVelocity`

**In plain words:** Computes the Ferguson-Church dimensionless velocity (1).

**Inputs:** `dStar` (no unit), `c1` (no unit), `c2` (no unit).

**Result:** A single or double precision value with no unit. Invalid inputs, out-of-range inputs and non-finite results raise `FluidParticlesException`.

Signature: `double fergusonChurchDimensionlessVelocity(double dStar, double c1, double c2)`.

### `hadamardRybczynskiFactor`

**In plain words:** Computes the Hadamard-Rybczynski factor (1).

**Inputs:** `viscosityRatio` (no unit).

**Result:** A single or double precision value with no unit. Invalid inputs, out-of-range inputs and non-finite results raise `FluidParticlesException`.

Signature: `double hadamardRybczynskiFactor(double viscosityRatio)`.

### `hadamardRybczynskiDragCoefficient`

**In plain words:** Computes the Hadamard-Rybczynski drag coefficient (1).

**Inputs:** `re` (no unit), `viscosityRatio` (no unit).

**Result:** A single or double precision value with no unit. Invalid inputs, out-of-range inputs and non-finite results raise `FluidParticlesException`.

Signature: `double hadamardRybczynskiDragCoefficient(double re, double viscosityRatio)`.

### `hadamardRybczynskiTerminalVelocity`

**In plain words:** Computes the Hadamard-Rybczynski terminal velocity (m/s).

**Inputs:** `diameter` (m), `rhoParticle` (kg/m^3), `rhoFluid` (kg/m^3), `mu` (Pa s), `muParticle` (Pa s), `g` (m/s^2).

**Result:** A single or double precision value in m/s. Invalid inputs, out-of-range inputs and non-finite results raise `FluidParticlesException`.

Signature: `double hadamardRybczynskiTerminalVelocity(double diameter, double rhoParticle, double rhoFluid, double mu, double muParticle, double g)`.

### `holzerSommerfeldDragCoefficient`

**In plain words:** Computes the Holzer-Sommerfeld drag coefficient (1).

**Inputs:** `re` (no unit), `sphericity` (no unit), `crosswiseSphericity` (no unit).

**Result:** A single or double precision value with no unit. Invalid inputs, out-of-range inputs and non-finite results raise `FluidParticlesException`.

Signature: `double holzerSommerfeldDragCoefficient(double re, double sphericity, double crosswiseSphericity)`.

### `tranCongDragCoefficient`

**In plain words:** Computes the Tran-Cong drag coefficient (1).

**Inputs:** `re` (no unit), `diameterRatio` (no unit), `circularity` (no unit).

**Result:** A single or double precision value with no unit. Invalid inputs, out-of-range inputs and non-finite results raise `FluidParticlesException`.

Signature: `double tranCongDragCoefficient(double re, double diameterRatio, double circularity)`.

### `powerLawParticleReynoldsNumber`

**In plain words:** Computes the power-law particle Reynolds number.

**Inputs:** `velocity` (m/s), `diameter` (m), `rhoFluid` (kg/m^3), `consistency` (Pa s^flowIndex), `flowIndex` (no unit).

**Result:** A single or double precision value with no unit. Invalid inputs, out-of-range inputs and non-finite results raise `FluidParticlesException`.

Signature: `double powerLawParticleReynoldsNumber(double velocity, double diameter, double rhoFluid, double consistency, double flowIndex)`.

### `powerLawDragCoefficientAmu`

**In plain words:** Computes the power-law drag coefficient (AMU form).

**Inputs:** `re` (no unit), `flowIndex` (no unit).

**Result:** A single or double precision value with no unit. Invalid inputs, out-of-range inputs and non-finite results raise `FluidParticlesException`.

Signature: `double powerLawDragCoefficientAmu(double re, double flowIndex)`.

### `powerLawDragCoefficientKmy`

**In plain words:** Computes the power-law drag coefficient (KMY form).

**Inputs:** `re` (no unit), `flowIndex` (no unit).

**Result:** A single or double precision value with no unit. Invalid inputs, out-of-range inputs and non-finite results raise `FluidParticlesException`.

Signature: `double powerLawDragCoefficientKmy(double re, double flowIndex)`.

### `powerLawTerminalVelocityAmu`

**In plain words:** Computes the power-law terminal velocity (AMU form).

**Inputs:** `diameter` (m), `rhoParticle` (kg/m^3), `rhoFluid` (kg/m^3), `consistency` (Pa s^flowIndex), `flowIndex` (no unit), `g` (m/s^2).

**Result:** A single or double precision value in m/s. Invalid inputs, out-of-range inputs and non-finite results raise `FluidParticlesException`.

Signature: `double powerLawTerminalVelocityAmu(double diameter, double rhoParticle, double rhoFluid, double consistency, double flowIndex, double g)`.

### `powerLawTerminalVelocityKmy`

**In plain words:** Computes the power-law terminal velocity (KMY form).

**Inputs:** `diameter` (m), `rhoParticle` (kg/m^3), `rhoFluid` (kg/m^3), `consistency` (Pa s^flowIndex), `flowIndex` (no unit), `g` (m/s^2).

**Result:** A single or double precision value in m/s. Invalid inputs, out-of-range inputs and non-finite results raise `FluidParticlesException`.

Signature: `double powerLawTerminalVelocityKmy(double diameter, double rhoParticle, double rhoFluid, double consistency, double flowIndex, double g)`.

### `gravityYieldNumber`

**In plain words:** Computes the dimensionless gravity yield number.

**Inputs:** `yieldStress` (Pa), `diameter` (m), `rhoParticle` (kg/m^3), `rhoFluid` (kg/m^3), `g` (m/s^2).

**Result:** A single or double precision value with no unit. Invalid inputs, out-of-range inputs and non-finite results raise `FluidParticlesException`.

Signature: `double gravityYieldNumber(double yieldStress, double diameter, double rhoParticle, double rhoFluid, double g)`.

### `eotvosNumber`

**In plain words:** Computes the dimensionless Eotvos number.

**Inputs:** `diameter` (m), `rhoParticle` (kg/m^3), `rhoFluid` (kg/m^3), `surfaceTension` (N/m), `g` (m/s^2).

**Result:** A single or double precision value with no unit. Invalid inputs, out-of-range inputs and non-finite results raise `FluidParticlesException`.

Signature: `double eotvosNumber(double diameter, double rhoParticle, double rhoFluid, double surfaceTension, double g)`.

### `mortonNumber`

**In plain words:** Computes the dimensionless Morton number.

**Inputs:** `rhoParticle` (kg/m^3), `rhoFluid` (kg/m^3), `mu` (Pa s), `surfaceTension` (N/m), `g` (m/s^2).

**Result:** A single or double precision value with no unit. Invalid inputs, out-of-range inputs and non-finite results raise `FluidParticlesException`.

Signature: `double mortonNumber(double rhoParticle, double rhoFluid, double mu, double surfaceTension, double g)`.

### `mendelsonBubbleVelocity`

**In plain words:** Computes the Mendelson bubble rise velocity.

**Inputs:** `diameter` (m), `rhoFluid` (kg/m^3), `surfaceTension` (N/m), `g` (m/s^2).

**Result:** A single or double precision value in m/s. Invalid inputs, out-of-range inputs and non-finite results raise `FluidParticlesException`.

Signature: `double mendelsonBubbleVelocity(double diameter, double rhoFluid, double surfaceTension, double g)`.

### `daviesTaylorBubbleVelocity`

**In plain words:** Computes the Davies-Taylor bubble rise velocity.

**Inputs:** `curvatureRadius` (m), `g` (m/s^2).

**Result:** A single or double precision value in m/s. Invalid inputs, out-of-range inputs and non-finite results raise `FluidParticlesException`.

Signature: `double daviesTaylorBubbleVelocity(double curvatureRadius, double g)`.

### `bubbleDragCoefficientTomiyamaClean`

**In plain words:** Computes the Tomiyama bubble drag coefficient, clean liquid.

**Inputs:** `re` (no unit), `eotvos` (no unit).

**Result:** A single or double precision value with no unit. Invalid inputs, out-of-range inputs and non-finite results raise `FluidParticlesException`.

Signature: `double bubbleDragCoefficientTomiyamaClean(double re, double eotvos)`.

### `bubbleDragCoefficientTomiyamaContaminated`

**In plain words:** Computes the Tomiyama bubble drag coefficient, contaminated liquid.

**Inputs:** `re` (no unit), `eotvos` (no unit).

**Result:** A single or double precision value with no unit. Invalid inputs, out-of-range inputs and non-finite results raise `FluidParticlesException`.

Signature: `double bubbleDragCoefficientTomiyamaContaminated(double re, double eotvos)`.

### `distortedDragCoefficientIshiiZuber`

**In plain words:** Computes the Ishii-Zuber distorted-bubble drag coefficient.

**Inputs:** `eotvos` (no unit).

**Result:** A single or double precision value with no unit. Invalid inputs, out-of-range inputs and non-finite results raise `FluidParticlesException`.

Signature: `double distortedDragCoefficientIshiiZuber(double eotvos)`.

### `graceTerminalVelocity`

**In plain words:** Computes the Grace terminal velocity of a bubble or drop.

**Inputs:** `diameter` (m), `rhoParticle` (kg/m^3), `rhoFluid` (kg/m^3), `mu` (Pa s), `surfaceTension` (N/m), `g` (m/s^2).

**Result:** A single or double precision value in m/s. Invalid inputs, out-of-range inputs and non-finite results raise `FluidParticlesException`.

Signature: `double graceTerminalVelocity(double diameter, double rhoParticle, double rhoFluid, double mu, double surfaceTension, double g)`.

### `randomBedVoidageJeschar`

**In plain words:** Computes the Jeschar random-bed voidage.

**Inputs:** `diameterRatio` (no unit).

**Result:** A single or double precision value with no unit. Invalid inputs, out-of-range inputs and non-finite results raise `FluidParticlesException`.

Signature: `double randomBedVoidageJeschar(double diameterRatio)`.

### `randomBedVoidageDixon`

**In plain words:** Computes the Dixon random-bed voidage.

**Inputs:** `diameterRatio` (no unit).

**Result:** A single or double precision value with no unit. Invalid inputs, out-of-range inputs and non-finite results raise `FluidParticlesException`.

Signature: `double randomBedVoidageDixon(double diameterRatio)`.

### `version`

Returns the C library version as a string. It has no inputs.

### `errorKind`

Takes an encoded C error code (`int`) and returns `FluidParticlesException.Kind`.

### `errorKindName`

Takes an encoded C error code (`int`) and returns its category name as a string.

## Release notes

Version 0.1.2 adds the Java 22 package, both numeric precisions, copied error details,
callback solvers and native library loading.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-fluid-particles/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-fluid-particles/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
