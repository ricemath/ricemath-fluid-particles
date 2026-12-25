package fluidparticles

import "math"

// U and Propagate forms of the remaining plain functions; the cores are in uncertain_more.go.

// MortonNumberU returns the first-order uncertainty of MortonNumber; one Measured per input in plain argument order.
func MortonNumberU[T Float](rhoParticle, rhoFluid, mu, surfaceTension, g Measured[T]) (Uncertain[T], error) {
	return measuredU(func() (T, error) {
		return MortonNumber(rhoParticle.Value, rhoFluid.Value, mu.Value, surfaceTension.Value, g.Value)
	},
		[]Measured[T]{rhoParticle, rhoFluid, mu, surfaceTension, g}, mortonNumberNames, mortonNumberRanges, mortonCore)
}

// MortonNumberPropagate returns the output and the full gradient; a nil correlation means identity.
func MortonNumberPropagate[T Float](values, stdDev []T, correlation [][]T) (Propagated[T], error) {
	if len(values) != 5 {
		return Propagated[T]{}, &InvalidInputError{"propagate", "slices must have the same length"}
	}
	return runDual(func() (T, error) { return MortonNumber(values[0], values[1], values[2], values[3], values[4]) },
		values, stdDev, correlation, true, mortonNumberNames, mortonNumberRanges, mortonCore)
}

var (
	mortonNumberNames  = []string{"rho_particle", "rho_fluid", "mu", "surface_tension", "g"}
	mortonNumberRanges = [][2]float64{{0.0, math.Inf(1)}, {0.0, math.Inf(1)}, {0.0, math.Inf(1)}, {0.0, math.Inf(1)}, {0.0, math.Inf(1)}}
)

// MendelsonBubbleVelocityU returns the first-order uncertainty of MendelsonBubbleVelocity; one Measured per input in plain argument order.
func MendelsonBubbleVelocityU[T Float](diameter, rhoFluid, surfaceTension, g Measured[T]) (Uncertain[T], error) {
	return measuredU(func() (T, error) {
		return MendelsonBubbleVelocity(diameter.Value, rhoFluid.Value, surfaceTension.Value, g.Value)
	},
		[]Measured[T]{diameter, rhoFluid, surfaceTension, g}, mendelsonBubbleVelocityNames, mendelsonBubbleVelocityRanges, mendelsonCore)
}

// MendelsonBubbleVelocityPropagate returns the output and the full gradient; a nil correlation means identity.
func MendelsonBubbleVelocityPropagate[T Float](values, stdDev []T, correlation [][]T) (Propagated[T], error) {
	if len(values) != 4 {
		return Propagated[T]{}, &InvalidInputError{"propagate", "slices must have the same length"}
	}
	return runDual(func() (T, error) { return MendelsonBubbleVelocity(values[0], values[1], values[2], values[3]) },
		values, stdDev, correlation, true, mendelsonBubbleVelocityNames, mendelsonBubbleVelocityRanges, mendelsonCore)
}

var (
	mendelsonBubbleVelocityNames  = []string{"diameter", "rho_fluid", "surface_tension", "g"}
	mendelsonBubbleVelocityRanges = [][2]float64{{0.0, math.Inf(1)}, {0.0, math.Inf(1)}, {0.0, math.Inf(1)}, {0.0, math.Inf(1)}}
)

// MunroeWallFactorU returns the first-order uncertainty of MunroeWallFactor; one Measured per input in plain argument order.
func MunroeWallFactorU[T Float](wallRatio Measured[T]) (Uncertain[T], error) {
	return measuredU(func() (T, error) { return MunroeWallFactor(wallRatio.Value) },
		[]Measured[T]{wallRatio}, munroeWallFactorNames, munroeWallFactorRanges, munroeCore)
}

