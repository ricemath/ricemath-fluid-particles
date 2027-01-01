# fluidparticles, for COBOL

**Languages:** [Rust](https://github.com/ricemath/ricemath-fluid-particles/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fluid-particles/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fluid-particles/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-fluid-particles/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-fluid-particles/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-fluid-particles/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-fluid-particles/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-fluid-particles/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-fluid-particles/blob/main/docs/ada.md) | [COBOL](https://github.com/ricemath/ricemath-fluid-particles/blob/main/cobol/README.md) | [Kotlin](https://github.com/ricemath/ricemath-fluid-particles/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-fluid-particles/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-fluid-particles/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-fluid-particles/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-fluid-particles/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-fluid-particles/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-fluid-particles/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-fluid-particles/blob/main/vb/README.md)

This library calculates how small particles move through a fluid. A fluid is a gas or a liquid. For example, you can ask how fast a grain of sand sinks in a river. You can also ask how much pressure you lose when water flows through a tube that is full of gravel. Engineers, scientists and students use it to size filters, settling tanks and fluidized beds. You give it sizes, densities and fluid properties in SI units (metres, kilograms, seconds). It gives you a number back, or an error that says what is wrong with your input. It never guesses outside the range where a published method is valid.

The COBOL files call the C library of this project with `CALL`. They need GnuCOBOL 3 or later (`cobc`).

## Install

The COBOL files are not released yet. Use them from a checkout of the repository.

1. Install GnuCOBOL 3 or later. Check it with `cobc --version`.
2. Build the C library: `cargo build --release -p ricemath-fluid-particles-capi`. This makes `libricemath_fluid_particles_capi` in the folder `target/release`.
3. Copy the copybooks of the folder `cobol/copy` next to your program, or give their folder to `cobc` with `-I`.
4. Compile your program and link the C library:

```sh
cobc -x -free -fstatic-call -I cobol/copy -o myprogram myprogram.cob -L target/release -lricemath_fluid_particles_capi
LD_LIBRARY_PATH=target/release ./myprogram
```

The copybooks are:

- `RMSTATUS`: the status codes (`RM-STATUS-OK` and the error kinds).
- `RMLAW`: the codes of the drag laws, for `drag_coefficient` and `settling_velocity`.
- `RMBASSET`: the array history force entry.
- `RMDETAIL`: the record `RM-ERROR-DETAIL` and the flags of its `RM-DETAIL-SET` field.

## How a call looks

Each function of the C library is one `CALL`. Write the numbers `BY VALUE`. A C `double` is `COMP-2`. A drag law code is `BINARY-LONG`. Write the result field and the detail record `BY REFERENCE`. The function returns a status, so write `RETURNING` with a `BINARY-LONG` field. Use the free source format (`-free`).

Give `RM-ERROR-DETAIL` as the last argument to learn which input was wrong. You can give `NULL` when you do not need the detail: use a `POINTER` field that you set `TO NULL`, and pass it `BY VALUE`.

## Example

This program calculates the drag coefficient of a sphere at the particle Reynolds number 10. `Cd` is the drag coefficient.

```cobol
*> Example: the drag coefficient of a sphere at Reynolds number 10.
IDENTIFICATION DIVISION.
PROGRAM-ID. EXAMPLE.
DATA DIVISION.
WORKING-STORAGE SECTION.
COPY RMSTATUS.
COPY RMDETAIL.
01 WS-RE     USAGE COMP-2 VALUE 10.0.
01 WS-CD     USAGE COMP-2.
01 WS-STATUS USAGE BINARY-LONG.
01 WS-SHOWN  PIC 9.99.
PROCEDURE DIVISION.
MAIN-PARA.
    CALL "rm_fluidparticles_schiller_naumann_drag_coefficient"
        USING BY VALUE WS-RE
              BY REFERENCE WS-CD
              BY REFERENCE RM-ERROR-DETAIL
        RETURNING WS-STATUS
    IF WS-STATUS = RM-STATUS-OK
        MOVE WS-CD TO WS-SHOWN
        DISPLAY "Cd = " WS-SHOWN
    ELSE
        DISPLAY "status " WS-STATUS " field " RM-DETAIL-FIELD
    END-IF
    STOP RUN.
```

The output is:

```text
Cd = 4.15
```

## How to read an error

Every function returns a status. The status 0 (`RM-STATUS-OK`) means success: the result field has the answer. Any other status means the result field is not changed.

- The kind of the error is the status modulo 256: 1 `RM-STATUS-INVALID-INPUT`, 2 `RM-STATUS-OUT-OF-RANGE`, 3 `RM-STATUS-NO-VALUE`, 4 `RM-STATUS-NO-CONVERGENCE`, 5 `RM-STATUS-NULL-POINTER`, 6 `RM-STATUS-PANIC`, 7 `RM-STATUS-UNKNOWN-ERROR`.
- The status divided by 256, minus 1, is the place of the input that caused the error. The first input is 0.
- With a detail record, `RM-DETAIL-FIELD` names the input and `RM-DETAIL-REASON` says in words what is wrong.
- A bad input never stops your program. You always get a status.

## Functions

Each function takes SI units: metres, kilograms, seconds, pascals. The names below are the names of the C library without the prefix `rm_fluidparticles_`. Write the full name in the `CALL`.

### `oseen_drag_coefficient`

**In plain words:** Gives the drag on a sphere for slow flow, a little more exact than the Stokes value.

**Inputs:**
- `re`: the particle Reynolds number (no unit). It must be finite, more than 0, and at most 5.

**Result:** The drag coefficient `Cd` (no unit).

**It fails when:**
- `re` is not finite, or is 0 or less (`InvalidInput`).
- `re` is above 5 (`OutOfRange`). The crate does not go outside the range of the method.
- The result is too large for the number type (`NoValue`).

**Method:** It is the Stokes value with one correction term.

**COBOL call:** `CALL "rm_fluidparticles_oseen_drag_coefficient"`. Pass each number `BY VALUE` as `COMP-2`, then the result `BY REFERENCE` (`COMP-2`) and the detail record `BY REFERENCE` (`RM-ERROR-DETAIL`, or `NULL`). The status is the `RETURNING` value (`BINARY-LONG`).

### `schiller_naumann_drag_coefficient`

**In plain words:** Gives the drag on a sphere for flow from slow up to fast but not yet chaotic. It is a good default for many sand and droplet jobs.

**Inputs:**
- `re`: the particle Reynolds number (no unit). It must be finite, more than 0, and at most 1000.

**Result:** The drag coefficient `Cd` (no unit).

**It fails when:**
- `re` is not finite, or is 0 or less (`InvalidInput`).
- `re` is above 1000 (`OutOfRange`). The crate does not go outside the range of the method.
- The result is too large for the number type (`NoValue`).

**Method:** It is the Stokes value with a correction for faster flow.

**COBOL call:** `CALL "rm_fluidparticles_schiller_naumann_drag_coefficient"`. Pass each number `BY VALUE` as `COMP-2`, then the result `BY REFERENCE` (`COMP-2`) and the detail record `BY REFERENCE` (`RM-ERROR-DETAIL`, or `NULL`). The status is the `RETURNING` value (`BINARY-LONG`).

### `stokes_drag_coefficient`

**In plain words:** Gives the drag on a sphere when the flow is very slow and smooth. Use it for tiny particles in a thick fluid.

**Inputs:**
- `re`: the particle Reynolds number (no unit). It must be finite, more than 0, and at most 1.

**Result:** The drag coefficient `Cd` (no unit).

**It fails when:**
- `re` is not finite, or is 0 or less (`InvalidInput`).
- `re` is above 1 (`OutOfRange`). The crate does not go outside the range of the method.
- The result is too large for the number type (`NoValue`).

**Method:** It divides 24 by the Reynolds number.

**COBOL call:** `CALL "rm_fluidparticles_stokes_drag_coefficient"`. Pass each number `BY VALUE` as `COMP-2`, then the result `BY REFERENCE` (`COMP-2`) and the detail record `BY REFERENCE` (`RM-ERROR-DETAIL`, or `NULL`). The status is the `RETURNING` value (`BINARY-LONG`).

### `clift_gauvin_drag_coefficient`

**In plain words:** Gives the drag on a sphere over a very wide range of flow speed. Use it when the flow can be fast.

**Inputs:**
- `re`: the particle Reynolds number (no unit). It must be finite, more than 0, and at most 3e5.

**Result:** The drag coefficient `Cd` (no unit).

**It fails when:**
- `re` is not finite, or is 0 or less (`InvalidInput`).
- `re` is above 3e5 (`OutOfRange`). The crate does not go outside the range of the method.
- The result is too large for the number type (`NoValue`).

**Method:** It uses a published curve fit of measured data.

**COBOL call:** `CALL "rm_fluidparticles_clift_gauvin_drag_coefficient"`. Pass each number `BY VALUE` as `COMP-2`, then the result `BY REFERENCE` (`COMP-2`) and the detail record `BY REFERENCE` (`RM-ERROR-DETAIL`, or `NULL`). The status is the `RETURNING` value (`BINARY-LONG`).

### `haider_levenspiel_drag_coefficient`

**In plain words:** Gives the drag on a sphere with the sphere form of the Haider and Levenspiel fit.

**Inputs:**
- `re`: the particle Reynolds number (no unit). It must be finite, more than 0, and at most 2.6e5.

**Result:** The drag coefficient `Cd` (no unit).

**It fails when:**
- `re` is not finite, or is 0 or less (`InvalidInput`).
- `re` is above 2.6e5 (`OutOfRange`). The crate does not go outside the range of the method.
- The result is too large for the number type (`NoValue`).

**Method:** It uses a published curve fit of measured data.

**COBOL call:** `CALL "rm_fluidparticles_haider_levenspiel_drag_coefficient"`. Pass each number `BY VALUE` as `COMP-2`, then the result `BY REFERENCE` (`COMP-2`) and the detail record `BY REFERENCE` (`RM-ERROR-DETAIL`, or `NULL`). The status is the `RETURNING` value (`BINARY-LONG`).

### `morrison_drag_coefficient`

**In plain words:** Gives the drag on a sphere for the widest range of the sphere fits of this library.

**Inputs:**
- `re`: the particle Reynolds number (no unit). It must be finite, more than 0, and at most 1e6.

**Result:** The drag coefficient `Cd` (no unit).

**It fails when:**
- `re` is not finite, or is 0 or less (`InvalidInput`).
- `re` is above 1e6 (`OutOfRange`). The crate does not go outside the range of the method.
- The result is too large for the number type (`NoValue`).

**Method:** It uses a published curve fit of measured data.

**COBOL call:** `CALL "rm_fluidparticles_morrison_drag_coefficient"`. Pass each number `BY VALUE` as `COMP-2`, then the result `BY REFERENCE` (`COMP-2`) and the detail record `BY REFERENCE` (`RM-ERROR-DETAIL`, or `NULL`). The status is the `RETURNING` value (`BINARY-LONG`).

### `ganser_drag_coefficient`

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

**COBOL call:** `CALL "rm_fluidparticles_ganser_drag_coefficient"`. Pass each number `BY VALUE` as `COMP-2`, then the result `BY REFERENCE` (`COMP-2`) and the detail record `BY REFERENCE` (`RM-ERROR-DETAIL`, or `NULL`). The status is the `RETURNING` value (`BINARY-LONG`).

### `haider_levenspiel_shape_drag_coefficient`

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

**COBOL call:** `CALL "rm_fluidparticles_haider_levenspiel_shape_drag_coefficient"`. Pass each number `BY VALUE` as `COMP-2`, then the result `BY REFERENCE` (`COMP-2`) and the detail record `BY REFERENCE` (`RM-ERROR-DETAIL`, or `NULL`). The status is the `RETURNING` value (`BINARY-LONG`).

### `cheng_drag_coefficient`

**In plain words:** Gives the drag on a sphere with a short formula by Cheng. Use it when you want a simple explicit formula.

**Inputs:**
- `re`: the particle Reynolds number (no unit). It must be finite, more than 0, and at most 2e5.

**Result:** The drag coefficient `Cd` (no unit).

**It fails when:**
- `re` is not finite, or is 0 or less (`InvalidInput`).
- `re` is above 2e5 (`OutOfRange`). The crate does not go outside the range of the method.
- The result is too large for the number type (`NoValue`).

**Method:** It adds two simple terms that follow the Reynolds number.

**COBOL call:** `CALL "rm_fluidparticles_cheng_drag_coefficient"`. Pass each number `BY VALUE` as `COMP-2`, then the result `BY REFERENCE` (`COMP-2`) and the detail record `BY REFERENCE` (`RM-ERROR-DETAIL`, or `NULL`). The status is the `RETURNING` value (`BINARY-LONG`).

### `khan_richardson_drag_coefficient`

**In plain words:** Gives the drag on a sphere with a short formula by Khan and Richardson.

**Inputs:**
- `re`: the particle Reynolds number (no unit). It must be finite, more than 0, and at most 1e5.

**Result:** The drag coefficient `Cd` (no unit).

**It fails when:**
- `re` is not finite, or is 0 or less (`InvalidInput`).
- `re` is above 1e5 (`OutOfRange`). The crate does not go outside the range of the method.
- The result is too large for the number type (`NoValue`).

**Method:** It uses a published explicit curve fit.

**COBOL call:** `CALL "rm_fluidparticles_khan_richardson_drag_coefficient"`. Pass each number `BY VALUE` as `COMP-2`, then the result `BY REFERENCE` (`COMP-2`) and the detail record `BY REFERENCE` (`RM-ERROR-DETAIL`, or `NULL`). The status is the `RETURNING` value (`BINARY-LONG`).

### `rouse_drag_coefficient`

**In plain words:** Gives the drag on a sphere with the simple formula that Rouse proposed.

**Inputs:**
- `re`: the particle Reynolds number (no unit). It must be finite, more than 0, and at most 2e5.

**Result:** The drag coefficient `Cd` (no unit).

**It fails when:**
- `re` is not finite, or is 0 or less (`InvalidInput`).
- `re` is above 2e5 (`OutOfRange`). The crate does not go outside the range of the method.
- The result is too large for the number type (`NoValue`).

**Method:** It uses a published explicit curve fit.

**COBOL call:** `CALL "rm_fluidparticles_rouse_drag_coefficient"`. Pass each number `BY VALUE` as `COMP-2`, then the result `BY REFERENCE` (`COMP-2`) and the detail record `BY REFERENCE` (`RM-ERROR-DETAIL`, or `NULL`). The status is the `RETURNING` value (`BINARY-LONG`).

### `swamee_ojha_drag_coefficient`

**In plain words:** Gives the drag on a sphere with a short formula by Swamee and Ojha.

**Inputs:**
- `re`: the particle Reynolds number (no unit). It must be finite, more than 0, and at most 1.5e5.

**Result:** The drag coefficient `Cd` (no unit).

**It fails when:**
- `re` is not finite, or is 0 or less (`InvalidInput`).
- `re` is above 1.5e5 (`OutOfRange`). The crate does not go outside the range of the method.
- The result is too large for the number type (`NoValue`).

**Method:** It uses a published explicit curve fit.

**COBOL call:** `CALL "rm_fluidparticles_swamee_ojha_drag_coefficient"`. Pass each number `BY VALUE` as `COMP-2`, then the result `BY REFERENCE` (`COMP-2`) and the detail record `BY REFERENCE` (`RM-ERROR-DETAIL`, or `NULL`). The status is the `RETURNING` value (`BINARY-LONG`).

### `chitester_minimum_fluidization_reynolds`

**In plain words:** Tells you at which flow the bed starts to float, with the fit of Chitester and others. You only need the Archimedes number.

**Inputs:**
- `ar`: the Archimedes number (no unit). It must be finite and 0 or more.

**Result:** The Reynolds number at minimum fluidization (no unit).

**It fails when:**
- `ar` is not finite or is negative (`InvalidInput`).

**Method:** It uses a published curve fit.

**COBOL call:** `CALL "rm_fluidparticles_chitester_minimum_fluidization_reynolds"`. Pass each number `BY VALUE` as `COMP-2`, then the result `BY REFERENCE` (`COMP-2`) and the detail record `BY REFERENCE` (`RM-ERROR-DETAIL`, or `NULL`). The status is the `RETURNING` value (`BINARY-LONG`).

### `ergun_minimum_fluidization_reynolds`

**In plain words:** Tells you at which flow the bed starts to float, when you know the grain shape and the bed voidage.

**Inputs:**
- `ar`: the Archimedes number (no unit). It must be finite and 0 or more.
- `voidage`: the empty part of the bed at that point (no unit). It must be more than 0 and less than 1.
- `sphericity`: how close the grain is to a sphere (no unit). It must be more than 0 and at most 1.

**Result:** The Reynolds number at minimum fluidization (no unit).

**It fails when:**
- An input is not finite or is out of its limits (`InvalidInput`).

**Method:** It solves the Ergun balance between the weight of the bed and the pressure drop.

**COBOL call:** `CALL "rm_fluidparticles_ergun_minimum_fluidization_reynolds"`. Pass each number `BY VALUE` as `COMP-2`, then the result `BY REFERENCE` (`COMP-2`) and the detail record `BY REFERENCE` (`RM-ERROR-DETAIL`, or `NULL`). The status is the `RETURNING` value (`BINARY-LONG`).

### `grace_minimum_fluidization_reynolds`

**In plain words:** Tells you at which flow the bed starts to float, with the fit of Grace. You only need the Archimedes number.

**Inputs:**
- `ar`: the Archimedes number (no unit). It must be finite and 0 or more.

**Result:** The Reynolds number at minimum fluidization (no unit).

**It fails when:**
- `ar` is not finite or is negative (`InvalidInput`).

**Method:** It uses a published curve fit.

**COBOL call:** `CALL "rm_fluidparticles_grace_minimum_fluidization_reynolds"`. Pass each number `BY VALUE` as `COMP-2`, then the result `BY REFERENCE` (`COMP-2`) and the detail record `BY REFERENCE` (`RM-ERROR-DETAIL`, or `NULL`). The status is the `RETURNING` value (`BINARY-LONG`).

### `wen_yu_minimum_fluidization_reynolds`

**In plain words:** Tells you at which flow the bed starts to float, with the fit of Wen and Yu. You only need the Archimedes number.

**Inputs:**
- `ar`: the Archimedes number (no unit). It must be finite and 0 or more.

**Result:** The Reynolds number at minimum fluidization (no unit).

**It fails when:**
- `ar` is not finite or is negative (`InvalidInput`).

**Method:** It uses a published curve fit.

**COBOL call:** `CALL "rm_fluidparticles_wen_yu_minimum_fluidization_reynolds"`. Pass each number `BY VALUE` as `COMP-2`, then the result `BY REFERENCE` (`COMP-2`) and the detail record `BY REFERENCE` (`RM-ERROR-DETAIL`, or `NULL`). The status is the `RETURNING` value (`BINARY-LONG`).

### `expanded_bed_voidage`

**In plain words:** Tells you how open a bed of particles becomes when fluid flows up through it at a given speed.

**Inputs:**
- `velocity`: the upward fluid speed, in m/s. It must be finite and 0 or more.
- `v_terminal`: the speed of one particle alone, in m/s. It must be more than 0.
- `n`: the exponent (no unit). It must be more than 0.

**Result:** The voidage (no unit).

**It fails when:**
- An input is not finite or is out of its limits (`InvalidInput`).
- `velocity` is above `v_terminal` (`NoValue`).

**Method:** It reverses the hindered settling formula: the voidage is the speed ratio to the power 1 over `n`.

**COBOL call:** `CALL "rm_fluidparticles_expanded_bed_voidage"`. Pass each number `BY VALUE` as `COMP-2`, then the result `BY REFERENCE` (`COMP-2`) and the detail record `BY REFERENCE` (`RM-ERROR-DETAIL`, or `NULL`). The status is the `RETURNING` value (`BINARY-LONG`).

### `garside_al_dibouni_exponent`

**In plain words:** Gives the exponent for the slowdown of a crowd of particles, with the method of Garside and Al-Dibouni.

**Inputs:**
- `re`: the particle Reynolds number (no unit). It must be finite and 0 or more.

**Result:** The exponent `n` (no unit).

**It fails when:**
- `re` is not finite or is negative (`InvalidInput`).

**Method:** It uses the published Garside and Al-Dibouni fit.

**COBOL call:** `CALL "rm_fluidparticles_garside_al_dibouni_exponent"`. Pass each number `BY VALUE` as `COMP-2`, then the result `BY REFERENCE` (`COMP-2`) and the detail record `BY REFERENCE` (`RM-ERROR-DETAIL`, or `NULL`). The status is the `RETURNING` value (`BINARY-LONG`).

### `hindered_settling_velocity`

**In plain words:** Tells you how fast a particle settles in a crowd, when you know how fast it settles alone.

**Inputs:**
- `v_terminal`: the speed of one particle alone, in m/s. It must be finite.
- `voidage`: the part of the volume that is fluid (no unit). It must be more than 0 and at most 1.
- `n`: the exponent from one of the exponent functions (no unit). It must be 0 or more.

**Result:** The hindered speed, in m/s.

**It fails when:**
- An input is not finite or is out of its limits (`InvalidInput`).

**Method:** It multiplies the single-particle speed by the voidage to the power `n`.

**COBOL call:** `CALL "rm_fluidparticles_hindered_settling_velocity"`. Pass each number `BY VALUE` as `COMP-2`, then the result `BY REFERENCE` (`COMP-2`) and the detail record `BY REFERENCE` (`RM-ERROR-DETAIL`, or `NULL`). The status is the `RETURNING` value (`BINARY-LONG`).

### `richardson_zaki_exponent`

**In plain words:** Gives the exponent that tells how strongly a crowd of particles slows the settling. It also counts the effect of the tube wall.

**Inputs:**
- `re`: the particle Reynolds number (no unit). It must be finite and 0 or more.
- `wall_ratio`: particle diameter divided by tube diameter (no unit). It must be 0 or more and less than 1.

**Result:** The exponent `n` (no unit).

**It fails when:**
- `re` or `wall_ratio` is not finite or is out of its limits (`InvalidInput`).

**Method:** It uses the published Richardson and Zaki fit.

**COBOL call:** `CALL "rm_fluidparticles_richardson_zaki_exponent"`. Pass each number `BY VALUE` as `COMP-2`, then the result `BY REFERENCE` (`COMP-2`) and the detail record `BY REFERENCE` (`RM-ERROR-DETAIL`, or `NULL`). The status is the `RETURNING` value (`BINARY-LONG`).

### `rowe_exponent`

**In plain words:** Gives the exponent for the slowdown of a crowd of particles, with the method of Rowe.

**Inputs:**
- `re`: the particle Reynolds number (no unit). It must be finite and 0 or more.

**Result:** The exponent `n` (no unit).

**It fails when:**
- `re` is not finite or is negative (`InvalidInput`).

**Method:** It uses the published Rowe fit.

**COBOL call:** `CALL "rm_fluidparticles_rowe_exponent"`. Pass each number `BY VALUE` as `COMP-2`, then the result `BY REFERENCE` (`COMP-2`) and the detail record `BY REFERENCE` (`RM-ERROR-DETAIL`, or `NULL`). The status is the `RETURNING` value (`BINARY-LONG`).

### `drag_coefficient`

**In plain words:** Gives the drag coefficient with the law that you choose. Use it when the law is a setting of your program.

**Inputs:**
- `law`: the drag law (`DragLaw`). Some laws carry a sphericity or other shape values.
- `re`: the particle Reynolds number (no unit). It must be more than 0 and in the range of the law.

**Result:** The drag coefficient `Cd` (no unit).

**It fails when:**
- An input is not valid for the law (`InvalidInput`).
- An input is outside the range of the law (`OutOfRange`).

**Method:** It calls the function of the law that you choose.

**COBOL call:** `CALL "rm_fluidparticles_drag_coefficient"`. Pass each number `BY VALUE` as `COMP-2`, then the result `BY REFERENCE` (`COMP-2`) and the detail record `BY REFERENCE` (`RM-ERROR-DETAIL`, or `NULL`). The status is the `RETURNING` value (`BINARY-LONG`).

### `settling_velocity`

**In plain words:** Tells you how fast a particle falls at a steady speed, with the drag law that you choose.

**Inputs:**
- `law`: the drag law (`DragLaw`). Some laws carry a sphericity or other shape values. The type lists the laws that this function accepts.
- `diameter`: particle diameter, in m. It must be more than 0.
- `rho_particle`: particle density, in kg/m^3. It must be more than 0.
- `rho_fluid`: fluid density, in kg/m^3. It must be more than 0.
- `mu`: fluid viscosity, in Pa s. It must be more than 0.
- `g`: gravity, in m/s^2. It must be more than 0.

**Result:** The steady speed, in m/s.

**It fails when:**
- An input is not valid (`InvalidInput`).
- The answer is outside the range of the law (`OutOfRange`).

**Method:** It runs the terminal velocity solver with the drag function of the law.

**COBOL call:** `CALL "rm_fluidparticles_settling_velocity"`. Pass each number `BY VALUE` as `COMP-2`, then the result `BY REFERENCE` (`COMP-2`) and the detail record `BY REFERENCE` (`RM-ERROR-DETAIL`, or `NULL`). The status is the `RETURNING` value (`BINARY-LONG`).

### `archimedes_number`

**In plain words:** Tells you how strongly gravity drives a particle through a fluid, compared with the drag of the fluid. You need it to find the terminal speed.

**Inputs:**
- `diameter`: particle diameter, in m. It must be more than 0.
- `rho_particle`: particle density, in kg/m^3. It must be more than 0.
- `rho_fluid`: fluid density, in kg/m^3. It must be more than 0.
- `mu`: fluid viscosity, in Pa s. It must be more than 0.
- `g`: gravity, in m/s^2. It must be more than 0.

**Result:** The Archimedes number `Ar` (no unit).

**It fails when:**
- An input is not finite, or is 0 or less (`InvalidInput`).
- The result is too large for the number type (`NoValue`).

**Method:** It combines the density difference, gravity, diameter and viscosity in one number.

**COBOL call:** `CALL "rm_fluidparticles_archimedes_number"`. Pass each number `BY VALUE` as `COMP-2`, then the result `BY REFERENCE` (`COMP-2`) and the detail record `BY REFERENCE` (`RM-ERROR-DETAIL`, or `NULL`). The status is the `RETURNING` value (`BINARY-LONG`).

### `packed_bed_reynolds_number`

**In plain words:** Tells you if the flow between the grains of a packed bed is smooth or turbulent. Use it for a bed of particles, not for one particle.

**Inputs:**
- `velocity`: speed of the fluid if the bed were empty, in m/s. It must be finite.
- `diameter`: grain diameter, in m. It must be more than 0.
- `rho_fluid`: fluid density, in kg/m^3. It must be more than 0.
- `mu`: fluid viscosity, in Pa s. It must be more than 0.
- `voidage`: the part of the bed volume that is empty (no unit). It must be more than 0 and less than 1.

**Result:** The bed Reynolds number `Re'` (no unit).

**It fails when:**
- An input is not finite, or a positive input is 0 or less (`InvalidInput`).
- `voidage` is 0 or less, or 1 or more (`InvalidInput`).
- The result is too large for the number type (`NoValue`).

**Method:** It takes the particle Reynolds number and divides it by one minus the voidage.

**COBOL call:** `CALL "rm_fluidparticles_packed_bed_reynolds_number"`. Pass each number `BY VALUE` as `COMP-2`, then the result `BY REFERENCE` (`COMP-2`) and the detail record `BY REFERENCE` (`RM-ERROR-DETAIL`, or `NULL`). The status is the `RETURNING` value (`BINARY-LONG`).

### `particle_reynolds_number`

**In plain words:** Tells you if the flow around a moving particle is smooth or turbulent. You need it before you pick a drag law.

**Inputs:**
- `velocity`: speed of the particle against the fluid, in m/s. It must be finite.
- `diameter`: particle diameter, in m. It must be more than 0.
- `rho_fluid`: fluid density, in kg/m^3. It must be more than 0.
- `mu`: fluid viscosity, in Pa s. It must be more than 0.

**Result:** The Reynolds number `Re` (no unit).

**It fails when:**
- An input is not finite, or a positive input is 0 or less (`InvalidInput`).
- The result is too large for the number type (`NoValue`).

**Method:** It multiplies density, speed and diameter, and divides by the viscosity.

**COBOL call:** `CALL "rm_fluidparticles_particle_reynolds_number"`. Pass each number `BY VALUE` as `COMP-2`, then the result `BY REFERENCE` (`COMP-2`) and the detail record `BY REFERENCE` (`RM-ERROR-DETAIL`, or `NULL`). The status is the `RETURNING` value (`BINARY-LONG`).

### `ergun_pressure_gradient`

**In plain words:** Tells you how much pressure you lose for each metre of a packed bed. Use it to size a pump or a column.

**Inputs:**
- `diameter`: grain diameter, in m. It must be more than 0.
- `voidage`: the part of the bed volume that is empty (no unit). It must be more than 0 and less than 1.
- `velocity`: speed of the fluid if the bed were empty, in m/s. It must be 0 or more.
- `rho_fluid`: fluid density, in kg/m^3. It must be more than 0.
- `mu`: fluid viscosity, in Pa s. It must be more than 0.

**Result:** The pressure drop for each metre of bed, in Pa/m.

**It fails when:**
- An input is not finite or is out of its limits (`InvalidInput`).

**Method:** It adds a viscous term and an inertial term (the Ergun equation).

**COBOL call:** `CALL "rm_fluidparticles_ergun_pressure_gradient"`. Pass each number `BY VALUE` as `COMP-2`, then the result `BY REFERENCE` (`COMP-2`) and the detail record `BY REFERENCE` (`RM-ERROR-DETAIL`, or `NULL`). The status is the `RETURNING` value (`BINARY-LONG`).

### `ergun_superficial_velocity`

**In plain words:** Tells you how fast the fluid can flow through a packed bed for a pressure loss that you allow.

**Inputs:**
- `diameter`: grain diameter, in m. It must be more than 0.
- `voidage`: the part of the bed volume that is empty (no unit). It must be more than 0 and less than 1.
- `gradient`: the allowed pressure drop for each metre, in Pa/m. It must be 0 or more.
- `rho_fluid`: fluid density, in kg/m^3. It must be more than 0.
- `mu`: fluid viscosity, in Pa s. It must be more than 0.

**Result:** The speed of the fluid if the bed were empty, in m/s.

**It fails when:**
- An input is not finite or is out of its limits (`InvalidInput`).

**Method:** It solves the Ergun equation for the speed.

**COBOL call:** `CALL "rm_fluidparticles_ergun_superficial_velocity"`. Pass each number `BY VALUE` as `COMP-2`, then the result `BY REFERENCE` (`COMP-2`) and the detail record `BY REFERENCE` (`RM-ERROR-DETAIL`, or `NULL`). The status is the `RETURNING` value (`BINARY-LONG`).

### `kozeny_carman_pressure_gradient`

**In plain words:** Tells you the pressure loss for each metre of a packed bed when the flow is slow.

**Inputs:**
- `diameter`: grain diameter, in m. It must be more than 0.
- `voidage`: the part of the bed volume that is empty (no unit). It must be more than 0 and less than 1.
- `velocity`: speed of the fluid if the bed were empty, in m/s. It must be 0 or more.
- `rho_fluid`: fluid density, in kg/m^3. It must be more than 0.
- `mu`: fluid viscosity, in Pa s. It must be more than 0.

**Result:** The pressure drop for each metre of bed, in Pa/m.

**It fails when:**
- An input is not finite or is out of its limits (`InvalidInput`).
- The bed Reynolds number is above 10 (`OutOfRange`, named `velocity`).

**Method:** It uses the Kozeny-Carman equation, which holds for slow flow.

**COBOL call:** `CALL "rm_fluidparticles_kozeny_carman_pressure_gradient"`. Pass each number `BY VALUE` as `COMP-2`, then the result `BY REFERENCE` (`COMP-2`) and the detail record `BY REFERENCE` (`RM-ERROR-DETAIL`, or `NULL`). The status is the `RETURNING` value (`BINARY-LONG`).

### `kta_pressure_gradient`

**In plain words:** Tells you the pressure loss for each metre of a packed bed, with the KTA rule. Use it for beds with a voidage in a narrow band.

**Inputs:**
- `diameter`: grain diameter, in m. It must be more than 0.
- `voidage`: the part of the bed volume that is empty (no unit). It must be more than 0 and less than 1.
- `velocity`: speed of the fluid if the bed were empty, in m/s. It must be 0 or more.
- `rho_fluid`: fluid density, in kg/m^3. It must be more than 0.
- `mu`: fluid viscosity, in Pa s. It must be more than 0.

**Result:** The pressure drop for each metre of bed, in Pa/m.

**It fails when:**
- An input is not finite or is out of its limits (`InvalidInput`).
- `voidage` is below 0.36 or above 0.42 (`OutOfRange`).
- The bed Reynolds number is outside 1 to 1e5 (`OutOfRange`, named `velocity`).

**Method:** It uses the KTA correlation.

**COBOL call:** `CALL "rm_fluidparticles_kta_pressure_gradient"`. Pass each number `BY VALUE` as `COMP-2`, then the result `BY REFERENCE` (`COMP-2`) and the detail record `BY REFERENCE` (`RM-ERROR-DETAIL`, or `NULL`). The status is the `RETURNING` value (`BINARY-LONG`).

### `stokes_terminal_velocity`

**In plain words:** Tells you how fast a small particle falls in a thick fluid. It is the quick closed formula for slow flow.

**Inputs:**
- `diameter`: particle diameter, in m. It must be more than 0.
- `rho_particle`: particle density, in kg/m^3. It must be more than 0.
- `rho_fluid`: fluid density, in kg/m^3. It must be more than 0.
- `mu`: fluid viscosity, in Pa s. It must be more than 0.
- `g`: gravity, in m/s^2. It must be more than 0.

**Result:** The steady speed, in m/s.

**It fails when:**
- An input is not finite, or is 0 or less (`InvalidInput`).
- The particle Reynolds number of the answer is above 1 (`OutOfRange`, named `diameter`).

**Method:** It uses the Stokes formula: gravity times diameter squared times the density difference, divided by 18 times the viscosity.

**COBOL call:** `CALL "rm_fluidparticles_stokes_terminal_velocity"`. Pass each number `BY VALUE` as `COMP-2`, then the result `BY REFERENCE` (`COMP-2`) and the detail record `BY REFERENCE` (`RM-ERROR-DETAIL`, or `NULL`). The status is the `RETURNING` value (`BINARY-LONG`).

### `stokes_relaxation_time`

**In plain words:** Tells you how long a particle needs to adjust to a new fluid speed. A short time means that it follows the fluid fast.

**Inputs:**
- `diameter`: particle diameter, in m. It must be more than 0.
- `rho_particle`: particle density, in kg/m^3. It must be more than 0.
- `mu`: fluid viscosity, in Pa s. It must be more than 0.

**Result:** The relaxation time `tau`, in s.

**It fails when:**
- An input is not finite, or is 0 or less (`InvalidInput`).

**Method:** It uses the Stokes formula: density times diameter squared, divided by 18 times the viscosity.

**COBOL call:** `CALL "rm_fluidparticles_stokes_relaxation_time"`. Pass each number `BY VALUE` as `COMP-2`, then the result `BY REFERENCE` (`COMP-2`) and the detail record `BY REFERENCE` (`RM-ERROR-DETAIL`, or `NULL`). The status is the `RETURNING` value (`BINARY-LONG`).

### `stokes_transient_distance`

**In plain words:** Tells you how far a particle has moved some time after it starts to fall or to slow down.

**Inputs:**
- `time`: time since the start, in s. It must be 0 or more.
- `tau`: the relaxation time, in s. It must be more than 0.
- `v0`: the speed at the start, in m/s. It must be finite.
- `v_terminal`: the steady speed, in m/s. It must be finite.

**Result:** The distance moved, in m.

**It fails when:**
- An input is not finite, `time` is negative, or `tau` is 0 or less (`InvalidInput`).

**Method:** It adds up the speed over time in closed form.

**COBOL call:** `CALL "rm_fluidparticles_stokes_transient_distance"`. Pass each number `BY VALUE` as `COMP-2`, then the result `BY REFERENCE` (`COMP-2`) and the detail record `BY REFERENCE` (`RM-ERROR-DETAIL`, or `NULL`). The status is the `RETURNING` value (`BINARY-LONG`).

### `stokes_transient_velocity`

**In plain words:** Tells you how fast a particle moves some time after it starts to fall or to slow down.

**Inputs:**
- `time`: time since the start, in s. It must be 0 or more.
- `tau`: the relaxation time, in s. It must be more than 0.
- `v0`: the speed at the start, in m/s. It must be finite.
- `v_terminal`: the steady speed, in m/s. It must be finite.

**Result:** The speed at `time`, in m/s.

**It fails when:**
- An input is not finite, `time` is negative, or `tau` is 0 or less (`InvalidInput`).

**Method:** The speed moves from `v0` to `v_terminal` with an exponential decay.

**COBOL call:** `CALL "rm_fluidparticles_stokes_transient_velocity"`. Pass each number `BY VALUE` as `COMP-2`, then the result `BY REFERENCE` (`COMP-2`) and the detail record `BY REFERENCE` (`RM-ERROR-DETAIL`, or `NULL`). The status is the `RETURNING` value (`BINARY-LONG`).

### `almedeij_drag_coefficient`

**In plain words:** Gives the drag coefficient of a sphere with the Almedeij fit.

**Inputs:** `re`, in that order. Use SI units for physical quantities.

**COBOL call:** `CALL "rm_fluidparticles_almedeij_drag_coefficient"`. Pass each input `BY VALUE` as `COMP-2`, then the result `BY REFERENCE` as `COMP-2` and `RM-ERROR-DETAIL` `BY REFERENCE`. The status is the `RETURNING` field (`BINARY-LONG`).

### `babu_minimum_fluidization_reynolds`

**In plain words:** Gives the Reynolds number at which a particle bed starts to fluidize with the Babu fit.

**Inputs:** `ar`, in that order. Use SI units for physical quantities.

**COBOL call:** `CALL "rm_fluidparticles_babu_minimum_fluidization_reynolds"`. Pass each input `BY VALUE` as `COMP-2`, then the result `BY REFERENCE` as `COMP-2` and `RM-ERROR-DETAIL` `BY REFERENCE`. The status is the `RETURNING` field (`BINARY-LONG`).

### `bed_height_at_voidage`

**In plain words:** Gives the height of a bed after its voidage changes, with the same amount of solids.

**Inputs:** `height0`, `voidage0`, `voidage`, in that order. Use SI units for physical quantities.

**COBOL call:** `CALL "rm_fluidparticles_bed_height_at_voidage"`. Pass each input `BY VALUE` as `COMP-2`, then the result `BY REFERENCE` as `COMP-2` and `RM-ERROR-DETAIL` `BY REFERENCE`. The status is the `RETURNING` field (`BINARY-LONG`).

### `bubble_drag_coefficient_tomiyama_clean`

**In plain words:** Gives the drag coefficient of a clean bubble with the Tomiyama fit.

**Inputs:** `re`, `eotvos`, in that order. Use SI units for physical quantities.

**COBOL call:** `CALL "rm_fluidparticles_bubble_drag_coefficient_tomiyama_clean"`. Pass each input `BY VALUE` as `COMP-2`, then the result `BY REFERENCE` as `COMP-2` and `RM-ERROR-DETAIL` `BY REFERENCE`. The status is the `RETURNING` field (`BINARY-LONG`).

### `bubble_drag_coefficient_tomiyama_contaminated`

**In plain words:** Gives the drag coefficient of a contaminated bubble with the Tomiyama fit.

**Inputs:** `re`, `eotvos`, in that order. Use SI units for physical quantities.

**COBOL call:** `CALL "rm_fluidparticles_bubble_drag_coefficient_tomiyama_contaminated"`. Pass each input `BY VALUE` as `COMP-2`, then the result `BY REFERENCE` as `COMP-2` and `RM-ERROR-DETAIL` `BY REFERENCE`. The status is the `RETURNING` field (`BINARY-LONG`).

### `ceylan_drag_coefficient`

**In plain words:** Gives the drag coefficient of a sphere with the Ceylan fit.

**Inputs:** `re`, in that order. Use SI units for physical quantities.

**COBOL call:** `CALL "rm_fluidparticles_ceylan_drag_coefficient"`. Pass each input `BY VALUE` as `COMP-2`, then the result `BY REFERENCE` as `COMP-2` and `RM-ERROR-DETAIL` `BY REFERENCE`. The status is the `RETURNING` field (`BINARY-LONG`).

### `davies_taylor_bubble_velocity`

**In plain words:** Gives the rise speed of a bubble with the Davies and Taylor relation.

**Inputs:** `curvature_radius`, `g`, in that order. Use SI units for physical quantities.

**COBOL call:** `CALL "rm_fluidparticles_davies_taylor_bubble_velocity"`. Pass each input `BY VALUE` as `COMP-2`, then the result `BY REFERENCE` as `COMP-2` and `RM-ERROR-DETAIL` `BY REFERENCE`. The status is the `RETURNING` field (`BINARY-LONG`).

### `di_felice_wall_factor`

**In plain words:** Gives the correction for a tube wall with the Di Felice relation.

**Inputs:** `re`, `wall_ratio`, in that order. Use SI units for physical quantities.

**COBOL call:** `CALL "rm_fluidparticles_di_felice_wall_factor"`. Pass each input `BY VALUE` as `COMP-2`, then the result `BY REFERENCE` as `COMP-2` and `RM-ERROR-DETAIL` `BY REFERENCE`. The status is the `RETURNING` field (`BINARY-LONG`).

### `dimensionless_diameter`

**In plain words:** Turns a particle diameter into the dimensionless diameter `d*` that settling laws use.

**Inputs:** `diameter`, `rho_particle`, `rho_fluid`, `mu`, `g`, in that order. Use SI units for physical quantities.

**COBOL call:** `CALL "rm_fluidparticles_dimensionless_diameter"`. Pass each input `BY VALUE` as `COMP-2`, then the result `BY REFERENCE` as `COMP-2` and `RM-ERROR-DETAIL` `BY REFERENCE`. The status is the `RETURNING` field (`BINARY-LONG`).

### `dimensionless_velocity`

**In plain words:** Turns a particle speed into the dimensionless velocity `v*` that settling laws use. The sign of the speed does not matter.

**Inputs:** `velocity`, `rho_particle`, `rho_fluid`, `mu`, `g`, in that order. Use SI units for physical quantities.

**COBOL call:** `CALL "rm_fluidparticles_dimensionless_velocity"`. Pass each input `BY VALUE` as `COMP-2`, then the result `BY REFERENCE` as `COMP-2` and `RM-ERROR-DETAIL` `BY REFERENCE`. The status is the `RETURNING` field (`BINARY-LONG`).

### `distorted_drag_coefficient_ishii_zuber`

**In plain words:** Gives the drag coefficient of a distorted fluid particle with the Ishii and Zuber relation.

**Inputs:** `eotvos`, in that order. Use SI units for physical quantities.

**COBOL call:** `CALL "rm_fluidparticles_distorted_drag_coefficient_ishii_zuber"`. Pass each input `BY VALUE` as `COMP-2`, then the result `BY REFERENCE` as `COMP-2` and `RM-ERROR-DETAIL` `BY REFERENCE`. The status is the `RETURNING` field (`BINARY-LONG`).

### `engelund_hansen_drag_coefficient`

**In plain words:** Gives the drag coefficient of a sphere with the Engelund and Hansen fit.

**Inputs:** `re`, in that order. Use SI units for physical quantities.

**COBOL call:** `CALL "rm_fluidparticles_engelund_hansen_drag_coefficient"`. Pass each input `BY VALUE` as `COMP-2`, then the result `BY REFERENCE` as `COMP-2` and `RM-ERROR-DETAIL` `BY REFERENCE`. The status is the `RETURNING` field (`BINARY-LONG`).

### `ferguson_church_dimensionless_velocity`

**In plain words:** Gives the dimensionless settling velocity of a grain from its dimensionless diameter, with the law of Ferguson and Church.

**Inputs:** `d_star`, `c1`, `c2`, in that order. Use SI units for physical quantities.

**COBOL call:** `CALL "rm_fluidparticles_ferguson_church_dimensionless_velocity"`. Pass each input `BY VALUE` as `COMP-2`, then the result `BY REFERENCE` as `COMP-2` and `RM-ERROR-DETAIL` `BY REFERENCE`. The status is the `RETURNING` field (`BINARY-LONG`).

### `fluidized_bed_pressure_drop`

**In plain words:** Gives the pressure drop across a fluidized bed from the buoyant weight of its solids.

**Inputs:** `height`, `voidage`, `rho_particle`, `rho_fluid`, `g`, in that order. Use SI units for physical quantities.

**COBOL call:** `CALL "rm_fluidparticles_fluidized_bed_pressure_drop"`. Pass each input `BY VALUE` as `COMP-2`, then the result `BY REFERENCE` as `COMP-2` and `RM-ERROR-DETAIL` `BY REFERENCE`. The status is the `RETURNING` field (`BINARY-LONG`).

### `francis_wall_factor`

**In plain words:** Gives the correction for a tube wall with the Francis relation.

**Inputs:** `wall_ratio`, in that order. Use SI units for physical quantities.

**COBOL call:** `CALL "rm_fluidparticles_francis_wall_factor"`. Pass each input `BY VALUE` as `COMP-2`, then the result `BY REFERENCE` as `COMP-2` and `RM-ERROR-DETAIL` `BY REFERENCE`. The status is the `RETURNING` field (`BINARY-LONG`).

### `grace_terminal_velocity`

**In plain words:** Gives the terminal speed of a fluid particle with the Grace relation.

**Inputs:** `diameter`, `rho_particle`, `rho_fluid`, `mu`, `surface_tension`, `g`, in that order. Use SI units for physical quantities.

**COBOL call:** `CALL "rm_fluidparticles_grace_terminal_velocity"`. Pass each input `BY VALUE` as `COMP-2`, then the result `BY REFERENCE` as `COMP-2` and `RM-ERROR-DETAIL` `BY REFERENCE`. The status is the `RETURNING` field (`BINARY-LONG`).

### `graf_drag_coefficient`

**In plain words:** Gives the drag coefficient of a sphere with the Graf fit.

**Inputs:** `re`, in that order. Use SI units for physical quantities.

**COBOL call:** `CALL "rm_fluidparticles_graf_drag_coefficient"`. Pass each input `BY VALUE` as `COMP-2`, then the result `BY REFERENCE` as `COMP-2` and `RM-ERROR-DETAIL` `BY REFERENCE`. The status is the `RETURNING` field (`BINARY-LONG`).

### `gravity_yield_number`

**In plain words:** Compares the yield stress of the fluid with the buoyant weight of a particle.

**Inputs:** `yield_stress`, `diameter`, `rho_particle`, `rho_fluid`, `g`, in that order. Use SI units for physical quantities.

**COBOL call:** `CALL "rm_fluidparticles_gravity_yield_number"`. Pass each input `BY VALUE` as `COMP-2`, then the result `BY REFERENCE` as `COMP-2` and `RM-ERROR-DETAIL` `BY REFERENCE`. The status is the `RETURNING` field (`BINARY-LONG`).

### `haberman_sayre_wall_factor`

**In plain words:** Gives the correction for a tube wall with the Haberman and Sayre relation.

**Inputs:** `wall_ratio`, in that order. Use SI units for physical quantities.

**COBOL call:** `CALL "rm_fluidparticles_haberman_sayre_wall_factor"`. Pass each input `BY VALUE` as `COMP-2`, then the result `BY REFERENCE` as `COMP-2` and `RM-ERROR-DETAIL` `BY REFERENCE`. The status is the `RETURNING` field (`BINARY-LONG`).

### `hadamard_rybczynski_drag_coefficient`

**In plain words:** Gives the drag coefficient of a drop or bubble in slow flow.

**Inputs:** `re`, `viscosity_ratio`, in that order. Use SI units for physical quantities.

**COBOL call:** `CALL "rm_fluidparticles_hadamard_rybczynski_drag_coefficient"`. Pass each input `BY VALUE` as `COMP-2`, then the result `BY REFERENCE` as `COMP-2` and `RM-ERROR-DETAIL` `BY REFERENCE`. The status is the `RETURNING` field (`BINARY-LONG`).

### `hadamard_rybczynski_factor`

**In plain words:** Tells how much a drop or bubble with a fluid inside drags less than a solid sphere of the same size.

**Inputs:** `viscosity_ratio`, in that order. Use SI units for physical quantities.

**COBOL call:** `CALL "rm_fluidparticles_hadamard_rybczynski_factor"`. Pass each input `BY VALUE` as `COMP-2`, then the result `BY REFERENCE` as `COMP-2` and `RM-ERROR-DETAIL` `BY REFERENCE`. The status is the `RETURNING` field (`BINARY-LONG`).

### `hadamard_rybczynski_terminal_velocity`

**In plain words:** Tells you how fast a drop or bubble rises or falls at its steady speed in slow flow.

**Inputs:** `diameter`, `rho_particle`, `rho_fluid`, `mu`, `mu_particle`, `g`, in that order. Use SI units for physical quantities.

**COBOL call:** `CALL "rm_fluidparticles_hadamard_rybczynski_terminal_velocity"`. Pass each input `BY VALUE` as `COMP-2`, then the result `BY REFERENCE` as `COMP-2` and `RM-ERROR-DETAIL` `BY REFERENCE`. The status is the `RETURNING` field (`BINARY-LONG`).

### `holzer_sommerfeld_drag_coefficient`

**In plain words:** Gives the drag coefficient of a non-spherical particle with the Holzer and Sommerfeld fit.

**Inputs:** `re`, `sphericity`, `crosswise_sphericity`, in that order. Use SI units for physical quantities.

**COBOL call:** `CALL "rm_fluidparticles_holzer_sommerfeld_drag_coefficient"`. Pass each input `BY VALUE` as `COMP-2`, then the result `BY REFERENCE` as `COMP-2` and `RM-ERROR-DETAIL` `BY REFERENCE`. The status is the `RETURNING` field (`BINARY-LONG`).

### `mendelson_bubble_velocity`

**In plain words:** Gives the rise speed of a large bubble with the Mendelson relation.

**Inputs:** `diameter`, `rho_fluid`, `surface_tension`, `g`, in that order. Use SI units for physical quantities.

**COBOL call:** `CALL "rm_fluidparticles_mendelson_bubble_velocity"`. Pass each input `BY VALUE` as `COMP-2`, then the result `BY REFERENCE` as `COMP-2` and `RM-ERROR-DETAIL` `BY REFERENCE`. The status is the `RETURNING` field (`BINARY-LONG`).

### `mikhailov_freire_drag_coefficient`

**In plain words:** Gives the drag coefficient of a sphere with the Mikhailov and Freire fit.

**Inputs:** `re`, in that order. Use SI units for physical quantities.

**COBOL call:** `CALL "rm_fluidparticles_mikhailov_freire_drag_coefficient"`. Pass each input `BY VALUE` as `COMP-2`, then the result `BY REFERENCE` as `COMP-2` and `RM-ERROR-DETAIL` `BY REFERENCE`. The status is the `RETURNING` field (`BINARY-LONG`).

### `munroe_wall_factor`

**In plain words:** Gives the correction for a tube wall with the Munroe relation.

**Inputs:** `wall_ratio`, in that order. Use SI units for physical quantities.

**COBOL call:** `CALL "rm_fluidparticles_munroe_wall_factor"`. Pass each input `BY VALUE` as `COMP-2`, then the result `BY REFERENCE` as `COMP-2` and `RM-ERROR-DETAIL` `BY REFERENCE`. The status is the `RETURNING` field (`BINARY-LONG`).

### `power_law_drag_coefficient_amu`

**In plain words:** Gives the drag coefficient of a sphere in a power-law fluid, in the AMU form.

**Inputs:** `re`, `flow_index`, in that order. Use SI units for physical quantities.

**COBOL call:** `CALL "rm_fluidparticles_power_law_drag_coefficient_amu"`. Pass each input `BY VALUE` as `COMP-2`, then the result `BY REFERENCE` as `COMP-2` and `RM-ERROR-DETAIL` `BY REFERENCE`. The status is the `RETURNING` field (`BINARY-LONG`).

### `power_law_drag_coefficient_kmy`

**In plain words:** Gives the drag coefficient of a sphere in a power-law fluid, in the KMY form.

**Inputs:** `re`, `flow_index`, in that order. Use SI units for physical quantities.

**COBOL call:** `CALL "rm_fluidparticles_power_law_drag_coefficient_kmy"`. Pass each input `BY VALUE` as `COMP-2`, then the result `BY REFERENCE` as `COMP-2` and `RM-ERROR-DETAIL` `BY REFERENCE`. The status is the `RETURNING` field (`BINARY-LONG`).

### `power_law_particle_reynolds_number`

**In plain words:** Gives the particle Reynolds number in a power-law fluid.

**Inputs:** `velocity`, `diameter`, `rho_fluid`, `consistency`, `flow_index`, in that order. Use SI units for physical quantities.

**COBOL call:** `CALL "rm_fluidparticles_power_law_particle_reynolds_number"`. Pass each input `BY VALUE` as `COMP-2`, then the result `BY REFERENCE` as `COMP-2` and `RM-ERROR-DETAIL` `BY REFERENCE`. The status is the `RETURNING` field (`BINARY-LONG`).

### `power_law_terminal_velocity_amu`

**In plain words:** Gives the terminal speed of a sphere in a power-law fluid, in the AMU form.

**Inputs:** `diameter`, `rho_particle`, `rho_fluid`, `consistency`, `flow_index`, `g`, in that order. Use SI units for physical quantities.

**COBOL call:** `CALL "rm_fluidparticles_power_law_terminal_velocity_amu"`. Pass each input `BY VALUE` as `COMP-2`, then the result `BY REFERENCE` as `COMP-2` and `RM-ERROR-DETAIL` `BY REFERENCE`. The status is the `RETURNING` field (`BINARY-LONG`).

### `power_law_terminal_velocity_kmy`

**In plain words:** Gives the terminal speed of a sphere in a power-law fluid, in the KMY form.

**Inputs:** `diameter`, `rho_particle`, `rho_fluid`, `consistency`, `flow_index`, `g`, in that order. Use SI units for physical quantities.

**COBOL call:** `CALL "rm_fluidparticles_power_law_terminal_velocity_kmy"`. Pass each input `BY VALUE` as `COMP-2`, then the result `BY REFERENCE` as `COMP-2` and `RM-ERROR-DETAIL` `BY REFERENCE`. The status is the `RETURNING` field (`BINARY-LONG`).

### `random_bed_voidage_dixon`

**In plain words:** Gives the void fraction of a random bed of spheres with the Dixon relation.

**Inputs:** `diameter_ratio`, in that order. Use SI units for physical quantities.

**COBOL call:** `CALL "rm_fluidparticles_random_bed_voidage_dixon"`. Pass each input `BY VALUE` as `COMP-2`, then the result `BY REFERENCE` as `COMP-2` and `RM-ERROR-DETAIL` `BY REFERENCE`. The status is the `RETURNING` field (`BINARY-LONG`).

### `random_bed_voidage_jeschar`

**In plain words:** Gives the void fraction of a random bed of spheres with the Jeschar relation.

**Inputs:** `diameter_ratio`, in that order. Use SI units for physical quantities.

**COBOL call:** `CALL "rm_fluidparticles_random_bed_voidage_jeschar"`. Pass each input `BY VALUE` as `COMP-2`, then the result `BY REFERENCE` as `COMP-2` and `RM-ERROR-DETAIL` `BY REFERENCE`. The status is the `RETURNING` field (`BINARY-LONG`).

### `richardson_minimum_fluidization_reynolds`

**In plain words:** Gives the Reynolds number at which a particle bed starts to fluidize with the Richardson fit.

**Inputs:** `ar`, in that order. Use SI units for physical quantities.

**COBOL call:** `CALL "rm_fluidparticles_richardson_minimum_fluidization_reynolds"`. Pass each input `BY VALUE` as `COMP-2`, then the result `BY REFERENCE` as `COMP-2` and `RM-ERROR-DETAIL` `BY REFERENCE`. The status is the `RETURNING` field (`BINARY-LONG`).

### `saxena_vogel_minimum_fluidization_reynolds`

**In plain words:** Gives the Reynolds number at which a particle bed starts to fluidize with the Saxena and Vogel fit.

**Inputs:** `ar`, in that order. Use SI units for physical quantities.

**COBOL call:** `CALL "rm_fluidparticles_saxena_vogel_minimum_fluidization_reynolds"`. Pass each input `BY VALUE` as `COMP-2`, then the result `BY REFERENCE` as `COMP-2` and `RM-ERROR-DETAIL` `BY REFERENCE`. The status is the `RETURNING` field (`BINARY-LONG`).

### `thonglimp_minimum_fluidization_reynolds`

**In plain words:** Gives the Reynolds number at which a particle bed starts to fluidize with the Thonglimp fit.

**Inputs:** `ar`, in that order. Use SI units for physical quantities.

**COBOL call:** `CALL "rm_fluidparticles_thonglimp_minimum_fluidization_reynolds"`. Pass each input `BY VALUE` as `COMP-2`, then the result `BY REFERENCE` as `COMP-2` and `RM-ERROR-DETAIL` `BY REFERENCE`. The status is the `RETURNING` field (`BINARY-LONG`).

### `tran_cong_drag_coefficient`

**In plain words:** Gives the drag coefficient of a non-spherical particle with the Tran-Cong fit.

**Inputs:** `re`, `diameter_ratio`, `circularity`, in that order. Use SI units for physical quantities.

**COBOL call:** `CALL "rm_fluidparticles_tran_cong_drag_coefficient"`. Pass each input `BY VALUE` as `COMP-2`, then the result `BY REFERENCE` as `COMP-2` and `RM-ERROR-DETAIL` `BY REFERENCE`. The status is the `RETURNING` field (`BINARY-LONG`).

### `wen_yu_voidage_inertial`

**In plain words:** Gives the voidage function of a suspension in the inertial range with the Wen and Yu relation.

**Inputs:** `sphericity`, in that order. Use SI units for physical quantities.

**COBOL call:** `CALL "rm_fluidparticles_wen_yu_voidage_inertial"`. Pass each input `BY VALUE` as `COMP-2`, then the result `BY REFERENCE` as `COMP-2` and `RM-ERROR-DETAIL` `BY REFERENCE`. The status is the `RETURNING` field (`BINARY-LONG`).

### `wen_yu_voidage_viscous`

**In plain words:** Gives the voidage function of a suspension in the viscous range with the Wen and Yu relation.

**Inputs:** `sphericity`, in that order. Use SI units for physical quantities.

**COBOL call:** `CALL "rm_fluidparticles_wen_yu_voidage_viscous"`. Pass each input `BY VALUE` as `COMP-2`, then the result `BY REFERENCE` as `COMP-2` and `RM-ERROR-DETAIL` `BY REFERENCE`. The status is the `RETURNING` field (`BINARY-LONG`).

### `basset_history_force`

**In plain words:** Gives the force caused by the past changes in a particle's speed relative to the fluid.

**Inputs:** A table of at least two relative velocities (`COMP-2`, m/s), the sample count (`size_t`), and `dt`, `diameter`, `rho_fluid`, `mu` (`COMP-2`, in seconds, metres, kg/m^3 and Pa s). The samples are equally spaced in time. Each scalar must be finite and positive; velocities must be finite.

**Result:** The signed history force in newtons along the velocity axis.

**COBOL call:** Copy `RMBASSET` and use `CALL RM-BASSET-HISTORY-FORCE`, whose C name is `rm_fluidparticles_basset_history_force`:

```cobol
CALL RM-BASSET-HISTORY-FORCE
    USING BY REFERENCE WS-HISTORY BY VALUE WS-COUNT
          BY VALUE WS-DT BY VALUE WS-DIAMETER BY VALUE WS-RHO-FLUID BY VALUE WS-MU
          BY REFERENCE WS-FORCE BY REFERENCE RM-ERROR-DETAIL
    RETURNING WS-STATUS
```

Declare `WS-COUNT` as `BINARY-DOUBLE UNSIGNED` on a 64-bit ABI or `BINARY-LONG UNSIGNED` on a 32-bit ABI, to match C `size_t`. The history table and result use `COMP-2`. A missing history or result pointer returns `NullPointer`. Fewer than two samples or an invalid scalar returns `InvalidInput`. The output stays unchanged on failure.

## Not in this language

These functions cannot be called from COBOL in this release.

- `terminal_reynolds_number` and `terminal_velocity` need a callback that gets a `double` by value and gives a `double` back. A COBOL program cannot take a `double` by value or return one, so a `PROCEDURE-POINTER` to a COBOL program does not fit the C callback.
- `particle_trajectory_step` needs the same kind of callback for its `drag` argument, so it cannot be called from COBOL either.
- The batch functions and `batch_kernel` are not part of the C library.
- The `_f32` functions of the C library (single precision) are not bound. Use the `COMP-2` functions.

Not in this language: batch_kernel, oseen_drag_coefficient_batch, particle_trajectory_step, rouse_drag_coefficient_batch, stokes_drag_coefficient_batch, terminal_reynolds_number, terminal_velocity

## Release notes

Newest first.

- 0.1.1 (2026-12-17): the first COBOL version.
  - It has copybooks for the status codes, the drag law codes and the error detail record of the C library.
  - It calls the double precision functions of the C library, with the exception of the two functions that need a callback.
  - It is not released yet. Build it from a checkout, as the Install section shows.
- 0.1.0 (2026-12-08): the Rust library only. There was no COBOL version.

## Source

The source files are in the folder [cobol](https://github.com/ricemath/ricemath-fluid-particles/tree/main/cobol).

## Optional uncertainty

See also the guide [Numbers with an uncertainty](https://github.com/ricemath/ricemath-fluid-particles/blob/main/docs/guide/numbers-with-an-uncertainty.md).

Everything above is unchanged: a plain call takes numbers `BY VALUE` and returns the same status and result as before. This section is for inputs that come from a measurement.

The copybook `RMUNCERTAIN` has an entry that ends in `-U` for each double precision function of this page that has an uncertainty form in C, from the lists below (for example `RM-STOKES-DRAG-COEFFICIENT-U`), and the count of inputs as `...-U-N`. Copy it next to your program with the other copybooks. Compare the two calls:

| Call | Inputs | Result |
| --- | --- | --- |
| plain, `CALL "rm_fluidparticles_stokes_drag_coefficient"` | each number `BY VALUE` | the value in a `COMP-2` field |
| `CALL RM-STOKES-DRAG-COEFFICIENT-U` | one table of values, one table of standard deviations (`std_dev`, in the unit of the input; for a temperature, a difference) and a correlation table or `NULL`, each `BY REFERENCE`, in the plain order | `RM-MEASURED-OUT` (`RM-OUT-VALUE`, `RM-OUT-STD-DEV`, `RM-OUT-NOTE`), a gradient table and `RM-ERROR-DETAIL` |

A `std_dev` of 0 means the input is exact. With `NULL` for the correlation the inputs are independent. A negative, infinite or NaN `std_dev` gives the status 8 (kind 8) with `std_dev` in `RM-DETAIL-FIELD`. A nominal error keeps its status and reason.

Read `RM-OUT-NOTE` after each call that returns `RM-STATUS-OK`. The note 0 means nothing to report. Otherwise the note modulo 256 is the kind (`RM-NOTE-NEAR-LIMIT` or `RM-NOTE-UNAVAILABLE`), the note divided by 256 is the place of the input (first is 1), and `CALL RM-NOTE-TEXT-FN USING BY VALUE RM-OUT-NOTE RETURNING pointer` gives the text. The call returns the status 10 when no output is available. The file `cobol/examples/measured.cob` shows it:

```cobol
CALL RM-STOKES-DRAG-COEFFICIENT-U
    USING BY REFERENCE WS-VALS BY REFERENCE WS-DEVS BY VALUE WS-NULL
          BY REFERENCE RM-MEASURED-OUT BY REFERENCE WS-GRADS
          BY REFERENCE RM-ERROR-DETAIL RETURNING WS-STATUS
```

The output of the whole program is:

```text
Cd = 48.00 +/- 0.47
no note
Cd = 24.24 +/- 0.24
note kind +0000000001 input +0000000001: near_limit: an input interval reaches a limit or a corner
```

The plain calls do not change.

### Additional calls with an uncertainty

Use the same array call form above for these entries in `RMUNCERTAIN`. Each table follows the input order of its plain function. All tables contain `COMP-2` values. Pass a null correlation pointer `BY VALUE` for independent inputs, or the correlation table `BY REFERENCE`. Pass the output record, gradient and detail `BY REFERENCE`, and read the returned status and `RM-OUT-NOTE`.

| Plain function | COBOL call | Input count |
| --- | --- | --- |
| `almedeij_drag_coefficient` | `CALL RM-ALMEDEIJ-DRAG-COEFFICIENT-U` | 1 |
| `babu_minimum_fluidization_reynolds` | `CALL RM-BABU-MINIMUM-FLUIDIZATION-REYNOLDS-U` | 1 |
| `bed_height_at_voidage` | `CALL RM-BED-HEIGHT-AT-VOIDAGE-U` | 3 |
| `bubble_drag_coefficient_tomiyama_clean` | `CALL RM-BUBBLE-DRAG-COEFFICIENT-TOMIYAMA-CLEAN-U` | 2 |
| `bubble_drag_coefficient_tomiyama_contaminated` | `CALL RM-BUBBLE-DRAG-COEFFICIENT-TOMIYAMA-CONTAMINATED-U` | 2 |
| `ceylan_drag_coefficient` | `CALL RM-CEYLAN-DRAG-COEFFICIENT-U` | 1 |
| `davies_taylor_bubble_velocity` | `CALL RM-DAVIES-TAYLOR-BUBBLE-VELOCITY-U` | 2 |
| `di_felice_wall_factor` | `CALL RM-DI-FELICE-WALL-FACTOR-U` | 2 |
| `dimensionless_diameter` | `CALL RM-DIMENSIONLESS-DIAMETER-U` | 5 |
| `dimensionless_velocity` | `CALL RM-DIMENSIONLESS-VELOCITY-U` | 5 |
| `distorted_drag_coefficient_ishii_zuber` | `CALL RM-DISTORTED-DRAG-COEFFICIENT-ISHII-ZUBER-U` | 1 |
| `engelund_hansen_drag_coefficient` | `CALL RM-ENGELUND-HANSEN-DRAG-COEFFICIENT-U` | 1 |
| `ferguson_church_dimensionless_velocity` | `CALL RM-FERGUSON-CHURCH-DIMENSIONLESS-VELOCITY-U` | 3 |
| `fluidized_bed_pressure_drop` | `CALL RM-FLUIDIZED-BED-PRESSURE-DROP-U` | 5 |
| `francis_wall_factor` | `CALL RM-FRANCIS-WALL-FACTOR-U` | 1 |
| `grace_terminal_velocity` | `CALL RM-GRACE-TERMINAL-VELOCITY-U` | 6 |
| `graf_drag_coefficient` | `CALL RM-GRAF-DRAG-COEFFICIENT-U` | 1 |
| `gravity_yield_number` | `CALL RM-GRAVITY-YIELD-NUMBER-U` | 5 |
| `haberman_sayre_wall_factor` | `CALL RM-HABERMAN-SAYRE-WALL-FACTOR-U` | 1 |
| `wen_yu_voidage_viscous` | `CALL RM-WEN-YU-VOIDAGE-VISCOUS-U` | 1 |

### More functions with an uncertainty entry (part 1)

These 10 functions have the same entry form, in ASCII order of their names: `RM-BUBBLE-DRAG-COEFFICIENT-TOMIYAMA-CLEAN-U`, `RM-BUBBLE-DRAG-COEFFICIENT-TOMIYAMA-CONTAMINATED-U`, `RM-DAVIES-TAYLOR-BUBBLE-VELOCITY-U`, `RM-DI-FELICE-WALL-FACTOR-U`, `RM-DIMENSIONLESS-DIAMETER-U`, `RM-DIMENSIONLESS-VELOCITY-U`, `RM-DISTORTED-DRAG-COEFFICIENT-ISHII-ZUBER-U`, `RM-EOTVOS-NUMBER-U`, `RM-FERGUSON-CHURCH-DIMENSIONLESS-VELOCITY-U` and `RM-FRANCIS-WALL-FACTOR-U`. Example with the Eotvos number (diameter 0.01 m, particle density 1000, fluid density 1, surface tension 0.072, g 9.81):

```cobol
*> plain call: the value only
CALL "rm_fluidparticles_eotvos_number"
    USING BY VALUE WS-V(1) BY VALUE WS-V(2) BY VALUE WS-V(3) BY VALUE WS-V(4) BY VALUE WS-V(5)
          BY REFERENCE WS-PLAIN BY REFERENCE RM-ERROR-DETAIL RETURNING WS-STATUS
*> with an uncertainty: the same value (same bits) and its standard deviation
CALL RM-EOTVOS-NUMBER-U
    USING BY REFERENCE WS-VALS BY REFERENCE WS-DEVS BY VALUE WS-NULL
          BY REFERENCE RM-MEASURED-OUT BY REFERENCE WS-GRADS
          BY REFERENCE RM-ERROR-DETAIL RETURNING WS-STATUS
```

With the standard deviations 0.00001, 1, 0.001, 0.000072 and 0.00981 the value is 13.611375 and `RM-OUT-STD-DEV` is about 0.036. The other 20 functions are in the lists below.

### More functions with an uncertainty entry (part 2)

These 10 functions have the same entry form, in ASCII order of their names: `RM-GRACE-TERMINAL-VELOCITY-U`, `RM-GRAVITY-YIELD-NUMBER-U`, `RM-HABERMAN-SAYRE-WALL-FACTOR-U`, `RM-HADAMARD-RYBCZYNSKI-DRAG-COEFFICIENT-U`, `RM-HADAMARD-RYBCZYNSKI-FACTOR-U`, `RM-HADAMARD-RYBCZYNSKI-TERMINAL-VELOCITY-U`, `RM-HOLZER-SOMMERFELD-DRAG-COEFFICIENT-U`, `RM-MENDELSON-BUBBLE-VELOCITY-U`, `RM-MORTON-NUMBER-U` and `RM-MUNROE-WALL-FACTOR-U`. Example with the Morton number (particle density 3, fluid density 1, viscosity 1, surface tension 1, g 9):

```cobol
*> plain call: the value only
CALL "rm_fluidparticles_morton_number"
    USING BY VALUE WS-V(1) BY VALUE WS-V(2) BY VALUE WS-V(3) BY VALUE WS-V(4) BY VALUE WS-V(5)
          BY REFERENCE WS-PLAIN BY REFERENCE RM-ERROR-DETAIL RETURNING WS-STATUS
*> with an uncertainty: the same value (same bits) and its standard deviation
CALL RM-MORTON-NUMBER-U
    USING BY REFERENCE WS-VALS BY REFERENCE WS-DEVS BY VALUE WS-NULL
          BY REFERENCE RM-MEASURED-OUT BY REFERENCE WS-GRADS
          BY REFERENCE RM-ERROR-DETAIL RETURNING WS-STATUS
```

With the standard deviations 0.003, 0.001, 0.001, 0.001 and 0.009 the value is 18 and `RM-OUT-STD-DEV` is about 0.106. The last 10 functions are in the list below.

### More functions with an uncertainty entry (part 3)

These 10 functions complete the set, in ASCII order of their names: `RM-POWER-LAW-DRAG-COEFFICIENT-AMU-U`, `RM-POWER-LAW-DRAG-COEFFICIENT-KMY-U`, `RM-POWER-LAW-PARTICLE-REYNOLDS-NUMBER-U`, `RM-POWER-LAW-TERMINAL-VELOCITY-AMU-U`, `RM-POWER-LAW-TERMINAL-VELOCITY-KMY-U`, `RM-RANDOM-BED-VOIDAGE-DIXON-U`, `RM-RANDOM-BED-VOIDAGE-JESCHAR-U`, `RM-STOKES-NUMBER-U`, `RM-THONGLIMP-MINIMUM-FLUIDIZATION-REYNOLDS-U` and `RM-TRAN-CONG-DRAG-COEFFICIENT-U`. Now each in-scope double precision function of the C header has an entry. The test `tests/cobol_uncertain_coverage.rs` reads the C header and fails when one has none. Example with the Stokes number (velocity 0.1, diameter 0.001, particle density 2650, viscosity 0.001, length 0.01):

```cobol
*> plain call: the value only
CALL "rm_fluidparticles_stokes_number"
    USING BY VALUE WS-V(1) BY VALUE WS-V(2) BY VALUE WS-V(3) BY VALUE WS-V(4) BY VALUE WS-V(5)
          BY REFERENCE WS-PLAIN BY REFERENCE RM-ERROR-DETAIL RETURNING WS-STATUS
*> with an uncertainty: the same value (same bits) and its standard deviation
CALL RM-STOKES-NUMBER-U
    USING BY REFERENCE WS-VALS BY REFERENCE WS-DEVS BY VALUE WS-NULL
          BY REFERENCE RM-MEASURED-OUT BY REFERENCE WS-GRADS
          BY REFERENCE RM-ERROR-DETAIL RETURNING WS-STATUS
```

With the standard deviations 0.0001, 0.000001, 2.65, 0.000001 and 0.00001 the value is about 1.4722 and `RM-OUT-STD-DEV` is about 0.004164.

## Technical notes

The examples call the C library through the copybooks in `cobol/`.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-fluid-particles/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-fluid-particles/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
