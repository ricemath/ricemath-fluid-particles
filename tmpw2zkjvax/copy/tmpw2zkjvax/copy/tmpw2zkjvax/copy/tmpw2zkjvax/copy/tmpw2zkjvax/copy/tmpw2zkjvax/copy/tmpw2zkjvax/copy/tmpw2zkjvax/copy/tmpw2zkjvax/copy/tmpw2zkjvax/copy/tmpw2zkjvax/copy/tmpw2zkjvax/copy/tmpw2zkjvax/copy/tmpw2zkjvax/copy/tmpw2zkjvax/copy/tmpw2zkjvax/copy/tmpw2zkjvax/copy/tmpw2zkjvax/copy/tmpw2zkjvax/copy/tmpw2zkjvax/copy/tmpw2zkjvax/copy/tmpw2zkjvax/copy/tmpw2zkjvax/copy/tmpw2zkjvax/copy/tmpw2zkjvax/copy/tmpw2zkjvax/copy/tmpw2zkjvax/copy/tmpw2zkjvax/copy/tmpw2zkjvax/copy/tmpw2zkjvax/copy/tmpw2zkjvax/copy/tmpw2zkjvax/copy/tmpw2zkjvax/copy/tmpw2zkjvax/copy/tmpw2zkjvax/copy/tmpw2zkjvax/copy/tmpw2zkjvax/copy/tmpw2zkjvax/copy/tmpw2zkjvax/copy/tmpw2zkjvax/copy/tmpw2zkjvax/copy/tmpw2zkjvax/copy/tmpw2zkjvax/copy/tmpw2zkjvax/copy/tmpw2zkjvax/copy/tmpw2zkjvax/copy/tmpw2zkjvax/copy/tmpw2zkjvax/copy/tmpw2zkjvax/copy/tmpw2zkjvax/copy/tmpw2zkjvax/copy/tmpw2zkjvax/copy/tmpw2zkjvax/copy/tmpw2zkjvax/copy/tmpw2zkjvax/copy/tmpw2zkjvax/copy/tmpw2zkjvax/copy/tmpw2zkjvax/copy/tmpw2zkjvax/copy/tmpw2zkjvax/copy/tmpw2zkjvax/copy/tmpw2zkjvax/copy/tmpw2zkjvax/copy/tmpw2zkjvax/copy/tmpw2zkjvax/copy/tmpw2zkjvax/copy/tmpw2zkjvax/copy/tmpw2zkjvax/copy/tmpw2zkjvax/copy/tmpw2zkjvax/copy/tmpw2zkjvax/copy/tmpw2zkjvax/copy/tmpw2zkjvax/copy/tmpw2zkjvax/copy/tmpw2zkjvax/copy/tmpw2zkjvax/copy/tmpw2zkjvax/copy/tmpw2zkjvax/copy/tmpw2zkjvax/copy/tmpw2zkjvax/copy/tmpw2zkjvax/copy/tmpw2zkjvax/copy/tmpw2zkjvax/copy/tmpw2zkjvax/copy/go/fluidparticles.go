// Package fluidparticles provides particle drag, settling, packed-bed and
// fluidization calculations. It ports this repository's Rust crate
// ricemath-fluid-particles. Inputs in each call use one consistent set of units
// (for example SI: m, m/s, kg/m^3, Pa s, m/s^2, s, Pa/m). Reynolds and Archimedes
// numbers, drag coefficients, voidage, sphericity and exponents are dimensionless.
package fluidparticles

// Version is the library version, shared with the Rust crate.
const Version = "0.1.0"

// Float permits the two supported floating-point types and their named types.
type Float interface{ ~float32 | ~float64 }