// MunroeWallFactorPropagate returns the output and the full gradient; a nil correlation means identity.
func MunroeWallFactorPropagate[T Float](values, stdDev []T, correlation [][]T) (Propagated[T], error) {
	if len(values) != 1 {
		return Propagated[T]{}, &InvalidInputError{"propagate", "slices must have the same length"}
	}
	return runDual(func() (T, error) { return MunroeWallFactor(values[0]) },
		values, stdDev, correlation, true, munroeWallFactorNames, munroeWallFactorRanges, munroeCore)
}

var (
	munroeWallFactorNames  = []string{"wall_ratio"}
	munroeWallFactorRanges = [][2]float64{{0.0, 1.0}}
)

// PowerLawParticleReynoldsNumberU returns the first-order uncertainty of PowerLawParticleReynoldsNumber; one Measured per input in plain argument order.
func PowerLawParticleReynoldsNumberU[T Float](velocity, diameter, rhoFluid, consistency, flowIndex Measured[T]) (Uncertain[T], error) {
	return measuredU(func() (T, error) {
		return PowerLawParticleReynoldsNumber(velocity.Value, diameter.Value, rhoFluid.Value, consistency.Value, flowIndex.Value)
	},
		[]Measured[T]{velocity, diameter, rhoFluid, consistency, flowIndex}, powerLawParticleReynoldsNumberNames, powerLawParticleReynoldsNumberRanges, powerLawReCore)
}

// PowerLawParticleReynoldsNumberPropagate returns the output and the full gradient; a nil correlation means identity.
func PowerLawParticleReynoldsNumberPropagate[T Float](values, stdDev []T, correlation [][]T) (Propagated[T], error) {
	if len(values) != 5 {
		return Propagated[T]{}, &InvalidInputError{"propagate", "slices must have the same length"}
	}
	return runDual(func() (T, error) {
		return PowerLawParticleReynoldsNumber(values[0], values[1], values[2], values[3], values[4])
	},
		values, stdDev, correlation, true, powerLawParticleReynoldsNumberNames, powerLawParticleReynoldsNumberRanges, powerLawReCore)
}

var (
	powerLawParticleReynoldsNumberNames  = []string{"velocity", "diameter", "rho_fluid", "consistency", "flow_index"}
	powerLawParticleReynoldsNumberRanges = [][2]float64{{math.Inf(-1), math.Inf(1)}, {0.0, math.Inf(1)}, {0.0, math.Inf(1)}, {0.0, math.Inf(1)}, {0.0, math.Inf(1)}}
)

// PowerLawDragCoefficientAMUU returns the first-order uncertainty of PowerLawDragCoefficientAMU; one Measured per input in plain argument order.
func PowerLawDragCoefficientAMUU[T Float](re, flowIndex Measured[T]) (Uncertain[T], error) {
	return measuredU(func() (T, error) { return PowerLawDragCoefficientAMU(re.Value, flowIndex.Value) },
		[]Measured[T]{re, flowIndex}, powerLawDragCoefficientAMUNames, powerLawDragCoefficientAMURanges, powerLawDragAMUCore)
}

// PowerLawDragCoefficientAMUPropagate returns the output and the full gradient; a nil correlation means identity.
func PowerLawDragCoefficientAMUPropagate[T Float](values, stdDev []T, correlation [][]T) (Propagated[T], error) {
	if len(values) != 2 {
		return Propagated[T]{}, &InvalidInputError{"propagate", "slices must have the same length"}
	}
	return runDual(func() (T, error) { return PowerLawDragCoefficientAMU(values[0], values[1]) },
		values, stdDev, correlation, true, powerLawDragCoefficientAMUNames, powerLawDragCoefficientAMURanges, powerLawDragAMUCore)
}

var (
	powerLawDragCoefficientAMUNames  = []string{"re", "flow_index"}
	powerLawDragCoefficientAMURanges = [][2]float64{{0.0, 1.0}, {0.1, 1.0}}
)

// PowerLawDragCoefficientKMYU returns the first-order uncertainty of PowerLawDragCoefficientKMY; one Measured per input in plain argument order.
func PowerLawDragCoefficientKMYU[T Float](re, flowIndex Measured[T]) (Uncertain[T], error) {
	return measuredU(func() (T, error) { return PowerLawDragCoefficientKMY(re.Value, flowIndex.Value) },
		[]Measured[T]{re, flowIndex}, powerLawDragCoefficientKMYNames, powerLawDragCoefficientKMYRanges, powerLawDragKMYCore)
}

