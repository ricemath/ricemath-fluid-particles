package fluidparticles

import "math"

// U and Propagate forms of the bed, bubble and wall-factor functions; the cores are in uncertain_bed.go.

// BabuMinimumFluidizationReynoldsU returns the first-order uncertainty of BabuMinimumFluidizationReynolds; one Measured per input in plain argument order.
func BabuMinimumFluidizationReynoldsU[T Float](ar Measured[T]) (Uncertain[T], error) {
	return measuredU(func() (T, error) { return BabuMinimumFluidizationReynolds(ar.Value) },
		[]Measured[T]{ar}, babuMinimumFluidizationReynoldsNames, babuMinimumFluidizationReynoldsRanges, babuCore)
}

// BabuMinimumFluidizationReynoldsPropagate returns the output and the full gradient; a nil correlation means identity.
func BabuMinimumFluidizationReynoldsPropagate[T Float](values, stdDev []T, correlation [][]T) (Propagated[T], error) {
	if len(values) != 1 {
		return Propagated[T]{}, &InvalidInputError{"propagate", "slices must have the same length"}
	}
	return runDual(func() (T, error) { return BabuMinimumFluidizationReynolds(values[0]) },
		values, stdDev, correlation, true, babuMinimumFluidizationReynoldsNames, babuMinimumFluidizationReynoldsRanges, babuCore)
}

var (
	babuMinimumFluidizationReynoldsNames  = []string{"ar"}
	babuMinimumFluidizationReynoldsRanges = [][2]float64{{0.0, math.Inf(1)}}
)

// BedHeightAtVoidageU returns the first-order uncertainty of BedHeightAtVoidage; one Measured per input in plain argument order.
func BedHeightAtVoidageU[T Float](height0, voidage0, voidage Measured[T]) (Uncertain[T], error) {
	return measuredU(func() (T, error) { return BedHeightAtVoidage(height0.Value, voidage0.Value, voidage.Value) },
		[]Measured[T]{height0, voidage0, voidage}, bedHeightAtVoidageNames, bedHeightAtVoidageRanges, bedHeightCore)
}

// BedHeightAtVoidagePropagate returns the output and the full gradient; a nil correlation means identity.
func BedHeightAtVoidagePropagate[T Float](values, stdDev []T, correlation [][]T) (Propagated[T], error) {
	if len(values) != 3 {
		return Propagated[T]{}, &InvalidInputError{"propagate", "slices must have the same length"}
	}
	return runDual(func() (T, error) { return BedHeightAtVoidage(values[0], values[1], values[2]) },
		values, stdDev, correlation, true, bedHeightAtVoidageNames, bedHeightAtVoidageRanges, bedHeightCore)
}

var (
	bedHeightAtVoidageNames  = []string{"height0", "voidage0", "voidage"}
	bedHeightAtVoidageRanges = [][2]float64{{0.0, math.Inf(1)}, {0.0, 1.0}, {0.0, 1.0}}
)

// BubbleDragCoefficientTomiyamaCleanU returns the first-order uncertainty of BubbleDragCoefficientTomiyamaClean; one Measured per input in plain argument order.
func BubbleDragCoefficientTomiyamaCleanU[T Float](re, eotvos Measured[T]) (Uncertain[T], error) {
	return measuredU(func() (T, error) { return BubbleDragCoefficientTomiyamaClean(re.Value, eotvos.Value) },
		[]Measured[T]{re, eotvos}, bubbleDragCoefficientTomiyamaCleanNames, bubbleDragCoefficientTomiyamaCleanRanges, tomiyamaCleanCore)
}

// BubbleDragCoefficientTomiyamaCleanPropagate returns the output and the full gradient; a nil correlation means identity.
func BubbleDragCoefficientTomiyamaCleanPropagate[T Float](values, stdDev []T, correlation [][]T) (Propagated[T], error) {
	if len(values) != 2 {
		return Propagated[T]{}, &InvalidInputError{"propagate", "slices must have the same length"}
	}
	return runDual(func() (T, error) { return BubbleDragCoefficientTomiyamaClean(values[0], values[1]) },
		values, stdDev, correlation, true, bubbleDragCoefficientTomiyamaCleanNames, bubbleDragCoefficientTomiyamaCleanRanges, tomiyamaCleanCore)
}

