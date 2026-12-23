package fluidparticles

import (
	"io/fs"
	"regexp"
	"strings"
	"testing"
)

// Given generated fixtures, when both widths replay, then O/X/P, variants and named errors pass.
func lawTransientReplay[T Float](t *testing.T) {
	for i, name := range strings.Fields("drag_coefficient settling_velocity stokes_relaxation_time stokes_transient_velocity stokes_transient_distance") {
		r := replay(t, replayData[T](t, name), name, func(v string, a []T) (T, error) {
			switch i {
			case 0:
				return DragCoefficient(fixtureLaw[T](t, v), a[0])
			case 1:
				return SettlingVelocity(fixtureLaw[T](t, v), a[0], a[1], a[2], a[3], a[4])
			case 2:
				return StokesRelaxationTime(a[0], a[1], a[2])
			case 3:
				return StokesTransientVelocity(a[0], a[1], a[2], a[3])
			default:
				return StokesTransientDistance(a[0], a[1], a[2], a[3])
			}
		})
		want := [][2]int{{76, 14}, {68, 26}, {24, 12}, {117, 13}, {117, 13}}[i]
		if i == 3 && is32[T]() {
			want[0] = 115
		}
		require(t, r.rows == want[0] && r.errorRows == want[1], name, r)
		t.Logf("%s f32=%v: %+v", name, is32[T](), r)
	}
}

func TestDragLawEveryFixtureVariantStokesRelaxationTimeStokesTransientVelocityStokesTransientDistanceReplay(t *testing.T) {
	lawTransientReplay[float64](t)
	lawTransientReplay[float32](t)
}

func TestStokesTransientVelocityStokesTransientDistanceNamedErrors(t *testing.T) {
	for _, f := range []func(float64, float64, float64, float64) (float64, error){StokesTransientVelocity[float64], StokesTransientDistance[float64]} {
		_, timeErr := f(-1, 1, 0, 0)
		_, tauErr := f(0, 0, 0, 0)
		require(t, isError("InvalidInput:time", timeErr) && isError("InvalidInput:tau", tauErr), timeErr, tauErr)
	}
}

// Given the public Rust functions, when compared with Go function values, then the sets are equal.
func TestEveryRustFunctionHasAGoFunction(t *testing.T) {
	ports := map[string]any{
		"ceylan_drag_coefficient":                    CeylanDragCoefficient[float64],
		"hadamard_rybczynski_factor":                 HadamardRybczynskiFactor[float64],
		"hadamard_rybczynski_drag_coefficient":       HadamardRybczynskiDragCoefficient[float64],
		"hadamard_rybczynski_terminal_velocity":      HadamardRybczynskiTerminalVelocity[float64],
		"wen_yu_voidage_inertial":                    WenYuVoidageInertial[float64],
		"wen_yu_voidage_viscous":                     WenYuVoidageViscous[float64],
		"fluidized_bed_pressure_drop":                FluidizedBedPressureDrop[float64],
		"bed_height_at_voidage":                      BedHeightAtVoidage[float64],
		"ergun_minimum_fluidization_reynolds":        ErgunMinimumFluidizationReynolds[float64],
		"wen_yu_minimum_fluidization_reynolds":       WenYuMinimumFluidizationReynolds[float64],
		"chitester_minimum_fluidization_reynolds":    ChitesterMinimumFluidizationReynolds[float64],
		"grace_minimum_fluidization_reynolds":        GraceMinimumFluidizationReynolds[float64],
		"richardson_minimum_fluidization_reynolds":   RichardsonMinimumFluidizationReynolds[float64],
		"saxena_vogel_minimum_fluidization_reynolds": SaxenaVogelMinimumFluidizationReynolds[float64],
		"babu_minimum_fluidization_reynolds":         BabuMinimumFluidizationReynolds[float64],
		"thonglimp_minimum_fluidization_reynolds":    ThonglimpMinimumFluidizationReynolds[float64],
		"richardson_zaki_exponent":                   RichardsonZakiExponent[float64],
		"garside_al_dibouni_exponent":                GarsideAlDibouniExponent[float64],
		"rowe_exponent":                              RoweExponent[float64],
		"hindered_settling_velocity":                 HinderedSettlingVelocity[float64],
		"expanded_bed_voidage":                       ExpandedBedVoidage[float64],
		"francis_wall_factor":                        FrancisWallFactor[float64],
		"haberman_sayre_wall_factor":                 HabermanSayreWallFactor[float64],
		"munroe_wall_factor":                         MunroeWallFactor[float64],
		"di_felice_wall_factor":                      DiFeliceWallFactor[float64],
		"drag_coefficient":                           DragCoefficient[float64],
		"settling_velocity":                          SettlingVelocity[float64],
		"terminal_reynolds_number":                   TerminalReynoldsNumber[float64],
		"terminal_velocity":                          TerminalVelocity[float64],
		"stokes_terminal_velocity":                   StokesTerminalVelocity[float64],
		"stokes_relaxation_time":                     StokesRelaxationTime[float64],
		"stokes_transient_velocity":                  StokesTransientVelocity[float64],
		"stokes_transient_distance":                  StokesTransientDistance[float64],
	}
	for _, c := range lawCases[float64]() {
		ports[c.name+"_drag_coefficient"] = c.direct
	}
	for _, c := range append(numberFunctions[float64](), bedFunctions[float64]()...) {
		ports[c.name] = c.call
	}
	require(t, len(ports) == 62, len(ports))
	found := make(map[string]bool)
	pattern := regexp.MustCompile(`(?m)^pub fn ([a-z_]+)`)
	for _, module := range strings.Fields("drag_basic drag_curve drag_shape drag_simple fluidization hindered law numbers packed_bed terminal transient") {
		data, e := fs.ReadFile(repoDir(t, "src"), module+".rs")
		require(t, e == nil, e)
		source, _, _ := strings.Cut(string(data), "#[cfg(test)]")
		for _, match := range pattern.FindAllStringSubmatch(source, -1) {
			name := match[1]
			if strings.HasSuffix(name, "_u") || strings.HasSuffix(name, "_propagate") {
				continue // uncertain forms: the Go port is a later row
			}
			found[name] = true
			require(t, ports[name] != nil, "missing Go port", name)
		}
	}
	for name := range ports {
		require(t, found[name], "missing Rust function", name)
	}
}
