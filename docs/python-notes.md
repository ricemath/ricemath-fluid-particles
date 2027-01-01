# pyrmathfluidparticles: notes for Python users

## Number types

A name looks at the types of its values. All `float`: the plain form, and the result is a `float`.
Only `int` or `Fraction`: the ratio form. A formula with exact arithmetic gives a `Fraction`; the
other functions round each input once to `float` and give a `float`. A `float` beside an `int` or a
`Fraction`: the plain form, and an `int` above 2**53 is an error. All `numpy.float32`: the f32 form.
A `bool` is refused. See the section `Number types` of the package page.

```python
from fractions import Fraction

import pyrmathfluidparticles as fp

assert fp.stokes_drag_coefficient(Fraction(1, 2)) == 48.0
assert type(fp.stokes_drag_coefficient(Fraction(1, 2))) is Fraction
assert type(fp.stokes_drag_coefficient(0.5)) is float
```

## Single precision

A name without a suffix calculates in f64.
A name with the suffix `_f32` rounds the inputs to f32 and calculates in f32.
The result is a Python `float` that holds the f32 value.

```python
import pyrmathfluidparticles as fp

print(fp.archimedes_number(1e-4, 2650.0, 1000.0, 1e-3, 9.81))
print(fp.archimedes_number_f32(1e-4, 2650.0, 1000.0, 1e-3, 9.81))
```

## One value for each argument

Each numeric argument is one number.
A function does not accept a list, a tuple, an `array.array` or a `memoryview`.
Use a loop or a list comprehension for many values.

```python
import pyrmathfluidparticles as fp

coefficients = [fp.stokes_drag_coefficient(re) for re in (0.1, 0.5)]
```

## NaN and infinity

A NaN or infinite input that a function uses raises `InvalidInputError`.
A drag callback that returns NaN or infinity raises `NoValueError`.

```python
import math

import pyrmathfluidparticles as fp

for value in (math.nan, math.inf):
    try:
        fp.stokes_drag_coefficient(value)
    except fp.InvalidInputError as error:
        print(error.name, error.reason)
    else:
        raise AssertionError(value)
```

## Exceptions

Each native error is a subclass of `FluidParticlesError`.

| Python class | Second base class | Rust error | C status kind |
|---|---|---|---|
| `InvalidInputError` | `ValueError` | `Error::InvalidInput` | 1 |
| `OutOfRangeError` | `ValueError` | `Error::OutOfRange` | 2 |
| `NoValueError` | `ArithmeticError` | `Error::NoValue` | 3 |
| `NoConvergenceError` | `ArithmeticError` | `Error::NoConvergence` | 4 |

An exception has the attributes `status`, `kind`, `status_name`, `position`, `name` and `reason`.
The `kind` is the low byte of the C `status`.
The `position` is the zero-based position of the argument in the C function, or -1.

```python
import pyrmathfluidparticles as fp

try:
    fp.stokes_drag_coefficient(2.0)
except ValueError as error:
    assert isinstance(error, fp.OutOfRangeError)
    assert (error.status, error.kind, error.position, error.name) == (258, 2, 0, "re")
```

## Keyword arguments and defaults

You can give each argument by position or by name.
The calculation functions have no default values.
Only `sphericity` in `drag_law` and `drag_law_f32` has a default, which is NaN.
`drag_coefficient` and `settling_velocity` always need `sphericity`, but sphere laws ignore it.

```python
import math

import pyrmathfluidparticles as fp

cd = fp.drag_coefficient(law=fp.DragLaw.STOKES, sphericity=math.nan, re=0.5)
assert cd == fp.drag_law(fp.DragLaw.STOKES)(0.5)
```

## Drag callbacks

`terminal_velocity` and `terminal_reynolds_number` accept a Python function `drag(re)`.
If your function raises an exception, the call raises that same exception.
The library error is its `__cause__`.

```python
import pyrmathfluidparticles as fp


def broken(re):
    raise KeyError("no data")


try:
    fp.terminal_reynolds_number(broken, 10.0, 1000.0)
except KeyError as error:
    assert isinstance(error.__cause__, fp.FluidParticlesError)
else:
    raise AssertionError("no exception")
```

## Threads and the GIL

The compiled module releases the GIL while it calculates.
It keeps the GIL in `terminal_velocity` and `terminal_reynolds_number`, which run your Python code.
The `ctypes` layer releases the GIL during each C call.
Protect the data that your callbacks share between threads.

## The layer in use

The package imports the compiled pyo3 module first.
It uses the `ctypes` layer only if that import fails.
Both layers give the same names, signatures and exception classes.

```python
import pyrmathfluidparticles as fp

print(fp.DragLaw.__module__)
```

The output is `pyrmathfluidparticles._native_pyo3` for the compiled module.
It is `pyrmathfluidparticles._laws` for the `ctypes` layer.

## Differences from the Rust API

- Rust functions are generic over `f32` and `f64`. Python has two names, with and without `_f32`.
- Rust functions return a `Result`. Python functions return a `float` or raise an exception.
- A Rust `DragLaw` shape variant holds its `sphericity`. In Python, `sphericity` is a separate argument.
- The Python `DragLaw` is an `IntEnum`, so a function also accepts its integer code.
- A Python terminal function takes the drag callback first. The Rust function takes it last.
- The units do not differ. Use one consistent set of units in each call.

## Version and type hints

`fp.__version__` is the version string of the library.
The package has type stubs and a `py.typed` file for type checkers.

## Source package and free-threaded wheels

The source package comes from `maturin sdist` and holds the Rust sources, the lock files and both licence files, but no built C library; the pyo3 module links the `capi/` crate and keeps every C function (`python/pyo3/src/keep.rs`, made by `tools/gen_keep.py`), and the ctypes layer loads them from the module file as its last step.
The free-threaded wheels for Python 3.14t use `--no-default-features --features free-threaded`, which drops abi3 and declares the module with `gil_used = false`.
The workflow `wheels.yml` builds both as `extra-` artifacts, so the `publish` job does not take them, and `tools/python/sdist_install_check.sh` installs the source package with no C library and replays the fixtures.