var (
	bubbleDragCoefficientTomiyamaCleanNames  = []string{"re", "eotvos"}
	bubbleDragCoefficientTomiyamaCleanRanges = [][2]float64{{0.0, math.Inf(1)}, {0.0, math.Inf(1)}}
)

// BubbleDragCoefficientTomiyamaContaminatedU returns the first-order uncertainty of BubbleDragCoefficientTomiyamaContaminated; one Measured per input in plain argument order.
func BubbleDragCoefficientTomiyamaContaminatedU[T Float](re, eotvos Measured[T]) (Uncertain[T], error) {
	return measuredU(func() (T, error) { return BubbleDragCoefficientTomiyamaContaminated(re.Value, eotvos.Value) },
		[]Measured[T]{re, eotvos}, bubbleDragCoefficientTomiyamaContaminatedNames, bubbleDragCoefficientTomiyamaContaminatedRanges, tomiyamaContaminatedCore)
}

// BubbleDragCoefficientTomiyamaContaminatedPropagate returns the output and the full gradient; a nil correlation means identity.
func BubbleDragCoefficientTomiyamaContaminatedPropagate[T Float](values, stdDev []T, correlation [][]T) (Propagated[T], error) {
	if len(values) != 2 {
		return Propagated[T]{}, &InvalidInputError{"propagate", "slices must have the same length"}
	}
	return runDual(func() (T, error) { return BubbleDragCoefficientTomiyamaContaminated(values[0], values[1]) },
		values, stdDev, correlation, true, bubbleDragCoefficientTomiyamaContaminatedNames, bubbleDragCoefficientTomiyamaContaminatedRanges, tomiyamaContaminatedCore)
}

var (
	bubbleDragCoefficientTomiyamaContaminatedNames  = []string{"re", "eotvos"}
	bubbleDragCoefficientTomiyamaContaminatedRanges = [][2]float64{{0.0, math.Inf(1)}, {0.0, math.Inf(1)}}
)

// ChitesterMinimumFluidizationReynoldsU returns the first-order uncertainty of ChitesterMinimumFluidizationReynolds; one Measured per input in plain argument order.
func ChitesterMinimumFluidizationReynoldsU[T Float](ar Measured[T]) (Uncertain[T], error) {
	return measuredU(func() (T, error) { return ChitesterMinimumFluidizationReynolds(ar.Value) },
		[]Measured[T]{ar}, chitesterMinimumFluidizationReynoldsNames, chitesterMinimumFluidizationReynoldsRanges, chitesterCore)
}

// ChitesterMinimumFluidizationReynoldsPropagate returns the output and the full gradient; a nil correlation means identity.
func ChitesterMinimumFluidizationReynoldsPropagate[T Float](values, stdDev []T, correlation [][]T) (Propagated[T], error) {
	if len(values) != 1 {
		return Propagated[T]{}, &InvalidInputError{"propagate", "slices must have the same length"}
	}
	return runDual(func() (T, error) { return ChitesterMinimumFluidizationReynolds(values[0]) },
		values, stdDev, correlation, true, chitesterMinimumFluidizationReynoldsNames, chitesterMinimumFluidizationReynoldsRanges, chitesterCore)
}

var (
	chitesterMinimumFluidizationReynoldsNames  = []string{"ar"}
	chitesterMinimumFluidizationReynoldsRanges = [][2]float64{{0.0, math.Inf(1)}}
)

// DaviesTaylorBubbleVelocityU returns the first-order uncertainty of DaviesTaylorBubbleVelocity; one Measured per input in plain argument order.
func DaviesTaylorBubbleVelocityU[T Float](curvatureRadius, g Measured[T]) (Uncertain[T], error) {
	return measuredU(func() (T, error) { return DaviesTaylorBubbleVelocity(curvatureRadius.Value, g.Value) },
		[]Measured[T]{curvatureRadius, g}, daviesTaylorBubbleVelocityNames, daviesTaylorBubbleVelocityRanges, daviesTaylorCore)
}

// DaviesTaylorBubbleVelocityPropagate returns the output and the full gradient; a nil correlation means identity.
func DaviesTaylorBubbleVelocityPropagate[T Float](values, stdDev []T, correlation [][]T) (Propagated[T], error) {
	if len(values) != 2 {
		return Propagated[T]{}, &InvalidInputError{"propagate", "slices must have the same length"}
	}
	return runDual(func() (T, error) { return DaviesTaylorBubbleVelocity(values[0], values[1]) },
		values, stdDev, correlation, true, daviesTaylorBubbleVelocityNames, daviesTaylorBubbleVelocityRanges, daviesTaylorCore)
}

