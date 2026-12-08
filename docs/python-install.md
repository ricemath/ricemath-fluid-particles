# Install pyrmathfluidparticles

```sh
pip install pyrmathfluidparticles
```

## Python versions

The package needs CPython 3.11 or later.
Each wheel has the tag `cp311-abi3`.
Thus one wheel for each platform serves CPython 3.11 and later versions.
The [wheel notes](python-wheels.md) list the platforms.

## Virtual environment

On Linux and macOS, run these commands:

```sh
python3 -m venv .venv
. .venv/bin/activate
pip install pyrmathfluidparticles
```

On Windows, run these commands in PowerShell:

```powershell
py -m venv .venv
.venv\Scripts\Activate.ps1
pip install pyrmathfluidparticles
```

## Check the installation

Run this Python code.
It calculates the settling velocity of a sand grain in water, in SI units.

```python
import pyrmathfluidparticles as fp

velocity = fp.settling_velocity(
    fp.DragLaw.SCHILLER_NAUMANN, 1.0, 1e-4, 2650.0, 1000.0, 1e-3, 9.81
)
print(f"Settling velocity: {velocity:.6g} m/s")
```

The output is `Settling velocity: 0.00796964 m/s`.

## Build from source

Do this when no wheel matches your platform.
No source distribution is built.
Build from a checkout of the [repository](https://github.com/ricemath/ricemath-fluid-particles).

You need these tools:

- Rust from the `stable` channel, version 1.85 or later.
- Cargo.
- maturin, version 1.5 or later and earlier than 2.
- CPython 3.11 or later.

Run these commands in the root of the checkout.

```sh
cargo build --release -p ricemath-fluid-particles-capi
mkdir -p python/pyrmathfluidparticles/_lib
cp target/release/libricemath_fluid_particles_capi.so python/pyrmathfluidparticles/_lib/
maturin build --release --offline -m python/pyo3/Cargo.toml --out target/wheels
```

The `cp` command shows the Linux library name.
On macOS, copy `libricemath_fluid_particles_capi.dylib`.
On Windows, copy `ricemath_fluid_particles_capi.dll`.

The repository gate uses this `maturin` command.
Remove `--offline` if Cargo must download crates.
Then run `pip install` on the wheel file in `target/wheels`.

## Use a library that you built

The package normally uses its compiled module.
If that module cannot be imported, the package loads the C library through `ctypes`.
In that case, `RICEMATH_FLUID_PARTICLES_LIB` selects the library file.
Set this environment variable before you import the package.

```sh
export RICEMATH_FLUID_PARTICLES_LIB="$PWD/target/release/libricemath_fluid_particles_capi.so"
```

If the variable is not set, the loader first looks in `_lib/` inside the package.
Then it looks in `target/release/` of a checkout.
If the variable is set, the loader tries only that file.

If no library loads, the import raises `LibraryNotFoundError`, which is an `OSError`.
The message starts with `RICEMATH_FLUID_PARTICLES_LIB=`.
It names the wheel path, the fallback path and each load error.

## Uninstall

```sh
pip uninstall pyrmathfluidparticles
```
