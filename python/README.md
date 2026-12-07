# pyrmfluidparticles

Python package over the C library of ricemath-fluid-particles: particle Reynolds and
Archimedes numbers, sphere and shape drag laws, terminal and hindered settling, packed-bed
pressure gradients and minimum fluidization. Every function has an f64 and an `_f32` form.

```sh
pip install pyrmfluidparticles
```

```python
import pyrmfluidparticles as fp
```

The wheel holds the C library in `pyrmfluidparticles/_lib/`. Set
`RICEMATH_FLUID_PARTICLES_LIB=<path>` to load another build of the library.

Licence: MIT OR Apache-2.0.