var (
	daviesTaylorBubbleVelocityNames  = []string{"curvature_radius", "g"}
	daviesTaylorBubbleVelocityRanges = [][2]float64{{0.0, math.Inf(1)}, {0.0, math.Inf(1)}}
)

// DiFeliceWallFactorU returns the first-order uncertainty of DiFeliceWallFactor; one Measured per input in plain argument order.
func DiFeliceWallFactorU[T Float](re, wallRatio Measured[T]) (Uncertain[T], error) {
	return measuredU(func() (T, error) { return DiFeliceWallFactor(re.Value, wallRatio.Value) },
		[]Measured[T]{re, wallRatio}, diFeliceWallFactorNames, diFeliceWallFactorRanges, diFeliceCore)
}

// DiFeliceWallFactorPropagate returns the output and the full gradient; a nil correlation means identity.
func DiFeliceWallFactorPropagate[T Float](values, stdDev []T, correlation [][]T) (Propagated[T], error) {
	if len(values) != 2 {
		return Propagated[T]{}, &InvalidInputError{"propagate", "slices must have the same length"}
	}
	return runDual(func() (T, error) { return DiFeliceWallFactor(values[0], values[1]) },
		values, stdDev, correlation, true, diFeliceWallFactorNames, diFeliceWallFactorRanges, diFeliceCore)
}

var (
	diFeliceWallFactorNames  = []string{"re", "wall_ratio"}
	diFeliceWallFactorRanges = [][2]float64{{0.0, math.Inf(1)}, {0.0, 1.0}}
)

// DistortedDragCoefficientIshiiZuberU returns the first-order uncertainty of DistortedDragCoefficientIshiiZuber; one Measured per input in plain argument order.
func DistortedDragCoefficientIshiiZuberU[T Float](eotvos Measured[T]) (Uncertain[T], error) {
	return measuredU(func() (T, error) { return DistortedDragCoefficientIshiiZuber(eotvos.Value) },
		[]Measured[T]{eotvos}, distortedDragCoefficientIshiiZuberNames, distortedDragCoefficientIshiiZuberRanges, ishiiZuberCore)
}

// DistortedDragCoefficientIshiiZuberPropagate returns the output and the full gradient; a nil correlation means identity.
func DistortedDragCoefficientIshiiZuberPropagate[T Float](values, stdDev []T, correlation [][]T) (Propagated[T], error) {
	if len(values) != 1 {
		return Propagated[T]{}, &InvalidInputError{"propagate", "slices must have the same length"}
	}
	return runDual(func() (T, error) { return DistortedDragCoefficientIshiiZuber(values[0]) },
		values, stdDev, correlation, true, distortedDragCoefficientIshiiZuberNames, distortedDragCoefficientIshiiZuberRanges, ishiiZuberCore)
}

var (
	distortedDragCoefficientIshiiZuberNames  = []string{"eotvos"}
	distortedDragCoefficientIshiiZuberRanges = [][2]float64{{0.0, math.Inf(1)}}
)

// EotvosNumberU returns the first-order uncertainty of EotvosNumber; one Measured per input in plain argument order.
func EotvosNumberU[T Float](diameter, rhoParticle, rhoFluid, surfaceTension, g Measured[T]) (Uncertain[T], error) {
	return measuredU(func() (T, error) {
		return EotvosNumber(diameter.Value, rhoParticle.Value, rhoFluid.Value, surfaceTension.Value, g.Value)
	},
		[]Measured[T]{diameter, rhoParticle, rhoFluid, surfaceTension, g}, eotvosNumberNames, eotvosNumberRanges, eotvosCore)
}

// EotvosNumberPropagate returns the output and the full gradient; a nil correlation means identity.
func EotvosNumberPropagate[T Float](values, stdDev []T, correlation [][]T) (Propagated[T], error) {
	if len(values) != 5 {
		return Propagated[T]{}, &InvalidInputError{"propagate", "slices must have the same length"}
	}
	return runDual(func() (T, error) { return EotvosNumber(values[0], values[1], values[2], values[3], values[4]) },
		values, stdDev, correlation, true, eotvosNumberNames, eotvosNumberRanges, eotvosCore)
}

