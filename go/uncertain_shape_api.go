package fluidparticles

import "math"

// HadamardRybczynskiFactorU returns the first-order uncertainty of HadamardRybczynskiFactor; one Measured per input in plain argument order.
func HadamardRybczynskiFactorU[T Float](viscosityRatio Measured[T]) (Uncertain[T], error) {
	return measuredU(func() (T, error) { return HadamardRybczynskiFactor(viscosityRatio.Value) },
		[]Measured[T]{viscosityRatio}, hadamardRybczynskiFactorNames, hadamardRybczynskiFactorRanges, factorCore)
}

// HadamardRybczynskiFactorPropagate returns the output and the full gradient; a nil correlation means identity.
func HadamardRybczynskiFactorPropagate[T Float](values, stdDev []T, correlation [][]T) (Propagated[T], error) {
	if len(values) != 1 {
		return Propagated[T]{}, &InvalidInputError{"propagate", "slices must have the same length"}
	}
	return runDual(func() (T, error) { return HadamardRybczynskiFactor(values[0]) },
		values, stdDev, correlation, true, hadamardRybczynskiFactorNames, hadamardRybczynskiFactorRanges, factorCore)
}

var (
	hadamardRybczynskiFactorNames  = []string{"viscosity_ratio"}
	hadamardRybczynskiFactorRanges = [][2]float64{{0.0, math.Inf(1)}}
)

// HadamardRybczynskiDragCoefficientU returns the first-order uncertainty of HadamardRybczynskiDragCoefficient; one Measured per input in plain argument order.
func HadamardRybczynskiDragCoefficientU[T Float](re Measured[T], viscosityRatio Measured[T]) (Uncertain[T], error) {
	return measuredU(func() (T, error) { return HadamardRybczynskiDragCoefficient(re.Value, viscosityRatio.Value) },
		[]Measured[T]{re, viscosityRatio}, hadamardRybczynskiDragCoefficientNames, hadamardRybczynskiDragCoefficientRanges, hrDragCore)
}

// HadamardRybczynskiDragCoefficientPropagate returns the output and the full gradient; a nil correlation means identity.
func HadamardRybczynskiDragCoefficientPropagate[T Float](values, stdDev []T, correlation [][]T) (Propagated[T], error) {
	if len(values) != 2 {
		return Propagated[T]{}, &InvalidInputError{"propagate", "slices must have the same length"}
	}
	return runDual(func() (T, error) { return HadamardRybczynskiDragCoefficient(values[0], values[1]) },
		values, stdDev, correlation, true, hadamardRybczynskiDragCoefficientNames, hadamardRybczynskiDragCoefficientRanges, hrDragCore)
}

var (
	hadamardRybczynskiDragCoefficientNames  = []string{"re", "viscosity_ratio"}
	hadamardRybczynskiDragCoefficientRanges = [][2]float64{{0.0, 1.0}, {0.0, math.Inf(1)}}
)

// HadamardRybczynskiTerminalVelocityU returns the first-order uncertainty of HadamardRybczynskiTerminalVelocity; one Measured per input in plain argument order.
func HadamardRybczynskiTerminalVelocityU[T Float](diameter Measured[T], rhoParticle Measured[T], rhoFluid Measured[T], mu Measured[T], muParticle Measured[T], g Measured[T]) (Uncertain[T], error) {
	return measuredU(func() (T, error) {
		return HadamardRybczynskiTerminalVelocity(diameter.Value, rhoParticle.Value, rhoFluid.Value, mu.Value, muParticle.Value, g.Value)
	},
		[]Measured[T]{diameter, rhoParticle, rhoFluid, mu, muParticle, g}, hadamardRybczynskiTerminalVelocityNames, hadamardRybczynskiTerminalVelocityRanges, hrVelocityCore)
}

// HadamardRybczynskiTerminalVelocityPropagate returns the output and the full gradient; a nil correlation means identity.
func HadamardRybczynskiTerminalVelocityPropagate[T Float](values, stdDev []T, correlation [][]T) (Propagated[T], error) {
	if len(values) != 6 {
		return Propagated[T]{}, &InvalidInputError{"propagate", "slices must have the same length"}
	}
	return runDual(func() (T, error) {
		return HadamardRybczynskiTerminalVelocity(values[0], values[1], values[2], values[3], values[4], values[5])
	},
		values, stdDev, correlation, true, hadamardRybczynskiTerminalVelocityNames, hadamardRybczynskiTerminalVelocityRanges, hrVelocityCore)
}

var (
	hadamardRybczynskiTerminalVelocityNames  = []string{"diameter", "rho_particle", "rho_fluid", "mu", "mu_particle", "g"}
	hadamardRybczynskiTerminalVelocityRanges = [][2]float64{{0.0, math.Inf(1)}, {0.0, math.Inf(1)}, {0.0, math.Inf(1)}, {0.0, math.Inf(1)}, {0.0, math.Inf(1)}, {0.0, math.Inf(1)}}
)

// HaiderLevenspielShapeDragCoefficientU returns the first-order uncertainty of HaiderLevenspielShapeDragCoefficient; one Measured per input in plain argument order.
func HaiderLevenspielShapeDragCoefficientU[T Float](re Measured[T], sphericity Measured[T]) (Uncertain[T], error) {
	return measuredU(func() (T, error) { return HaiderLevenspielShapeDragCoefficient(re.Value, sphericity.Value) },
		[]Measured[T]{re, sphericity}, haiderLevenspielShapeDragCoefficientNames, haiderLevenspielShapeDragCoefficientRanges, hlCore)
}