// PowerLawDragCoefficientKMYPropagate returns the output and the full gradient; a nil correlation means identity.
func PowerLawDragCoefficientKMYPropagate[T Float](values, stdDev []T, correlation [][]T) (Propagated[T], error) {
	if len(values) != 2 {
		return Propagated[T]{}, &InvalidInputError{"propagate", "slices must have the same length"}
	}
	return runDual(func() (T, error) { return PowerLawDragCoefficientKMY(values[0], values[1]) },
		values, stdDev, correlation, true, powerLawDragCoefficientKMYNames, powerLawDragCoefficientKMYRanges, powerLawDragKMYCore)
}

var (
	powerLawDragCoefficientKMYNames  = []string{"re", "flow_index"}
	powerLawDragCoefficientKMYRanges = [][2]float64{{0.0, 1.0}, {0.1, 1.0}}
)

// PowerLawTerminalVelocityAMUU returns the first-order uncertainty of PowerLawTerminalVelocityAMU; one Measured per input in plain argument order.
func PowerLawTerminalVelocityAMUU[T Float](diameter, rhoParticle, rhoFluid, consistency, flowIndex, g Measured[T]) (Uncertain[T], error) {
	ranges := powerLawTerminalRanges([]float64{float64(rhoParticle.Value), float64(rhoFluid.Value)})
	return measuredU(func() (T, error) {
		return PowerLawTerminalVelocityAMU(diameter.Value, rhoParticle.Value, rhoFluid.Value, consistency.Value, flowIndex.Value, g.Value)
	},
		[]Measured[T]{diameter, rhoParticle, rhoFluid, consistency, flowIndex, g}, powerLawTerminalVelocityAMUNames, ranges, powerLawTerminalAMUCore)
}

// PowerLawTerminalVelocityAMUPropagate returns the output and the full gradient; a nil correlation means identity.
func PowerLawTerminalVelocityAMUPropagate[T Float](values, stdDev []T, correlation [][]T) (Propagated[T], error) {
	if len(values) != 6 {
		return Propagated[T]{}, &InvalidInputError{"propagate", "slices must have the same length"}
	}
	ranges := powerLawTerminalRanges([]float64{float64(values[1]), float64(values[2])})
	return runDual(func() (T, error) {
		return PowerLawTerminalVelocityAMU(values[0], values[1], values[2], values[3], values[4], values[5])
	},
		values, stdDev, correlation, true, powerLawTerminalVelocityAMUNames, ranges, powerLawTerminalAMUCore)
}

var (
	powerLawTerminalVelocityAMUNames = []string{"diameter", "rho_particle", "rho_fluid", "consistency", "flow_index", "g"}
)

// PowerLawTerminalVelocityKMYU returns the first-order uncertainty of PowerLawTerminalVelocityKMY; one Measured per input in plain argument order.
func PowerLawTerminalVelocityKMYU[T Float](diameter, rhoParticle, rhoFluid, consistency, flowIndex, g Measured[T]) (Uncertain[T], error) {
	ranges := powerLawTerminalRanges([]float64{float64(rhoParticle.Value), float64(rhoFluid.Value)})
	return measuredU(func() (T, error) {
		return PowerLawTerminalVelocityKMY(diameter.Value, rhoParticle.Value, rhoFluid.Value, consistency.Value, flowIndex.Value, g.Value)
	},
		[]Measured[T]{diameter, rhoParticle, rhoFluid, consistency, flowIndex, g}, powerLawTerminalVelocityKMYNames, ranges, powerLawTerminalKMYCore)
}

