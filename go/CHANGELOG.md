# Changelog

All notable changes to this module are in this file. The form follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

Each release is the git tag `go/v<version>`.

## [0.1.1]

First Go release.

- All 62 public functions of the Rust crate: dimensionless numbers, sphere and shape drag coefficients, terminal velocity, transient settling, hindered settling, wall factors, packed beds, fluidization and drag law dispatch.
- Error types `InvalidInputError`, `OutOfRangeError`, `NoValueError` and `NoConvergenceError` with their sentinels.
