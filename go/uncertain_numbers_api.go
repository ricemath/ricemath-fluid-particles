package fluidparticles

import "math"

// ParticleReynoldsNumberU returns the first-order uncertainty of ParticleReynoldsNumber; one Measured per input in plain argument order.
func ParticleReynoldsNumberU[T Float](velocity Measured[T], diameter Measured[T], rhoFluid Measured[T], mu Measured[T]) (Uncertain[T], error) {
	return measuredU(func() (T, error) {
		return ParticleReynoldsNumber(velocity.Value, diameter.Value, rhoFluid.Value, mu.Value)
	},
		[]Measured[T]{velocity, diameter, rhoFluid, mu}, ParticleReynoldsNumberNames, ParticleReynoldsNumberRanges, particleReynoldsCore)
}

// ParticleReynoldsNumberPropagate returns the output and the full gradient; a nil correlation means identity.
func ParticleReynoldsNumberPropagate[T Float](values, stdDev []T, correlation [][]T) (Propagated[T], error) {
	if len(values) != 4 {
		return Propagated[T]{}, &InvalidInputError{"propagate", "slices must have the same length"}
	}
	return runDual(func() (T, error) { return ParticleReynoldsNumber(values[0], values[1], values[2], values[3]) },
		values, stdDev, correlation, true, ParticleReynoldsNumberNames, ParticleReynoldsNumberRanges, particleReynoldsCore)
}

var (
	ParticleReynoldsNumberNames  = []string{"velocity", "diameter", "rho_fluid", "mu"}
	ParticleReynoldsNumberRanges = [][2]float64{{math.Inf(-1), math.Inf(1)}, {0.0, math.Inf(1)}, {0.0, math.Inf(1)}, {0.0, math.Inf(1)}}
)

// PackedBedReynoldsNumberU returns the first-order uncertainty of PackedBedReynoldsNumber; one Measured per input in plain argument order.
func PackedBedReynoldsNumberU[T Float](velocity Measured[T], diameter Measured[T], rhoFluid Measured[T], mu Measured[T], voidage Measured[T]) (Uncertain[T], error) {
	return measuredU(func() (T, error) {
		return PackedBedReynoldsNumber(velocity.Value, diameter.Value, rhoFluid.Value, mu.Value, voidage.Value)
	},
		[]Measured[T]{velocity, diameter, rhoFluid, mu, voidage}, PackedBedReynoldsNumberNames, PackedBedReynoldsNumberRanges, packedBedReynoldsCore)
}

// PackedBedReynoldsNumberPropagate returns the output and the full gradient; a nil correlation means identity.
func PackedBedReynoldsNumberPropagate[T Float](values, stdDev []T, correlation [][]T) (Propagated[T], error) {
	if len(values) != 5 {
		return Propagated[T]{}, &InvalidInputError{"propagate", "slices must have the same length"}
	}
	return runDual(func() (T, error) {
		return PackedBedReynoldsNumber(values[0], values[1], values[2], values[3], values[4])
	},
		values, stdDev, correlation, true, PackedBedReynoldsNumberNames, PackedBedReynoldsNumberRanges, packedBedReynoldsCore)
}

var (
	PackedBedReynoldsNumberNames  = []string{"velocity", "diameter", "rho_fluid", "mu", "voidage"}
	PackedBedReynoldsNumberRanges = [][2]float64{{math.Inf(-1), math.Inf(1)}, {0.0, math.Inf(1)}, {0.0, math.Inf(1)}, {0.0, math.Inf(1)}, {0.0, 1.0}}
)

// ArchimedesNumberU returns the first-order uncertainty of ArchimedesNumber; one Measured per input in plain argument order.
func ArchimedesNumberU[T Float](diameter Measured[T], rhoParticle Measured[T], rhoFluid Measured[T], mu Measured[T], g Measured[T]) (Uncertain[T], error) {
	return measuredU(func() (T, error) {
		return ArchimedesNumber(diameter.Value, rhoParticle.Value, rhoFluid.Value, mu.Value, g.Value)
	},
		[]Measured[T]{diameter, rhoParticle, rhoFluid, mu, g}, ArchimedesNumberNames, ArchimedesNumberRanges, archimedesCore)
}