// PowerLawTerminalVelocityKMYPropagate returns the output and the full gradient; a nil correlation means identity.
func PowerLawTerminalVelocityKMYPropagate[T Float](values, stdDev []T, correlation [][]T) (Propagated[T], error) {
	if len(values) != 6 {
		return Propagated[T]{}, &InvalidInputError{"propagate", "slices must have the same length"}
	}
	ranges := powerLawTerminalRanges([]float64{float64(values[1]), float64(values[2])})
	return runDual(func() (T, error) {
		return PowerLawTerminalVelocityKMY(values[0], values[1], values[2], values[3], values[4], values[5])
	},
		values, stdDev, correlation, true, powerLawTerminalVelocityKMYNames, ranges, powerLawTerminalKMYCore)
}

var (
	powerLawTerminalVelocityKMYNames = []string{"diameter", "rho_particle", "rho_fluid", "consistency", "flow_index", "g"}
)

// RandomBedVoidageJescharU returns the first-order uncertainty of RandomBedVoidageJeschar; one Measured per input in plain argument order.
func RandomBedVoidageJescharU[T Float](diameterRatio Measured[T]) (Uncertain[T], error) {
	return measuredU(func() (T, error) { return RandomBedVoidageJeschar(diameterRatio.Value) },
		[]Measured[T]{diameterRatio}, randomBedVoidageJescharNames, randomBedVoidageJescharRanges, jescharCore)
}

// RandomBedVoidageJescharPropagate returns the output and the full gradient; a nil correlation means identity.
func RandomBedVoidageJescharPropagate[T Float](values, stdDev []T, correlation [][]T) (Propagated[T], error) {
	if len(values) != 1 {
		return Propagated[T]{}, &InvalidInputError{"propagate", "slices must have the same length"}
	}
	return runDual(func() (T, error) { return RandomBedVoidageJeschar(values[0]) },
		values, stdDev, correlation, true, randomBedVoidageJescharNames, randomBedVoidageJescharRanges, jescharCore)
}

var (
	randomBedVoidageJescharNames  = []string{"diameter_ratio"}
	randomBedVoidageJescharRanges = [][2]float64{{0.0, 0.5}}
)

// RandomBedVoidageDixonU returns the first-order uncertainty of RandomBedVoidageDixon; one Measured per input in plain argument order.
func RandomBedVoidageDixonU[T Float](diameterRatio Measured[T]) (Uncertain[T], error) {
	return measuredU(func() (T, error) { return RandomBedVoidageDixon(diameterRatio.Value) },
		[]Measured[T]{diameterRatio}, randomBedVoidageDixonNames, randomBedVoidageDixonRanges, dixonCore)
}

// RandomBedVoidageDixonPropagate returns the output and the full gradient; a nil correlation means identity.
func RandomBedVoidageDixonPropagate[T Float](values, stdDev []T, correlation [][]T) (Propagated[T], error) {
	if len(values) != 1 {
		return Propagated[T]{}, &InvalidInputError{"propagate", "slices must have the same length"}
	}
	return runDual(func() (T, error) { return RandomBedVoidageDixon(values[0]) },
		values, stdDev, correlation, true, randomBedVoidageDixonNames, randomBedVoidageDixonRanges, dixonCore)
}

var (
	randomBedVoidageDixonNames  = []string{"diameter_ratio"}
	randomBedVoidageDixonRanges = [][2]float64{{0.0, 0.5}}
)

// RichardsonMinimumFluidizationReynoldsU returns the first-order uncertainty of RichardsonMinimumFluidizationReynolds; one Measured per input in plain argument order.
func RichardsonMinimumFluidizationReynoldsU[T Float](ar Measured[T]) (Uncertain[T], error) {
	return measuredU(func() (T, error) { return RichardsonMinimumFluidizationReynolds(ar.Value) },
		[]Measured[T]{ar}, richardsonMinimumFluidizationReynoldsNames, richardsonMinimumFluidizationReynoldsRanges, richardsonMinReCore)
}