var (
	eotvosNumberNames  = []string{"diameter", "rho_particle", "rho_fluid", "surface_tension", "g"}
	eotvosNumberRanges = [][2]float64{{0.0, math.Inf(1)}, {0.0, math.Inf(1)}, {0.0, math.Inf(1)}, {0.0, math.Inf(1)}, {0.0, math.Inf(1)}}
)

// ErgunMinimumFluidizationReynoldsU returns the first-order uncertainty of ErgunMinimumFluidizationReynolds; one Measured per input in plain argument order.
func ErgunMinimumFluidizationReynoldsU[T Float](ar, voidage, sphericity Measured[T]) (Uncertain[T], error) {
	return measuredU(func() (T, error) { return ErgunMinimumFluidizationReynolds(ar.Value, voidage.Value, sphericity.Value) },
		[]Measured[T]{ar, voidage, sphericity}, ergunMinimumFluidizationReynoldsNames, ergunMinimumFluidizationReynoldsRanges, ergunMinReCore)
}

// ErgunMinimumFluidizationReynoldsPropagate returns the output and the full gradient; a nil correlation means identity.
func ErgunMinimumFluidizationReynoldsPropagate[T Float](values, stdDev []T, correlation [][]T) (Propagated[T], error) {
	if len(values) != 3 {
		return Propagated[T]{}, &InvalidInputError{"propagate", "slices must have the same length"}
	}
	return runDual(func() (T, error) { return ErgunMinimumFluidizationReynolds(values[0], values[1], values[2]) },
		values, stdDev, correlation, true, ergunMinimumFluidizationReynoldsNames, ergunMinimumFluidizationReynoldsRanges, ergunMinReCore)
}

var (
	ergunMinimumFluidizationReynoldsNames  = []string{"ar", "voidage", "sphericity"}
	ergunMinimumFluidizationReynoldsRanges = [][2]float64{{0.0, math.Inf(1)}, {0.0, 1.0}, {0.0, 1.0}}
)

// ErgunPressureGradientU returns the first-order uncertainty of ErgunPressureGradient; one Measured per input in plain argument order.
func ErgunPressureGradientU[T Float](diameter, voidage, velocity, rhoFluid, mu Measured[T]) (Uncertain[T], error) {
	return measuredU(func() (T, error) {
		return ErgunPressureGradient(diameter.Value, voidage.Value, velocity.Value, rhoFluid.Value, mu.Value)
	},
		[]Measured[T]{diameter, voidage, velocity, rhoFluid, mu}, ergunPressureGradientNames, ergunPressureGradientRanges, ergunGradientCore)
}

// ErgunPressureGradientPropagate returns the output and the full gradient; a nil correlation means identity.
func ErgunPressureGradientPropagate[T Float](values, stdDev []T, correlation [][]T) (Propagated[T], error) {
	if len(values) != 5 {
		return Propagated[T]{}, &InvalidInputError{"propagate", "slices must have the same length"}
	}
	return runDual(func() (T, error) { return ErgunPressureGradient(values[0], values[1], values[2], values[3], values[4]) },
		values, stdDev, correlation, true, ergunPressureGradientNames, ergunPressureGradientRanges, ergunGradientCore)
}

var (
	ergunPressureGradientNames  = []string{"diameter", "voidage", "velocity", "rho_fluid", "mu"}
	ergunPressureGradientRanges = [][2]float64{{0.0, math.Inf(1)}, {0.0, 1.0}, {0.0, math.Inf(1)}, {0.0, math.Inf(1)}, {0.0, math.Inf(1)}}
)

// ErgunSuperficialVelocityU returns the first-order uncertainty of ErgunSuperficialVelocity; one Measured per input in plain argument order.
func ErgunSuperficialVelocityU[T Float](diameter, voidage, gradient, rhoFluid, mu Measured[T]) (Uncertain[T], error) {
	return measuredU(func() (T, error) {
		return ErgunSuperficialVelocity(diameter.Value, voidage.Value, gradient.Value, rhoFluid.Value, mu.Value)
	},
		[]Measured[T]{diameter, voidage, gradient, rhoFluid, mu}, ergunSuperficialVelocityNames, ergunSuperficialVelocityRanges, ergunVelocityCore)
}

