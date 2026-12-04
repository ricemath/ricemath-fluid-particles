package fluidparticles

import "errors"

// Error sentinels classify failures through errors.Is.
var (
	ErrInvalidInput  = errors.New("invalid input")
	ErrOutOfRange    = errors.New("out of range")
	ErrNoValue       = errors.New("no value")
	ErrNoConvergence = errors.New("no convergence")
)

// InvalidInputError identifies an input outside its physical domain.
type InvalidInputError struct{ Name, Reason string }

func (e *InvalidInputError) Error() string { return "invalid input " + e.Name + ": " + e.Reason }

// Is reports whether target is ErrInvalidInput.
func (e *InvalidInputError) Is(target error) bool { return target == ErrInvalidInput }

// OutOfRangeError identifies an input outside a correlation's stated range.
type OutOfRangeError struct{ Name, Reason string }

func (e *OutOfRangeError) Error() string { return "out of range " + e.Name + ": " + e.Reason }

// Is reports whether target is ErrOutOfRange.
func (e *OutOfRangeError) Is(target error) bool { return target == ErrOutOfRange }

// NoValueError explains why a quantity has no finite value.
type NoValueError struct{ Reason string }

func (e *NoValueError) Error() string { return "no value: " + e.Reason }

// Is reports whether target is ErrNoValue.
func (e *NoValueError) Is(target error) bool { return target == ErrNoValue }

// NoConvergenceError identifies an inverse solver that exceeded its step limit.
type NoConvergenceError struct{ Reason string }

func (e *NoConvergenceError) Error() string { return "no convergence: " + e.Reason }

// Is reports whether target is ErrNoConvergence.
func (e *NoConvergenceError) Is(target error) bool { return target == ErrNoConvergence }
