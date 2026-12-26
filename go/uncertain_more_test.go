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

// A correlated case: the variance is g' C g with the full gradient, not the sum of squares.
func TestMoreCorrelated(t *testing.T) {
	v := []float64{1e-4, 2500, 1000, 1e-3, 9.81}
	s := []float64{1e-6, 25, 10, 1e-5, 0.01}
	rho := 0.5
	c := [][]float64{{1, 0, 0, 0, 0}, {0, 1, rho, 0, 0}, {0, rho, 1, 0, 0}, {0, 0, 0, 1, 0}, {0, 0, 0, 0, 1}}
	p, err := StokesTerminalVelocityPropagate(v, s, c)
	if err != nil {
		t.Fatal(err)
	}
	q, err := StokesTerminalVelocityPropagate(v, s, nil)
	if err != nil {
		t.Fatal(err)
	}
	g := p.Gradient
	sum := 0.0
	for i := range g {
		sum += g[i] * g[i] * s[i] * s[i]
	}
	cross := 2 * rho * g[1] * g[2] * s[1] * s[2]
	want := math.Sqrt(sum + cross)
	if math.Abs(p.Output.StdDev-want) > 1e-12*want || math.Abs(q.Output.StdDev-math.Sqrt(sum)) > 1e-12*want {
		t.Fatalf("got %v %v want %v %v", p.Output.StdDev, q.Output.StdDev, want, math.Sqrt(sum))
	}
	if p.Output.StdDev == q.Output.StdDev {
		t.Fatal("correlation had no effect")
	}
}

// The Richardson-Zaki exponent keeps the seam rule: a warning at the wall-ratio limit, unavailable across a jump.
func TestMoreSeam(t *testing.T) {
	u, err := RichardsonZakiExponentU(Exact(5.0), Measured[float64]{0.98, 0.02})
	if err != nil || u.Warning == nil || u.Warning.Kind != WarningNearLimit || u.Warning.Input != "wall_ratio" {
		t.Fatalf("%v %v", u, err)
	}
	plain, plainErr := RichardsonZakiExponent(5.0, 0.98)
	if plainErr != nil {
		t.Fatal(plainErr)
	}
	if math.Float64bits(u.Value) != math.Float64bits(plain) {
		t.Fatal("seam value bits differ")
	}
	far, err := RichardsonZakiExponentU(Measured[float64]{5.0, 0.01}, Exact(0.1))
	if err != nil || far.Warning != nil {
		t.Fatalf("%v %v", far, err)
	}
	// A jump across the seam at Re = 1 (and the small step at 500) is unavailable, as in the Rust core.
	_, err = RichardsonZakiExponentU(Measured[float64]{1.0, 0.0001}, Exact(0.1))
	var un *UnavailableError
	if !errors.As(err, &un) {
		t.Fatalf("jump seam: %v", err)
	}
}

// Near a limit the result warns; the density difference at zero is unavailable.
func TestMoreNearLimitAndUnavailable(t *testing.T) {
	u, err := RandomBedVoidageJescharU(Measured[float64]{0.49, 0.01})
	if err != nil || u.Warning == nil || u.Warning.Input != "diameter_ratio" {
		t.Fatalf("%v %v", u, err)
	}
	u, err = StokesTerminalVelocityU(Measured[float64]{1.06e-4, 1e-6}, Exact(2500.0), Exact(1000.0), Exact(1e-3), Exact(9.81))
	if err != nil || u.Warning == nil || u.Warning.Input != "diameter" {
		t.Fatalf("stokes near the Re limit: %v %v", u, err)
	}
	var un *UnavailableError
	_, err = MortonNumberU(Measured[float64]{1000.5, 1.0}, Measured[float64]{1000.0, 1.0}, Exact(1e-3), Exact(0.07), Exact(9.81))
	if !errors.As(err, &un) {
		t.Fatalf("density difference: %v", err)
	}
	if _, err = PowerLawParticleReynoldsNumberU(Measured[float64]{0.001, 0.01}, Exact(1e-3), Exact(1000.0), Exact(1.0), Exact(1.0)); !errors.As(err, &un) {
		t.Fatalf("velocity near zero: %v", err)
	}
}

// The plain call is not changed: errors keep their types.
func TestMorePlainUnchanged(t *testing.T) {
	var in *InvalidInputError
	if _, err := MortonNumber(-1.0, 1.0, 1.0, 1.0, 1.0); !errors.As(err, &in) {
		t.Fatal(err)
	}
	if _, err := MunroeWallFactor(1.5); err == nil {
		t.Fatal("wall ratio above 1 accepted")
	}
	if _, err := MunroeWallFactorU(Exact(1.5)); err == nil {
		t.Fatal("U accepted a plain error input")
	}
}