// ErgunSuperficialVelocityPropagate returns the output and the full gradient; a nil correlation means identity.
func ErgunSuperficialVelocityPropagate[T Float](values, stdDev []T, correlation [][]T) (Propagated[T], error) {
	if len(values) != 5 {
		return Propagated[T]{}, &InvalidInputError{"propagate", "slices must have the same length"}
	}
	return runDual(func() (T, error) {
		return ErgunSuperficialVelocity(values[0], values[1], values[2], values[3], values[4])
	},
		values, stdDev, correlation, true, ergunSuperficialVelocityNames, ergunSuperficialVelocityRanges, ergunVelocityCore)
}

var (
	ergunSuperficialVelocityNames  = []string{"diameter", "voidage", "gradient", "rho_fluid", "mu"}
	ergunSuperficialVelocityRanges = [][2]float64{{0.0, math.Inf(1)}, {0.0, 1.0}, {0.0, math.Inf(1)}, {0.0, math.Inf(1)}, {0.0, math.Inf(1)}}
)

// ExpandedBedVoidageU returns the first-order uncertainty of ExpandedBedVoidage; one Measured per input in plain argument order.
func ExpandedBedVoidageU[T Float](velocity, vTerminal, n Measured[T]) (Uncertain[T], error) {
	return measuredU(func() (T, error) { return ExpandedBedVoidage(velocity.Value, vTerminal.Value, n.Value) },
		[]Measured[T]{velocity, vTerminal, n}, expandedBedVoidageNames, expandedBedVoidageRanges, expandedBedCore)
}

// ExpandedBedVoidagePropagate returns the output and the full gradient; a nil correlation means identity.
func ExpandedBedVoidagePropagate[T Float](values, stdDev []T, correlation [][]T) (Propagated[T], error) {
	if len(values) != 3 {
		return Propagated[T]{}, &InvalidInputError{"propagate", "slices must have the same length"}
	}
	return runDual(func() (T, error) { return ExpandedBedVoidage(values[0], values[1], values[2]) },
		values, stdDev, correlation, true, expandedBedVoidageNames, expandedBedVoidageRanges, expandedBedCore)
}

var (
	expandedBedVoidageNames  = []string{"velocity", "v_terminal", "n"}
	expandedBedVoidageRanges = [][2]float64{{math.Inf(-1), math.Inf(1)}, {math.Inf(-1), math.Inf(1)}, {0.0, math.Inf(1)}}
)

// FluidizedBedPressureDropU returns the first-order uncertainty of FluidizedBedPressureDrop; one Measured per input in plain argument order.
func FluidizedBedPressureDropU[T Float](height, voidage, rhoParticle, rhoFluid, g Measured[T]) (Uncertain[T], error) {
	return measuredU(func() (T, error) {
		return FluidizedBedPressureDrop(height.Value, voidage.Value, rhoParticle.Value, rhoFluid.Value, g.Value)
	},
		[]Measured[T]{height, voidage, rhoParticle, rhoFluid, g}, fluidizedBedPressureDropNames, fluidizedBedPressureDropRanges, pressureDropCore)
}

// FluidizedBedPressureDropPropagate returns the output and the full gradient; a nil correlation means identity.
func FluidizedBedPressureDropPropagate[T Float](values, stdDev []T, correlation [][]T) (Propagated[T], error) {
	if len(values) != 5 {
		return Propagated[T]{}, &InvalidInputError{"propagate", "slices must have the same length"}
	}
	return runDual(func() (T, error) {
		return FluidizedBedPressureDrop(values[0], values[1], values[2], values[3], values[4])
	},
		values, stdDev, correlation, true, fluidizedBedPressureDropNames, fluidizedBedPressureDropRanges, pressureDropCore)
}

var (
	fluidizedBedPressureDropNames  = []string{"height", "voidage", "rho_particle", "rho_fluid", "g"}
	fluidizedBedPressureDropRanges = [][2]float64{{0.0, math.Inf(1)}, {0.0, 1.0}, {0.0, math.Inf(1)}, {0.0, math.Inf(1)}, {0.0, math.Inf(1)}}
)