// RichardsonMinimumFluidizationReynoldsPropagate returns the output and the full gradient; a nil correlation means identity.
func RichardsonMinimumFluidizationReynoldsPropagate[T Float](values, stdDev []T, correlation [][]T) (Propagated[T], error) {
	if len(values) != 1 {
		return Propagated[T]{}, &InvalidInputError{"propagate", "slices must have the same length"}
	}
	return runDual(func() (T, error) { return RichardsonMinimumFluidizationReynolds(values[0]) },
		values, stdDev, correlation, true, richardsonMinimumFluidizationReynoldsNames, richardsonMinimumFluidizationReynoldsRanges, richardsonMinReCore)
}

var (
	richardsonMinimumFluidizationReynoldsNames  = []string{"ar"}
	richardsonMinimumFluidizationReynoldsRanges = [][2]float64{{0.0, math.Inf(1)}}
)

// SaxenaVogelMinimumFluidizationReynoldsU returns the first-order uncertainty of SaxenaVogelMinimumFluidizationReynolds; one Measured per input in plain argument order.
func SaxenaVogelMinimumFluidizationReynoldsU[T Float](ar Measured[T]) (Uncertain[T], error) {
	return measuredU(func() (T, error) { return SaxenaVogelMinimumFluidizationReynolds(ar.Value) },
		[]Measured[T]{ar}, saxenaVogelMinimumFluidizationReynoldsNames, saxenaVogelMinimumFluidizationReynoldsRanges, saxenaVogelMinReCore)
}

// SaxenaVogelMinimumFluidizationReynoldsPropagate returns the output and the full gradient; a nil correlation means identity.
func SaxenaVogelMinimumFluidizationReynoldsPropagate[T Float](values, stdDev []T, correlation [][]T) (Propagated[T], error) {
	if len(values) != 1 {
		return Propagated[T]{}, &InvalidInputError{"propagate", "slices must have the same length"}
	}
	return runDual(func() (T, error) { return SaxenaVogelMinimumFluidizationReynolds(values[0]) },
		values, stdDev, correlation, true, saxenaVogelMinimumFluidizationReynoldsNames, saxenaVogelMinimumFluidizationReynoldsRanges, saxenaVogelMinReCore)
}

var (
	saxenaVogelMinimumFluidizationReynoldsNames  = []string{"ar"}
	saxenaVogelMinimumFluidizationReynoldsRanges = [][2]float64{{0.0, math.Inf(1)}}
)

// ThonglimpMinimumFluidizationReynoldsU returns the first-order uncertainty of ThonglimpMinimumFluidizationReynolds; one Measured per input in plain argument order.
func ThonglimpMinimumFluidizationReynoldsU[T Float](ar Measured[T]) (Uncertain[T], error) {
	return measuredU(func() (T, error) { return ThonglimpMinimumFluidizationReynolds(ar.Value) },
		[]Measured[T]{ar}, thonglimpMinimumFluidizationReynoldsNames, thonglimpMinimumFluidizationReynoldsRanges, thonglimpMinReCore)
}

// ThonglimpMinimumFluidizationReynoldsPropagate returns the output and the full gradient; a nil correlation means identity.
func ThonglimpMinimumFluidizationReynoldsPropagate[T Float](values, stdDev []T, correlation [][]T) (Propagated[T], error) {
	if len(values) != 1 {
		return Propagated[T]{}, &InvalidInputError{"propagate", "slices must have the same length"}
	}
	return runDual(func() (T, error) { return ThonglimpMinimumFluidizationReynolds(values[0]) },
		values, stdDev, correlation, true, thonglimpMinimumFluidizationReynoldsNames, thonglimpMinimumFluidizationReynoldsRanges, thonglimpMinReCore)
}

var (
	thonglimpMinimumFluidizationReynoldsNames  = []string{"ar"}
	thonglimpMinimumFluidizationReynoldsRanges = [][2]float64{{0.0, math.Inf(1)}}
)

