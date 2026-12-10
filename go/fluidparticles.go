package fluidparticles

// Version is the library version, shared with the Rust crate.
const Version = "0.1.1"

// Float permits the two supported floating-point types and their named types.
type Float interface{ ~float32 | ~float64 }