// FrancisWallFactorU returns the first-order uncertainty of FrancisWallFactor; one Measured per input in plain argument order.
func FrancisWallFactorU[T Float](wallRatio Measured[T]) (Uncertain[T], error) {
	return measuredU(func() (T, error) { return FrancisWallFactor(wallRatio.Value) },
		[]Measured[T]{wallRatio}, francisWallFactorNames, francisWallFactorRanges, francisCore)
}

// FrancisWallFactorPropagate returns the output and the full gradient; a nil correlation means identity.
func FrancisWallFactorPropagate[T Float](values, stdDev []T, correlation [][]T) (Propagated[T], error) {
	if len(values) != 1 {
		return Propagated[T]{}, &InvalidInputError{"propagate", "slices must have the same length"}
	}
	return runDual(func() (T, error) { return FrancisWallFactor(values[0]) },
		values, stdDev, correlation, true, francisWallFactorNames, francisWallFactorRanges, francisCore)
}

var (
	francisWallFactorNames  = []string{"wall_ratio"}
	francisWallFactorRanges = [][2]float64{{0.0, 1.0}}
)

// GarsideAlDibouniExponentU returns the first-order uncertainty of GarsideAlDibouniExponent; one Measured per input in plain argument order.
func GarsideAlDibouniExponentU[T Float](re Measured[T]) (Uncertain[T], error) {
	return measuredU(func() (T, error) { return GarsideAlDibouniExponent(re.Value) },
		[]Measured[T]{re}, garsideAlDibouniExponentNames, garsideAlDibouniExponentRanges, garsideCore)
}

// GarsideAlDibouniExponentPropagate returns the output and the full gradient; a nil correlation means identity.
func GarsideAlDibouniExponentPropagate[T Float](values, stdDev []T, correlation [][]T) (Propagated[T], error) {
	if len(values) != 1 {
		return Propagated[T]{}, &InvalidInputError{"propagate", "slices must have the same length"}
	}
	return runDual(func() (T, error) { return GarsideAlDibouniExponent(values[0]) },
		values, stdDev, correlation, true, garsideAlDibouniExponentNames, garsideAlDibouniExponentRanges, garsideCore)
}

var (
	garsideAlDibouniExponentNames  = []string{"re"}
	garsideAlDibouniExponentRanges = [][2]float64{{0.0, math.Inf(1)}}
)

// GraceMinimumFluidizationReynoldsU returns the first-order uncertainty of GraceMinimumFluidizationReynolds; one Measured per input in plain argument order.
func GraceMinimumFluidizationReynoldsU[T Float](ar Measured[T]) (Uncertain[T], error) {
	return measuredU(func() (T, error) { return GraceMinimumFluidizationReynolds(ar.Value) },
		[]Measured[T]{ar}, graceMinimumFluidizationReynoldsNames, graceMinimumFluidizationReynoldsRanges, graceMinReCore)
}

// GraceMinimumFluidizationReynoldsPropagate returns the output and the full gradient; a nil correlation means identity.
func GraceMinimumFluidizationReynoldsPropagate[T Float](values, stdDev []T, correlation [][]T) (Propagated[T], error) {
	if len(values) != 1 {
		return Propagated[T]{}, &InvalidInputError{"propagate", "slices must have the same length"}
	}
	return runDual(func() (T, error) { return GraceMinimumFluidizationReynolds(values[0]) },
		values, stdDev, correlation, true, graceMinimumFluidizationReynoldsNames, graceMinimumFluidizationReynoldsRanges, graceMinReCore)
}

var (
	graceMinimumFluidizationReynoldsNames  = []string{"ar"}
	graceMinimumFluidizationReynoldsRanges = [][2]float64{{0.0, math.Inf(1)}}
)

// GraceTerminalVelocityU returns the first-order uncertainty of GraceTerminalVelocity; one Measured per input in plain argument order.
func GraceTerminalVelocityU[T Float](diameter, rhoParticle, rhoFluid, mu, surfaceTension, g Measured[T]) (Uncertain[T], error) {
	return measuredU(func() (T, error) {
		return GraceTerminalVelocity(diameter.Value, rhoParticle.Value, rhoFluid.Value, mu.Value, surfaceTension.Value, g.Value)
	},
		[]Measured[T]{diameter, rhoParticle, rhoFluid, mu, surfaceTension, g}, graceTerminalVelocityNames, graceTerminalVelocityRanges, graceVelocityCore)
}