// WenYuMinimumFluidizationReynoldsU returns the first-order uncertainty of WenYuMinimumFluidizationReynolds; one Measured per input in plain argument order.
func WenYuMinimumFluidizationReynoldsU[T Float](ar Measured[T]) (Uncertain[T], error) {
	return measuredU(func() (T, error) { return WenYuMinimumFluidizationReynolds(ar.Value) },
		[]Measured[T]{ar}, wenYuMinimumFluidizationReynoldsNames, wenYuMinimumFluidizationReynoldsRanges, wenYuMinReCore)
}

// WenYuMinimumFluidizationReynoldsPropagate returns the output and the full gradient; a nil correlation means identity.
func WenYuMinimumFluidizationReynoldsPropagate[T Float](values, stdDev []T, correlation [][]T) (Propagated[T], error) {
	if len(values) != 1 {
		return Propagated[T]{}, &InvalidInputError{"propagate", "slices must have the same length"}
	}
	return runDual(func() (T, error) { return WenYuMinimumFluidizationReynolds(values[0]) },
		values, stdDev, correlation, true, wenYuMinimumFluidizationReynoldsNames, wenYuMinimumFluidizationReynoldsRanges, wenYuMinReCore)
}

var (
	wenYuMinimumFluidizationReynoldsNames  = []string{"ar"}
	wenYuMinimumFluidizationReynoldsRanges = [][2]float64{{0.0, math.Inf(1)}}
)

// WenYuVoidageInertialU returns the first-order uncertainty of WenYuVoidageInertial; one Measured per input in plain argument order.
func WenYuVoidageInertialU[T Float](sphericity Measured[T]) (Uncertain[T], error) {
	return measuredU(func() (T, error) { return WenYuVoidageInertial(sphericity.Value) },
		[]Measured[T]{sphericity}, wenYuVoidageInertialNames, wenYuVoidageInertialRanges, wenYuInertialCore)
}

// WenYuVoidageInertialPropagate returns the output and the full gradient; a nil correlation means identity.
func WenYuVoidageInertialPropagate[T Float](values, stdDev []T, correlation [][]T) (Propagated[T], error) {
	if len(values) != 1 {
		return Propagated[T]{}, &InvalidInputError{"propagate", "slices must have the same length"}
	}
	return runDual(func() (T, error) { return WenYuVoidageInertial(values[0]) },
		values, stdDev, correlation, true, wenYuVoidageInertialNames, wenYuVoidageInertialRanges, wenYuInertialCore)
}

var (
	wenYuVoidageInertialNames  = []string{"sphericity"}
	wenYuVoidageInertialRanges = [][2]float64{{0.0714, 1.0}}
)

// WenYuVoidageViscousU returns the first-order uncertainty of WenYuVoidageViscous; one Measured per input in plain argument order.
func WenYuVoidageViscousU[T Float](sphericity Measured[T]) (Uncertain[T], error) {
	return measuredU(func() (T, error) { return WenYuVoidageViscous(sphericity.Value) },
		[]Measured[T]{sphericity}, wenYuVoidageViscousNames, wenYuVoidageViscousRanges, wenYuViscousCore)
}

// WenYuVoidageViscousPropagate returns the output and the full gradient; a nil correlation means identity.
func WenYuVoidageViscousPropagate[T Float](values, stdDev []T, correlation [][]T) (Propagated[T], error) {
	if len(values) != 1 {
		return Propagated[T]{}, &InvalidInputError{"propagate", "slices must have the same length"}
	}
	return runDual(func() (T, error) { return WenYuVoidageViscous(values[0]) },
		values, stdDev, correlation, true, wenYuVoidageViscousNames, wenYuVoidageViscousRanges, wenYuViscousCore)
}

var (
	wenYuVoidageViscousNames  = []string{"sphericity"}
	wenYuVoidageViscousRanges = [][2]float64{{0.0, 1.0}}
)

// RichardsonZakiExponentU returns the first-order uncertainty of RichardsonZakiExponent; one Measured per input in plain argument order.
func RichardsonZakiExponentU[T Float](re, wallRatio Measured[T]) (Uncertain[T], error) {
	return measuredU(func() (T, error) { return RichardsonZakiExponent(re.Value, wallRatio.Value) },
		[]Measured[T]{re, wallRatio}, richardsonZakiExponentNames, richardsonZakiExponentRanges, richardsonZakiCore)
}

