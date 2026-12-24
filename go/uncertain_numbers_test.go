package fluidparticles

import "testing"

var numberCases = []multiCase{
	{
		"particle_reynolds_number",
		func(v []float64) (float64, error) { return ParticleReynoldsNumber(v[0], v[1], v[2], v[3]) },
		func(m []Measured[float64]) (Uncertain[float64], error) {
			return ParticleReynoldsNumberU(m[0], m[1], m[2], m[3])
		},
		ParticleReynoldsNumberPropagate[float64],
	},
	{
		"packed_bed_reynolds_number",
		func(v []float64) (float64, error) { return PackedBedReynoldsNumber(v[0], v[1], v[2], v[3], v[4]) },
		func(m []Measured[float64]) (Uncertain[float64], error) {
			return PackedBedReynoldsNumberU(m[0], m[1], m[2], m[3], m[4])
		},
		PackedBedReynoldsNumberPropagate[float64],
	},
	{
		"archimedes_number",
		func(v []float64) (float64, error) { return ArchimedesNumber(v[0], v[1], v[2], v[3], v[4]) },
		func(m []Measured[float64]) (Uncertain[float64], error) {
			return ArchimedesNumberU(m[0], m[1], m[2], m[3], m[4])
		},
		ArchimedesNumberPropagate[float64],
	},
	{
		"dimensionless_diameter",
		func(v []float64) (float64, error) { return DimensionlessDiameter(v[0], v[1], v[2], v[3], v[4]) },
		func(m []Measured[float64]) (Uncertain[float64], error) {
			return DimensionlessDiameterU(m[0], m[1], m[2], m[3], m[4])
		},
		DimensionlessDiameterPropagate[float64],
	},
	{
		"dimensionless_velocity",
		func(v []float64) (float64, error) { return DimensionlessVelocity(v[0], v[1], v[2], v[3], v[4]) },
		func(m []Measured[float64]) (Uncertain[float64], error) {
			return DimensionlessVelocityU(m[0], m[1], m[2], m[3], m[4])
		},
		DimensionlessVelocityPropagate[float64],
	},
	{
		"stokes_number",
		func(v []float64) (float64, error) { return StokesNumber(v[0], v[1], v[2], v[3], v[4]) },
		func(m []Measured[float64]) (Uncertain[float64], error) {
			return StokesNumberU(m[0], m[1], m[2], m[3], m[4])
		},
		StokesNumberPropagate[float64],
	},
	{
		"ferguson_church_dimensionless_velocity",
		func(v []float64) (float64, error) { return FergusonChurchDimensionlessVelocity(v[0], v[1], v[2]) },
		func(m []Measured[float64]) (Uncertain[float64], error) {
			return FergusonChurchDimensionlessVelocityU(m[0], m[1], m[2])
		},
		FergusonChurchDimensionlessVelocityPropagate[float64],
	},
}

func TestNumbersReferenceReplay(t *testing.T) { replayMulti(t, numberCases) }
