# pyrmathfluidparticles wheels

## Platforms

The workflow [`wheels.yml`](../.github/workflows/wheels.yml) builds these wheels:

| Operating system | CPU | Wheel platform tag | Python and ABI tag |
|---|---|---|---|
| Linux | x86_64 | `manylinux_2_28_x86_64` | `cp311-abi3` |
| Linux | aarch64 | `manylinux_2_28_aarch64` | `cp311-abi3` |
| macOS | x86_64 | `macosx_11_0_x86_64` | `cp311-abi3` |
| macOS | arm64 | `macosx_11_0_arm64` | `cp311-abi3` |
| Windows | x86_64 | `win_amd64` | `cp311-abi3` |

The Linux wheels need glibc 2.28 or later.
The macOS wheels need macOS 11.0 or later.
The workflow builds no `musllinux` wheel.

## Contents of a wheel

- The compiled pyo3 module `pyrmathfluidparticles._native_pyo3`.
- The C library of the Rust core, in `pyrmathfluidparticles/_lib/`.
- The `ctypes` layer, which is a set of Python files that call the C library.
- The type stub `__init__.pyi` and the marker file `py.typed`.

## Runtime dependencies

A wheel has no runtime dependency.

## Source distribution

The workflow builds wheels only. It builds no source distribution.
See [Build from source](python-install.md#build-from-source).

## How the wheels are built

The workflow starts on a tag `v*`, or when a person starts it by hand.
It builds each wheel with maturin.
It installs each wheel in a new virtual environment and replays the test fixtures.
Then it keeps the wheel as a workflow artifact.
The workflow has no step that uploads to PyPI.