// GraceTerminalVelocityPropagate returns the output and the full gradient; a nil correlation means identity.
func GraceTerminalVelocityPropagate[T Float](values, stdDev []T, correlation [][]T) (Propagated[T], error) {
	if len(values) != 6 {
		return Propagated[T]{}, &InvalidInputError{"propagate", "slices must have the same length"}
	}
	return runDual(func() (T, error) {
		return GraceTerminalVelocity(values[0], values[1], values[2], values[3], values[4], values[5])
	},
		values, stdDev, correlation, true, graceTerminalVelocityNames, graceTerminalVelocityRanges, graceVelocityCore)
}

var (
	graceTerminalVelocityNames  = []string{"diameter", "rho_particle", "rho_fluid", "mu", "surface_tension", "g"}
	graceTerminalVelocityRanges = [][2]float64{{0.0, math.Inf(1)}, {0.0, math.Inf(1)}, {0.0, math.Inf(1)}, {0.0, math.Inf(1)}, {0.0, math.Inf(1)}, {0.0, math.Inf(1)}}
)

// GravityYieldNumberU returns the first-order uncertainty of GravityYieldNumber; one Measured per input in plain argument order.
func GravityYieldNumberU[T Float](yieldStress, diameter, rhoParticle, rhoFluid, g Measured[T]) (Uncertain[T], error) {
	return measuredU(func() (T, error) {
		return GravityYieldNumber(yieldStress.Value, diameter.Value, rhoParticle.Value, rhoFluid.Value, g.Value)
	},
		[]Measured[T]{yieldStress, diameter, rhoParticle, rhoFluid, g}, gravityYieldNumberNames, gravityYieldNumberRanges, yieldNumberCore)
}

// GravityYieldNumberPropagate returns the output and the full gradient; a nil correlation means identity.
func GravityYieldNumberPropagate[T Float](values, stdDev []T, correlation [][]T) (Propagated[T], error) {
	if len(values) != 5 {
		return Propagated[T]{}, &InvalidInputError{"propagate", "slices must have the same length"}
	}
	return runDual(func() (T, error) { return GravityYieldNumber(values[0], values[1], values[2], values[3], values[4]) },
		values, stdDev, correlation, true, gravityYieldNumberNames, gravityYieldNumberRanges, yieldNumberCore)
}

var (
	gravityYieldNumberNames  = []string{"yield_stress", "diameter", "rho_particle", "rho_fluid", "g"}
	gravityYieldNumberRanges = [][2]float64{{0.0, math.Inf(1)}, {0.0, math.Inf(1)}, {0.0, math.Inf(1)}, {0.0, math.Inf(1)}, {0.0, math.Inf(1)}}
)

// HabermanSayreWallFactorU returns the first-order uncertainty of HabermanSayreWallFactor; one Measured per input in plain argument order.
func HabermanSayreWallFactorU[T Float](wallRatio Measured[T]) (Uncertain[T], error) {
	return measuredU(func() (T, error) { return HabermanSayreWallFactor(wallRatio.Value) },
		[]Measured[T]{wallRatio}, habermanSayreWallFactorNames, habermanSayreWallFactorRanges, habermanCore)
}

// HabermanSayreWallFactorPropagate returns the output and the full gradient; a nil correlation means identity.
func HabermanSayreWallFactorPropagate[T Float](values, stdDev []T, correlation [][]T) (Propagated[T], error) {
	if len(values) != 1 {
		return Propagated[T]{}, &InvalidInputError{"propagate", "slices must have the same length"}
	}
	return runDual(func() (T, error) { return HabermanSayreWallFactor(values[0]) },
		values, stdDev, correlation, true, habermanSayreWallFactorNames, habermanSayreWallFactorRanges, habermanCore)
}

var (
	habermanSayreWallFactorNames  = []string{"wall_ratio"}
	habermanSayreWallFactorRanges = [][2]float64{{0.0, 1.0}}
)

// HinderedSettlingVelocityU returns the first-order uncertainty of HinderedSettlingVelocity; one Measured per input in plain argument order.
func HinderedSettlingVelocityU[T Float](vTerminal, voidage, n Measured[T]) (Uncertain[T], error) {
	return measuredU(func() (T, error) { return HinderedSettlingVelocity(vTerminal.Value, voidage.Value, n.Value) },
		[]Measured[T]{vTerminal, voidage, n}, hinderedSettlingVelocityNames, hinderedSettlingVelocityRanges, hinderedVelocityCore)
}

