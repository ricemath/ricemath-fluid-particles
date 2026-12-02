// Package fluidparticlescgo provides Rust results through the C static library.
// The pure Go package fluidparticles is the default and requires no C toolchain.
// This optional package needs cgo, a C compiler, and a prior release build of
// ricemath-fluid-particles-capi in target/release. It covers both float64 and
// float32 (F32 suffix), using fluidparticles.DragLaw and its four error types.
// Only the ten original sphere laws, Haider-Levenspiel shape and Ganser are
// available through C; other Go law kinds return InvalidInputError on law.
// Callback signatures match pure Go; errors propagate and panics are re-raised
// after returning from C. Callbacks execute synchronously on the calling thread.
// No C memory ownership is transferred. Each call has independent error storage.
// With cgo disabled only this documentation file is built.
//
// These functions remain available only in pure Go:
// AlmedeijDragCoefficient
// BabuMinimumFluidizationReynolds
// BedHeightAtVoidage
// CeylanDragCoefficient
// DiFeliceWallFactor
// DimensionlessDiameter
// DimensionlessVelocity
// EngelundHansenDragCoefficient
// FergusonChurchDimensionlessVelocity
// FluidizedBedPressureDrop
// FrancisWallFactor
// GrafDragCoefficient
// HabermanSayreWallFactor
// HadamardRybczynskiDragCoefficient
// HadamardRybczynskiFactor
// HadamardRybczynskiTerminalVelocity
// HolzerSommerfeldDragCoefficient
// MikhailovFreireDragCoefficient
// MunroeWallFactor
// RichardsonMinimumFluidizationReynolds
// SaxenaVogelMinimumFluidizationReynolds
// StokesNumber
// ThonglimpMinimumFluidizationReynolds
// TranCongDragCoefficient
// WenYuVoidageInertial
// WenYuVoidageViscous
// abs
// checkBedInputs
// checkDomain
// checkFinite
// checkNonNegative
// checkOpenUnit
// checkOrderedInputs
// checkPositive
// checkReynolds
// checkShape
// checkShapeFactor
// checkSphericity
// checkWallRatio
// checkedDrag
// choose
// epsilon
// exp
// expM1
// fluidizationFit
// fmax
// fmin
// fromF64
// is32
// isFinite
// isNaN
// ln
// log10
// powf
// scaledNumber
// sqrt
// terminalBisect
// terminalLowerBracket
// value
package fluidparticlescgo