// HaiderLevenspielShapeDragCoefficientPropagate returns the output and the full gradient; a nil correlation means identity.
func HaiderLevenspielShapeDragCoefficientPropagate[T Float](values, stdDev []T, correlation [][]T) (Propagated[T], error) {
	if len(values) != 2 {
		return Propagated[T]{}, &InvalidInputError{"propagate", "slices must have the same length"}
	}
	return runDual(func() (T, error) { return HaiderLevenspielShapeDragCoefficient(values[0], values[1]) },
		values, stdDev, correlation, true, haiderLevenspielShapeDragCoefficientNames, haiderLevenspielShapeDragCoefficientRanges, hlCore)
}

var (
	haiderLevenspielShapeDragCoefficientNames  = []string{"re", "sphericity"}
	haiderLevenspielShapeDragCoefficientRanges = [][2]float64{{0.0, 2.6e5}, {0.026, 1.0}}
)

// GanserDragCoefficientU returns the first-order uncertainty of GanserDragCoefficient; one Measured per input in plain argument order.
func GanserDragCoefficientU[T Float](re Measured[T], sphericity Measured[T]) (Uncertain[T], error) {
	return measuredU(func() (T, error) { return GanserDragCoefficient(re.Value, sphericity.Value) },
		[]Measured[T]{re, sphericity}, ganserDragCoefficientNames, ganserDragCoefficientRanges, ganserCore)
}

// GanserDragCoefficientPropagate returns the output and the full gradient; a nil correlation means identity.
func GanserDragCoefficientPropagate[T Float](values, stdDev []T, correlation [][]T) (Propagated[T], error) {
	if len(values) != 2 {
		return Propagated[T]{}, &InvalidInputError{"propagate", "slices must have the same length"}
	}
	return runDual(func() (T, error) { return GanserDragCoefficient(values[0], values[1]) },
		values, stdDev, correlation, true, ganserDragCoefficientNames, ganserDragCoefficientRanges, ganserCore)
}

var (
	ganserDragCoefficientNames  = []string{"re", "sphericity"}
	ganserDragCoefficientRanges = [][2]float64{{0.0, 1e5}, {0.1, 1.0}}
)

// HolzerSommerfeldDragCoefficientU returns the first-order uncertainty of HolzerSommerfeldDragCoefficient; one Measured per input in plain argument order.
func HolzerSommerfeldDragCoefficientU[T Float](re Measured[T], sphericity Measured[T], crosswiseSphericity Measured[T]) (Uncertain[T], error) {
	return measuredU(func() (T, error) {
		return HolzerSommerfeldDragCoefficient(re.Value, sphericity.Value, crosswiseSphericity.Value)
	},
		[]Measured[T]{re, sphericity, crosswiseSphericity}, holzerSommerfeldDragCoefficientNames, holzerSommerfeldDragCoefficientRanges, holzerCore)
}

// HolzerSommerfeldDragCoefficientPropagate returns the output and the full gradient; a nil correlation means identity.
func HolzerSommerfeldDragCoefficientPropagate[T Float](values, stdDev []T, correlation [][]T) (Propagated[T], error) {
	if len(values) != 3 {
		return Propagated[T]{}, &InvalidInputError{"propagate", "slices must have the same length"}
	}
	return runDual(func() (T, error) { return HolzerSommerfeldDragCoefficient(values[0], values[1], values[2]) },
		values, stdDev, correlation, true, holzerSommerfeldDragCoefficientNames, holzerSommerfeldDragCoefficientRanges, holzerCore)
}

var (
	holzerSommerfeldDragCoefficientNames  = []string{"re", "sphericity", "crosswise_sphericity"}
	holzerSommerfeldDragCoefficientRanges = [][2]float64{{0.0, 3e5}, {0.0, 1.0}, {0.0, 1.0}}
)

// TranCongDragCoefficientU returns the first-order uncertainty of TranCongDragCoefficient; one Measured per input in plain argument order.
func TranCongDragCoefficientU[T Float](re Measured[T], diameterRatio Measured[T], circularity Measured[T]) (Uncertain[T], error) {
	return measuredU(func() (T, error) { return TranCongDragCoefficient(re.Value, diameterRatio.Value, circularity.Value) },
		[]Measured[T]{re, diameterRatio, circularity}, tranCongDragCoefficientNames, tranCongDragCoefficientRanges, tranCongCore)
}

// TranCongDragCoefficientPropagate returns the output and the full gradient; a nil correlation means identity.
func TranCongDragCoefficientPropagate[T Float](values, stdDev []T, correlation [][]T) (Propagated[T], error) {
	if len(values) != 3 {
		return Propagated[T]{}, &InvalidInputError{"propagate", "slices must have the same length"}
	}
	return runDual(func() (T, error) { return TranCongDragCoefficient(values[0], values[1], values[2]) },
		values, stdDev, correlation, true, tranCongDragCoefficientNames, tranCongDragCoefficientRanges, tranCongCore)
}

var (
	tranCongDragCoefficientNames  = []string{"re", "diameter_ratio", "circularity"}
	tranCongDragCoefficientRanges = [][2]float64{{0.0, 1500.0}, {0.0, math.Inf(1)}, {0.0, 1.0}}
)
