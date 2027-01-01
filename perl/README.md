# Math::RiceMath::FluidParticles

This module calculates the drag of a particle in a fluid. It also calculates the settling
velocity, the fluidization limits, the bed pressure gradient and the wall factors.
It calls the C library of ricemath-fluid-particles through FFI::Platypus.

## Install

Download the prebuilt C archive from
<https://github.com/ricemath/ricemath-fluid-particles/releases>.
Then install the module:

    cpanm Math::RiceMath::FluidParticles

Set `RICEMATH_FLUID_PARTICLES_LIB` to the full path of the C library.
The file is `libricemath_fluid_particles_capi.so` on Linux,
`libricemath_fluid_particles_capi.dylib` on macOS and
`ricemath_fluid_particles_capi.dll` on Windows.

## Example

    use strict;
    use warnings;
    use Math::RiceMath::FluidParticles qw(stokes_drag_coefficient);

    print stokes_drag_coefficient(0.1), "\n";

## More

Read [docs/perl.md](https://github.com/ricemath/ricemath-fluid-particles/blob/HEAD/docs/perl.md).

The licence is MIT OR Apache-2.0.

## Number types

The plain functions use double precision; their `_f32` forms use single precision.
The C functions ending in `_ratio` or `_i64` have no Perl wrapper yet:
the forms of this language come with its own task. This exception applies only
when the C header also declares the plain function.