// RichardsonZakiExponentPropagate returns the output and the full gradient; a nil correlation means identity.
func RichardsonZakiExponentPropagate[T Float](values, stdDev []T, correlation [][]T) (Propagated[T], error) {
	if len(values) != 2 {
		return Propagated[T]{}, &InvalidInputError{"propagate", "slices must have the same length"}
	}
	return runDual(func() (T, error) { return RichardsonZakiExponent(values[0], values[1]) },
		values, stdDev, correlation, true, richardsonZakiExponentNames, richardsonZakiExponentRanges, richardsonZakiCore)
}

var (
	richardsonZakiExponentNames  = []string{"re", "wall_ratio"}
	richardsonZakiExponentRanges = [][2]float64{{0.0, math.Inf(1)}, {0.0, 1.0}}
)

// RoweExponentU returns the first-order uncertainty of RoweExponent; one Measured per input in plain argument order.
func RoweExponentU[T Float](re Measured[T]) (Uncertain[T], error) {
	return measuredU(func() (T, error) { return RoweExponent(re.Value) },
		[]Measured[T]{re}, roweExponentNames, roweExponentRanges, roweCore)
}

// RoweExponentPropagate returns the output and the full gradient; a nil correlation means identity.
func RoweExponentPropagate[T Float](values, stdDev []T, correlation [][]T) (Propagated[T], error) {
	if len(values) != 1 {
		return Propagated[T]{}, &InvalidInputError{"propagate", "slices must have the same length"}
	}
	return runDual(func() (T, error) { return RoweExponent(values[0]) },
		values, stdDev, correlation, true, roweExponentNames, roweExponentRanges, roweCore)
}

var (
	roweExponentNames  = []string{"re"}
	roweExponentRanges = [][2]float64{{0.0, math.Inf(1)}}
)

// StokesTerminalVelocityU returns the first-order uncertainty of StokesTerminalVelocity; one Measured per input in plain argument order.
func StokesTerminalVelocityU[T Float](diameter, rhoParticle, rhoFluid, mu, g Measured[T]) (Uncertain[T], error) {
	return measuredU(func() (T, error) {
		return StokesTerminalVelocity(diameter.Value, rhoParticle.Value, rhoFluid.Value, mu.Value, g.Value)
	},
		[]Measured[T]{diameter, rhoParticle, rhoFluid, mu, g}, stokesTerminalVelocityNames, stokesTerminalVelocityRanges, stokesTerminalCore)
}

// StokesTerminalVelocityPropagate returns the output and the full gradient; a nil correlation means identity.
func StokesTerminalVelocityPropagate[T Float](values, stdDev []T, correlation [][]T) (Propagated[T], error) {
	if len(values) != 5 {
		return Propagated[T]{}, &InvalidInputError{"propagate", "slices must have the same length"}
	}
	return runDual(func() (T, error) {
		return StokesTerminalVelocity(values[0], values[1], values[2], values[3], values[4])
	},
		values, stdDev, correlation, true, stokesTerminalVelocityNames, stokesTerminalVelocityRanges, stokesTerminalCore)
}

var (
	stokesTerminalVelocityNames  = []string{"diameter", "rho_particle", "rho_fluid", "mu", "g"}
	stokesTerminalVelocityRanges = [][2]float64{{0.0, math.Inf(1)}, {0.0, math.Inf(1)}, {0.0, math.Inf(1)}, {0.0, math.Inf(1)}, {0.0, math.Inf(1)}}
)

// StokesRelaxationTimeU returns the first-order uncertainty of StokesRelaxationTime; one Measured per input in plain argument order.
func StokesRelaxationTimeU[T Float](diameter, rhoParticle, mu Measured[T]) (Uncertain[T], error) {
	return measuredU(func() (T, error) { return StokesRelaxationTime(diameter.Value, rhoParticle.Value, mu.Value) },
		[]Measured[T]{diameter, rhoParticle, mu}, stokesRelaxationTimeNames, stokesRelaxationTimeRanges, stokesRelaxationCore)
}

