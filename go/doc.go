// Package fluidparticles calculates particle drag, settling, packed-bed and
// fluidization quantities. It is a port of the Rust crate
// ricemath-fluid-particles of the same repository.
//
// The package is pure Go. It uses the standard library only. It needs no cgo
// and no other module.
//
// Each call uses one consistent set of units, for example SI: m, m/s, kg/m^3,
// Pa s, m/s^2, s and Pa/m. Reynolds and Archimedes numbers, drag coefficients,
// voidage, sphericity and exponents have no unit.
//
// # Types
//
// [Float] is the type set ~float32 | ~float64. Each numerical function is
// generic over [Float]. Go infers the type from the arguments, or you can give
// it, as in StokesDragCoefficient[float32]. [DragLaw] holds a selected
// correlation and its shape parameters.
//
// # Errors
//
// Each numerical function returns the result and an error. Check the error
// before you use the result. Use [errors.Is] with [ErrInvalidInput],
// [ErrOutOfRange], [ErrNoValue] and [ErrNoConvergence]. Use [errors.As] to get
// [InvalidInputError], [OutOfRangeError], [NoValueError] or
// [NoConvergenceError]. No function stores an error state.
//
// # Examples
//
// The examples in example_test.go are checked by go test. They show a normal
// call and the handling of an error.
package fluidparticles
