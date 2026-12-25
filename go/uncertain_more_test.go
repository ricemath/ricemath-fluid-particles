package fluidparticles

import (
	"errors"
	"math"
	"testing"
)

var moreCases = []multiCase{
	{
		"morton_number",
		func(v []float64) (float64, error) { return MortonNumber(v[0], v[1], v[2], v[3], v[4]) },
		func(m []Measured[float64]) (Uncertain[float64], error) {
			return MortonNumberU(m[0], m[1], m[2], m[3], m[4])
		},
		MortonNumberPropagate[float64],
	},
	{
		"mendelson_bubble_velocity",
		func(v []float64) (float64, error) { return MendelsonBubbleVelocity(v[0], v[1], v[2], v[3]) },
		func(m []Measured[float64]) (Uncertain[float64], error) {
			return MendelsonBubbleVelocityU(m[0], m[1], m[2], m[3])
		},
		MendelsonBubbleVelocityPropagate[float64],
	},
	{
		"munroe_wall_factor",
		func(v []float64) (float64, error) { return MunroeWallFactor(v[0]) },
		func(m []Measured[float64]) (Uncertain[float64], error) { return MunroeWallFactorU(m[0]) },
		MunroeWallFactorPropagate[float64],
	},
	{
		"power_law_particle_reynolds_number",
		func(v []float64) (float64, error) {
			return PowerLawParticleReynoldsNumber(v[0], v[1], v[2], v[3], v[4])
		},
		func(m []Measured[float64]) (Uncertain[float64], error) {
			return PowerLawParticleReynoldsNumberU(m[0], m[1], m[2], m[3], m[4])
		},
		PowerLawParticleReynoldsNumberPropagate[float64],
	},
	{
		"power_law_drag_coefficient_amu",
		func(v []float64) (float64, error) { return PowerLawDragCoefficientAMU(v[0], v[1]) },
		func(m []Measured[float64]) (Uncertain[float64], error) {
			return PowerLawDragCoefficientAMUU(m[0], m[1])
		},
		PowerLawDragCoefficientAMUPropagate[float64],
	},
	{
		"power_law_drag_coefficient_kmy",
		func(v []float64) (float64, error) { return PowerLawDragCoefficientKMY(v[0], v[1]) },
		func(m []Measured[float64]) (Uncertain[float64], error) {
			return PowerLawDragCoefficientKMYU(m[0], m[1])
		},
		PowerLawDragCoefficientKMYPropagate[float64],
	},
	{
		"power_law_terminal_velocity_amu",
		func(v []float64) (float64, error) {
			return PowerLawTerminalVelocityAMU(v[0], v[1], v[2], v[3], v[4], v[5])
		},
		func(m []Measured[float64]) (Uncertain[float64], error) {
			return PowerLawTerminalVelocityAMUU(m[0], m[1], m[2], m[3], m[4], m[5])
		},
		PowerLawTerminalVelocityAMUPropagate[float64],
	},
	{
		"power_law_terminal_velocity_kmy",
		func(v []float64) (float64, error) {
			return PowerLawTerminalVelocityKMY(v[0], v[1], v[2], v[3], v[4], v[5])
		},
		func(m []Measured[float64]) (Uncertain[float64], error) {
			return PowerLawTerminalVelocityKMYU(m[0], m[1], m[2], m[3], m[4], m[5])
		},
		PowerLawTerminalVelocityKMYPropagate[float64],
	},
	{
		"random_bed_voidage_jeschar",
		func(v []float64) (float64, error) { return RandomBedVoidageJeschar(v[0]) },
		func(m []Measured[float64]) (Uncertain[float64], error) { return RandomBedVoidageJescharU(m[0]) },
		RandomBedVoidageJescharPropagate[float64],
	},
	{
		"random_bed_voidage_dixon",
		func(v []float64) (float64, error) { return RandomBedVoidageDixon(v[0]) },
		func(m []Measured[float64]) (Uncertain[float64], error) { return RandomBedVoidageDixonU(m[0]) },
		RandomBedVoidageDixonPropagate[float64],
	},
	{
		"richardson_minimum_fluidization_reynolds",
		func(v []float64) (float64, error) { return RichardsonMinimumFluidizationReynolds(v[0]) },
		func(m []Measured[float64]) (Uncertain[float64], error) {
			return RichardsonMinimumFluidizationReynoldsU(m[0])
		},
		RichardsonMinimumFluidizationReynoldsPropagate[float64],
	},
	{
		"saxena_vogel_minimum_fluidization_reynolds",
		func(v []float64) (float64, error) { return SaxenaVogelMinimumFluidizationReynolds(v[0]) },
		func(m []Measured[float64]) (Uncertain[float64], error) {
			return SaxenaVogelMinimumFluidizationReynoldsU(m[0])
		},
		SaxenaVogelMinimumFluidizationReynoldsPropagate[float64],
	},
	{
		"thonglimp_minimum_fluidization_reynolds",
		func(v []float64) (float64, error) { return ThonglimpMinimumFluidizationReynolds(v[0]) },
		func(m []Measured[float64]) (Uncertain[float64], error) {
			return ThonglimpMinimumFluidizationReynoldsU(m[0])
		},
		ThonglimpMinimumFluidizationReynoldsPropagate[float64],
	},
	{
		"wen_yu_minimum_fluidization_reynolds",
		func(v []float64) (float64, error) { return WenYuMinimumFluidizationReynolds(v[0]) },
		func(m []Measured[float64]) (Uncertain[float64], error) {
			return WenYuMinimumFluidizationReynoldsU(m[0])
		},
		WenYuMinimumFluidizationReynoldsPropagate[float64],
	},
	{
		"wen_yu_voidage_inertial",
		func(v []float64) (float64, error) { return WenYuVoidageInertial(v[0]) },
		func(m []Measured[float64]) (Uncertain[float64], error) { return WenYuVoidageInertialU(m[0]) },
		WenYuVoidageInertialPropagate[float64],
	},
	{
		"wen_yu_voidage_viscous",
		func(v []float64) (float64, error) { return WenYuVoidageViscous(v[0]) },
		func(m []Measured[float64]) (Uncertain[float64], error) { return WenYuVoidageViscousU(m[0]) },
		WenYuVoidageViscousPropagate[float64],
	},
	{
		"richardson_zaki_exponent",
		func(v []float64) (float64, error) { return RichardsonZakiExponent(v[0], v[1]) },
		func(m []Measured[float64]) (Uncertain[float64], error) { return RichardsonZakiExponentU(m[0], m[1]) },
		RichardsonZakiExponentPropagate[float64],
	},
	{
		"rowe_exponent",
		func(v []float64) (float64, error) { return RoweExponent(v[0]) },
		func(m []Measured[float64]) (Uncertain[float64], error) { return RoweExponentU(m[0]) },
		RoweExponentPropagate[float64],
	},
	{
		"stokes_terminal_velocity",
		func(v []float64) (float64, error) { return StokesTerminalVelocity(v[0], v[1], v[2], v[3], v[4]) },
		func(m []Measured[float64]) (Uncertain[float64], error) {
			return StokesTerminalVelocityU(m[0], m[1], m[2], m[3], m[4])
		},
		StokesTerminalVelocityPropagate[float64],
	},
	{
		"stokes_relaxation_time",
		func(v []float64) (float64, error) { return StokesRelaxationTime(v[0], v[1], v[2]) },
		func(m []Measured[float64]) (Uncertain[float64], error) {
			return StokesRelaxationTimeU(m[0], m[1], m[2])
		},
		StokesRelaxationTimePropagate[float64],
	},
	{
		"stokes_transient_velocity",
		func(v []float64) (float64, error) { return StokesTransientVelocity(v[0], v[1], v[2], v[3]) },
		func(m []Measured[float64]) (Uncertain[float64], error) {
			return StokesTransientVelocityU(m[0], m[1], m[2], m[3])
		},
		StokesTransientVelocityPropagate[float64],
	},
	{
		"stokes_transient_distance",
		func(v []float64) (float64, error) { return StokesTransientDistance(v[0], v[1], v[2], v[3]) },
		func(m []Measured[float64]) (Uncertain[float64], error) {
			return StokesTransientDistanceU(m[0], m[1], m[2], m[3])
		},
		StokesTransientDistancePropagate[float64],
	},
}

func TestMoreReferenceReplay(t *testing.T) { replayMulti(t, moreCases) }