// ArchimedesNumberPropagate returns the output and the full gradient; a nil correlation means identity.
func ArchimedesNumberPropagate[T Float](values, stdDev []T, correlation [][]T) (Propagated[T], error) {
	if len(values) != 5 {
		return Propagated[T]{}, &InvalidInputError{"propagate", "slices must have the same length"}
	}
	return runDual(func() (T, error) { return ArchimedesNumber(values[0], values[1], values[2], values[3], values[4]) },
		values, stdDev, correlation, true, ArchimedesNumberNames, ArchimedesNumberRanges, archimedesCore)
}

var (
	ArchimedesNumberNames  = []string{"diameter", "rho_particle", "rho_fluid", "mu", "g"}
	ArchimedesNumberRanges = [][2]float64{{0.0, math.Inf(1)}, {0.0, math.Inf(1)}, {0.0, math.Inf(1)}, {0.0, math.Inf(1)}, {0.0, math.Inf(1)}}
)

// DimensionlessDiameterU returns the first-order uncertainty of DimensionlessDiameter; one Measured per input in plain argument order.
func DimensionlessDiameterU[T Float](diameter Measured[T], rhoParticle Measured[T], rhoFluid Measured[T], mu Measured[T], g Measured[T]) (Uncertain[T], error) {
	return measuredU(func() (T, error) {
		return DimensionlessDiameter(diameter.Value, rhoParticle.Value, rhoFluid.Value, mu.Value, g.Value)
	},
		[]Measured[T]{diameter, rhoParticle, rhoFluid, mu, g}, DimensionlessDiameterNames, DimensionlessDiameterRanges, dimensionlessDiameterCore)
}

// DimensionlessDiameterPropagate returns the output and the full gradient; a nil correlation means identity.
func DimensionlessDiameterPropagate[T Float](values, stdDev []T, correlation [][]T) (Propagated[T], error) {
	if len(values) != 5 {
		return Propagated[T]{}, &InvalidInputError{"propagate", "slices must have the same length"}
	}
	return runDual(func() (T, error) { return DimensionlessDiameter(values[0], values[1], values[2], values[3], values[4]) },
		values, stdDev, correlation, true, DimensionlessDiameterNames, DimensionlessDiameterRanges, dimensionlessDiameterCore)
}

var (
	DimensionlessDiameterNames  = []string{"diameter", "rho_particle", "rho_fluid", "mu", "g"}
	DimensionlessDiameterRanges = [][2]float64{{0.0, math.Inf(1)}, {0.0, math.Inf(1)}, {0.0, math.Inf(1)}, {0.0, math.Inf(1)}, {0.0, math.Inf(1)}}
)

// DimensionlessVelocityU returns the first-order uncertainty of DimensionlessVelocity; one Measured per input in plain argument order.
func DimensionlessVelocityU[T Float](velocity Measured[T], rhoParticle Measured[T], rhoFluid Measured[T], mu Measured[T], g Measured[T]) (Uncertain[T], error) {
	return measuredU(func() (T, error) {
		return DimensionlessVelocity(velocity.Value, rhoParticle.Value, rhoFluid.Value, mu.Value, g.Value)
	},
		[]Measured[T]{velocity, rhoParticle, rhoFluid, mu, g}, DimensionlessVelocityNames, DimensionlessVelocityRanges, dimensionlessVelocityCore)
}

