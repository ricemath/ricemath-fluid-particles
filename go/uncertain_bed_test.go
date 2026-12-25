package fluidparticles

import "testing"

var bedCases = []multiCase{
	{
		"babu_minimum_fluidization_reynolds",
		func(v []float64) (float64, error) { return BabuMinimumFluidizationReynolds(v[0]) },
		func(m []Measured[float64]) (Uncertain[float64], error) { return BabuMinimumFluidizationReynoldsU(m[0]) },
		BabuMinimumFluidizationReynoldsPropagate[float64],
	},
	{
		"bed_height_at_voidage",
		func(v []float64) (float64, error) { return BedHeightAtVoidage(v[0], v[1], v[2]) },
		func(m []Measured[float64]) (Uncertain[float64], error) { return BedHeightAtVoidageU(m[0], m[1], m[2]) },
		BedHeightAtVoidagePropagate[float64],
	},
	{
		"bubble_drag_coefficient_tomiyama_clean",
		func(v []float64) (float64, error) { return BubbleDragCoefficientTomiyamaClean(v[0], v[1]) },
		func(m []Measured[float64]) (Uncertain[float64], error) {
			return BubbleDragCoefficientTomiyamaCleanU(m[0], m[1])
		},
		BubbleDragCoefficientTomiyamaCleanPropagate[float64],
	},
	{
		"bubble_drag_coefficient_tomiyama_contaminated",
		func(v []float64) (float64, error) { return BubbleDragCoefficientTomiyamaContaminated(v[0], v[1]) },
		func(m []Measured[float64]) (Uncertain[float64], error) {
			return BubbleDragCoefficientTomiyamaContaminatedU(m[0], m[1])
		},
		BubbleDragCoefficientTomiyamaContaminatedPropagate[float64],
	},
	{
		"chitester_minimum_fluidization_reynolds",
		func(v []float64) (float64, error) { return ChitesterMinimumFluidizationReynolds(v[0]) },
		func(m []Measured[float64]) (Uncertain[float64], error) {
			return ChitesterMinimumFluidizationReynoldsU(m[0])
		},
		ChitesterMinimumFluidizationReynoldsPropagate[float64],
	},
	{
		"davies_taylor_bubble_velocity",
		func(v []float64) (float64, error) { return DaviesTaylorBubbleVelocity(v[0], v[1]) },
		func(m []Measured[float64]) (Uncertain[float64], error) {
			return DaviesTaylorBubbleVelocityU(m[0], m[1])
		},
		DaviesTaylorBubbleVelocityPropagate[float64],
	},
	{
		"di_felice_wall_factor",
		func(v []float64) (float64, error) { return DiFeliceWallFactor(v[0], v[1]) },
		func(m []Measured[float64]) (Uncertain[float64], error) { return DiFeliceWallFactorU(m[0], m[1]) },
		DiFeliceWallFactorPropagate[float64],
	},
	{
		"distorted_drag_coefficient_ishii_zuber",
		func(v []float64) (float64, error) { return DistortedDragCoefficientIshiiZuber(v[0]) },
		func(m []Measured[float64]) (Uncertain[float64], error) {
			return DistortedDragCoefficientIshiiZuberU(m[0])
		},
		DistortedDragCoefficientIshiiZuberPropagate[float64],
	},
	{
		"eotvos_number",
		func(v []float64) (float64, error) { return EotvosNumber(v[0], v[1], v[2], v[3], v[4]) },
		func(m []Measured[float64]) (Uncertain[float64], error) {
			return EotvosNumberU(m[0], m[1], m[2], m[3], m[4])
		},
		EotvosNumberPropagate[float64],
	},
	{
		"ergun_minimum_fluidization_reynolds",
		func(v []float64) (float64, error) { return ErgunMinimumFluidizationReynolds(v[0], v[1], v[2]) },
		func(m []Measured[float64]) (Uncertain[float64], error) {
			return ErgunMinimumFluidizationReynoldsU(m[0], m[1], m[2])
		},
		ErgunMinimumFluidizationReynoldsPropagate[float64],
	},
	{
		"ergun_pressure_gradient",
		func(v []float64) (float64, error) { return ErgunPressureGradient(v[0], v[1], v[2], v[3], v[4]) },
		func(m []Measured[float64]) (Uncertain[float64], error) {
			return ErgunPressureGradientU(m[0], m[1], m[2], m[3], m[4])
		},
		ErgunPressureGradientPropagate[float64],
	},
	{
		"ergun_superficial_velocity",
		func(v []float64) (float64, error) { return ErgunSuperficialVelocity(v[0], v[1], v[2], v[3], v[4]) },
		func(m []Measured[float64]) (Uncertain[float64], error) {
			return ErgunSuperficialVelocityU(m[0], m[1], m[2], m[3], m[4])
		},
		ErgunSuperficialVelocityPropagate[float64],
	},
	{
		"expanded_bed_voidage",
		func(v []float64) (float64, error) { return ExpandedBedVoidage(v[0], v[1], v[2]) },
		func(m []Measured[float64]) (Uncertain[float64], error) { return ExpandedBedVoidageU(m[0], m[1], m[2]) },
		ExpandedBedVoidagePropagate[float64],
	},
	{
		"fluidized_bed_pressure_drop",
		func(v []float64) (float64, error) { return FluidizedBedPressureDrop(v[0], v[1], v[2], v[3], v[4]) },
		func(m []Measured[float64]) (Uncertain[float64], error) {
			return FluidizedBedPressureDropU(m[0], m[1], m[2], m[3], m[4])
		},
		FluidizedBedPressureDropPropagate[float64],
	},
	{
		"francis_wall_factor",
		func(v []float64) (float64, error) { return FrancisWallFactor(v[0]) },
		func(m []Measured[float64]) (Uncertain[float64], error) { return FrancisWallFactorU(m[0]) },
		FrancisWallFactorPropagate[float64],
	},
	{
		"garside_al_dibouni_exponent",
		func(v []float64) (float64, error) { return GarsideAlDibouniExponent(v[0]) },
		func(m []Measured[float64]) (Uncertain[float64], error) { return GarsideAlDibouniExponentU(m[0]) },
		GarsideAlDibouniExponentPropagate[float64],
	},
	{
		"grace_minimum_fluidization_reynolds",
		func(v []float64) (float64, error) { return GraceMinimumFluidizationReynolds(v[0]) },
		func(m []Measured[float64]) (Uncertain[float64], error) {
			return GraceMinimumFluidizationReynoldsU(m[0])
		},
		GraceMinimumFluidizationReynoldsPropagate[float64],
	},
	{
		"grace_terminal_velocity",
		func(v []float64) (float64, error) { return GraceTerminalVelocity(v[0], v[1], v[2], v[3], v[4], v[5]) },
		func(m []Measured[float64]) (Uncertain[float64], error) {
			return GraceTerminalVelocityU(m[0], m[1], m[2], m[3], m[4], m[5])
		},
		GraceTerminalVelocityPropagate[float64],
	},
	{
		"gravity_yield_number",
		func(v []float64) (float64, error) { return GravityYieldNumber(v[0], v[1], v[2], v[3], v[4]) },
		func(m []Measured[float64]) (Uncertain[float64], error) {
			return GravityYieldNumberU(m[0], m[1], m[2], m[3], m[4])
		},
		GravityYieldNumberPropagate[float64],
	},
	{
		"haberman_sayre_wall_factor",
		func(v []float64) (float64, error) { return HabermanSayreWallFactor(v[0]) },
		func(m []Measured[float64]) (Uncertain[float64], error) { return HabermanSayreWallFactorU(m[0]) },
		HabermanSayreWallFactorPropagate[float64],
	},
	{
		"hindered_settling_velocity",
		func(v []float64) (float64, error) { return HinderedSettlingVelocity(v[0], v[1], v[2]) },
		func(m []Measured[float64]) (Uncertain[float64], error) {
			return HinderedSettlingVelocityU(m[0], m[1], m[2])
		},
		HinderedSettlingVelocityPropagate[float64],
	},
	{
		"kozeny_carman_pressure_gradient",
		func(v []float64) (float64, error) { return KozenyCarmanPressureGradient(v[0], v[1], v[2], v[3], v[4]) },
		func(m []Measured[float64]) (Uncertain[float64], error) {
			return KozenyCarmanPressureGradientU(m[0], m[1], m[2], m[3], m[4])
		},
		KozenyCarmanPressureGradientPropagate[float64],
	},
	{
		"kta_pressure_gradient",
		func(v []float64) (float64, error) { return KtaPressureGradient(v[0], v[1], v[2], v[3], v[4]) },
		func(m []Measured[float64]) (Uncertain[float64], error) {
			return KtaPressureGradientU(m[0], m[1], m[2], m[3], m[4])
		},
		KtaPressureGradientPropagate[float64],
	},
}

func TestBedReferenceReplay(t *testing.T) { replayMulti(t, bedCases) }