// StokesRelaxationTimePropagate returns the output and the full gradient; a nil correlation means identity.
func StokesRelaxationTimePropagate[T Float](values, stdDev []T, correlation [][]T) (Propagated[T], error) {
	if len(values) != 3 {
		return Propagated[T]{}, &InvalidInputError{"propagate", "slices must have the same length"}
	}
	return runDual(func() (T, error) { return StokesRelaxationTime(values[0], values[1], values[2]) },
		values, stdDev, correlation, true, stokesRelaxationTimeNames, stokesRelaxationTimeRanges, stokesRelaxationCore)
}

var (
	stokesRelaxationTimeNames  = []string{"diameter", "rho_particle", "mu"}
	stokesRelaxationTimeRanges = [][2]float64{{0.0, math.Inf(1)}, {0.0, math.Inf(1)}, {0.0, math.Inf(1)}}
)

// StokesTransientVelocityU returns the first-order uncertainty of StokesTransientVelocity; one Measured per input in plain argument order.
func StokesTransientVelocityU[T Float](time, tau, v0, vTerminal Measured[T]) (Uncertain[T], error) {
	return measuredU(func() (T, error) { return StokesTransientVelocity(time.Value, tau.Value, v0.Value, vTerminal.Value) },
		[]Measured[T]{time, tau, v0, vTerminal}, stokesTransientVelocityNames, stokesTransientVelocityRanges, stokesTransientVelocityCore)
}

// StokesTransientVelocityPropagate returns the output and the full gradient; a nil correlation means identity.
func StokesTransientVelocityPropagate[T Float](values, stdDev []T, correlation [][]T) (Propagated[T], error) {
	if len(values) != 4 {
		return Propagated[T]{}, &InvalidInputError{"propagate", "slices must have the same length"}
	}
	return runDual(func() (T, error) { return StokesTransientVelocity(values[0], values[1], values[2], values[3]) },
		values, stdDev, correlation, true, stokesTransientVelocityNames, stokesTransientVelocityRanges, stokesTransientVelocityCore)
}

var (
	stokesTransientVelocityNames  = []string{"time", "tau", "v0", "v_terminal"}
	stokesTransientVelocityRanges = [][2]float64{{0.0, math.Inf(1)}, {0.0, math.Inf(1)}, {math.Inf(-1), math.Inf(1)}, {math.Inf(-1), math.Inf(1)}}
)

// StokesTransientDistanceU returns the first-order uncertainty of StokesTransientDistance; one Measured per input in plain argument order.
func StokesTransientDistanceU[T Float](time, tau, v0, vTerminal Measured[T]) (Uncertain[T], error) {
	return measuredU(func() (T, error) { return StokesTransientDistance(time.Value, tau.Value, v0.Value, vTerminal.Value) },
		[]Measured[T]{time, tau, v0, vTerminal}, stokesTransientDistanceNames, stokesTransientDistanceRanges, stokesTransientDistanceCore)
}

// StokesTransientDistancePropagate returns the output and the full gradient; a nil correlation means identity.
func StokesTransientDistancePropagate[T Float](values, stdDev []T, correlation [][]T) (Propagated[T], error) {
	if len(values) != 4 {
		return Propagated[T]{}, &InvalidInputError{"propagate", "slices must have the same length"}
	}
	return runDual(func() (T, error) { return StokesTransientDistance(values[0], values[1], values[2], values[3]) },
		values, stdDev, correlation, true, stokesTransientDistanceNames, stokesTransientDistanceRanges, stokesTransientDistanceCore)
}

var (
	stokesTransientDistanceNames  = []string{"time", "tau", "v0", "v_terminal"}
	stokesTransientDistanceRanges = [][2]float64{{0.0, math.Inf(1)}, {0.0, math.Inf(1)}, {math.Inf(-1), math.Inf(1)}, {math.Inf(-1), math.Inf(1)}}
)