// DimensionlessVelocityPropagate returns the output and the full gradient; a nil correlation means identity.
func DimensionlessVelocityPropagate[T Float](values, stdDev []T, correlation [][]T) (Propagated[T], error) {
	if len(values) != 5 {
		return Propagated[T]{}, &InvalidInputError{"propagate", "slices must have the same length"}
	}
	return runDual(func() (T, error) { return DimensionlessVelocity(values[0], values[1], values[2], values[3], values[4]) },
		values, stdDev, correlation, true, DimensionlessVelocityNames, DimensionlessVelocityRanges, dimensionlessVelocityCore)
}

var (
	DimensionlessVelocityNames  = []string{"velocity", "rho_particle", "rho_fluid", "mu", "g"}
	DimensionlessVelocityRanges = [][2]float64{{math.Inf(-1), math.Inf(1)}, {0.0, math.Inf(1)}, {0.0, math.Inf(1)}, {0.0, math.Inf(1)}, {0.0, math.Inf(1)}}
)

// StokesNumberU returns the first-order uncertainty of StokesNumber; one Measured per input in plain argument order.
func StokesNumberU[T Float](velocity Measured[T], diameter Measured[T], rhoParticle Measured[T], mu Measured[T], length Measured[T]) (Uncertain[T], error) {
	return measuredU(func() (T, error) {
		return StokesNumber(velocity.Value, diameter.Value, rhoParticle.Value, mu.Value, length.Value)
	},
		[]Measured[T]{velocity, diameter, rhoParticle, mu, length}, StokesNumberNames, StokesNumberRanges, stokesNumberCore)
}

// StokesNumberPropagate returns the output and the full gradient; a nil correlation means identity.
func StokesNumberPropagate[T Float](values, stdDev []T, correlation [][]T) (Propagated[T], error) {
	if len(values) != 5 {
		return Propagated[T]{}, &InvalidInputError{"propagate", "slices must have the same length"}
	}
	return runDual(func() (T, error) { return StokesNumber(values[0], values[1], values[2], values[3], values[4]) },
		values, stdDev, correlation, true, StokesNumberNames, StokesNumberRanges, stokesNumberCore)
}

var (
	StokesNumberNames  = []string{"velocity", "diameter", "rho_particle", "mu", "length"}
	StokesNumberRanges = [][2]float64{{math.Inf(-1), math.Inf(1)}, {0.0, math.Inf(1)}, {0.0, math.Inf(1)}, {0.0, math.Inf(1)}, {0.0, math.Inf(1)}}
)

// FergusonChurchDimensionlessVelocityU returns the first-order uncertainty of FergusonChurchDimensionlessVelocity; one Measured per input in plain argument order.
func FergusonChurchDimensionlessVelocityU[T Float](dStar Measured[T], c1 Measured[T], c2 Measured[T]) (Uncertain[T], error) {
	return measuredU(func() (T, error) { return FergusonChurchDimensionlessVelocity(dStar.Value, c1.Value, c2.Value) },
		[]Measured[T]{dStar, c1, c2}, FergusonChurchDimensionlessVelocityNames, FergusonChurchDimensionlessVelocityRanges, fergusonChurchCore)
}

// FergusonChurchDimensionlessVelocityPropagate returns the output and the full gradient; a nil correlation means identity.
func FergusonChurchDimensionlessVelocityPropagate[T Float](values, stdDev []T, correlation [][]T) (Propagated[T], error) {
	if len(values) != 3 {
		return Propagated[T]{}, &InvalidInputError{"propagate", "slices must have the same length"}
	}
	return runDual(func() (T, error) { return FergusonChurchDimensionlessVelocity(values[0], values[1], values[2]) },
		values, stdDev, correlation, true, FergusonChurchDimensionlessVelocityNames, FergusonChurchDimensionlessVelocityRanges, fergusonChurchCore)
}

var (
	FergusonChurchDimensionlessVelocityNames  = []string{"d_star", "c1", "c2"}
	FergusonChurchDimensionlessVelocityRanges = [][2]float64{{0.0, math.Inf(1)}, {0.0, math.Inf(1)}, {0.0, math.Inf(1)}}
)