// HinderedSettlingVelocityPropagate returns the output and the full gradient; a nil correlation means identity.
func HinderedSettlingVelocityPropagate[T Float](values, stdDev []T, correlation [][]T) (Propagated[T], error) {
	if len(values) != 3 {
		return Propagated[T]{}, &InvalidInputError{"propagate", "slices must have the same length"}
	}
	return runDual(func() (T, error) { return HinderedSettlingVelocity(values[0], values[1], values[2]) },
		values, stdDev, correlation, true, hinderedSettlingVelocityNames, hinderedSettlingVelocityRanges, hinderedVelocityCore)
}

var (
	hinderedSettlingVelocityNames  = []string{"v_terminal", "voidage", "n"}
	hinderedSettlingVelocityRanges = [][2]float64{{math.Inf(-1), math.Inf(1)}, {0.0, 1.0}, {0.0, math.Inf(1)}}
)

// KozenyCarmanPressureGradientU returns the first-order uncertainty of KozenyCarmanPressureGradient; one Measured per input in plain argument order.
func KozenyCarmanPressureGradientU[T Float](diameter, voidage, velocity, rhoFluid, mu Measured[T]) (Uncertain[T], error) {
	return measuredU(func() (T, error) {
		return KozenyCarmanPressureGradient(diameter.Value, voidage.Value, velocity.Value, rhoFluid.Value, mu.Value)
	},
		[]Measured[T]{diameter, voidage, velocity, rhoFluid, mu}, kozenyCarmanPressureGradientNames, kozenyCarmanPressureGradientRanges, kozenyCore)
}

// KozenyCarmanPressureGradientPropagate returns the output and the full gradient; a nil correlation means identity.
func KozenyCarmanPressureGradientPropagate[T Float](values, stdDev []T, correlation [][]T) (Propagated[T], error) {
	if len(values) != 5 {
		return Propagated[T]{}, &InvalidInputError{"propagate", "slices must have the same length"}
	}
	return runDual(func() (T, error) {
		return KozenyCarmanPressureGradient(values[0], values[1], values[2], values[3], values[4])
	},
		values, stdDev, correlation, true, kozenyCarmanPressureGradientNames, kozenyCarmanPressureGradientRanges, kozenyCore)
}

var (
	kozenyCarmanPressureGradientNames  = []string{"diameter", "voidage", "velocity", "rho_fluid", "mu"}
	kozenyCarmanPressureGradientRanges = [][2]float64{{0.0, math.Inf(1)}, {0.0, 1.0}, {0.0, math.Inf(1)}, {0.0, math.Inf(1)}, {0.0, math.Inf(1)}}
)

// KtaPressureGradientU returns the first-order uncertainty of KtaPressureGradient; one Measured per input in plain argument order.
func KtaPressureGradientU[T Float](diameter, voidage, velocity, rhoFluid, mu Measured[T]) (Uncertain[T], error) {
	return measuredU(func() (T, error) {
		return KtaPressureGradient(diameter.Value, voidage.Value, velocity.Value, rhoFluid.Value, mu.Value)
	},
		[]Measured[T]{diameter, voidage, velocity, rhoFluid, mu}, ktaPressureGradientNames, ktaPressureGradientRanges, ktaCore)
}

// KtaPressureGradientPropagate returns the output and the full gradient; a nil correlation means identity.
func KtaPressureGradientPropagate[T Float](values, stdDev []T, correlation [][]T) (Propagated[T], error) {
	if len(values) != 5 {
		return Propagated[T]{}, &InvalidInputError{"propagate", "slices must have the same length"}
	}
	return runDual(func() (T, error) { return KtaPressureGradient(values[0], values[1], values[2], values[3], values[4]) },
		values, stdDev, correlation, true, ktaPressureGradientNames, ktaPressureGradientRanges, ktaCore)
}

var (
	ktaPressureGradientNames  = []string{"diameter", "voidage", "velocity", "rho_fluid", "mu"}
	ktaPressureGradientRanges = [][2]float64{{0.0, math.Inf(1)}, {0.36, 0.42}, {0.0, math.Inf(1)}, {0.0, math.Inf(1)}, {0.0, math.Inf(1)}}
)
