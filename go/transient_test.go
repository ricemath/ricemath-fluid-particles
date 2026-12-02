package fluidparticles

import (
	"os"
	"path/filepath"
	"regexp"
	"strings"
	"testing"
)

func transientReplay[T Float](t *testing.T) {
	r := replay1[T](t, "stokes_relaxation_time", StokesRelaxationTime[T])
	require(t, r.rows == 24 && r.errorRows == 12, r)
	t.Logf("stokes_relaxation_time f32=%v: %+v", is32[T](), r)
	for i, f := range []func(T, T, T, T) (T, error){StokesTransientVelocity[T], StokesTransientDistance[T]} {
		name := []string{"stokes_transient_velocity", "stokes_transient_distance"}[i]
		r = replay1[T](t, name, f)
		want := 117
		if i == 0 && is32[T]() {
			want = 115
		}
		require(t, r.rows == want && r.errorRows == 13, r)
		t.Logf("%s f32=%v: %+v", name, is32[T](), r)
	}
}

// Given the generated transient rows, when both widths replay, then all O/X/P checks pass.
func TestStokesRelaxationTimeStokesTransientVelocityStokesTransientDistanceReplay(t *testing.T) {
	transientReplay[float64](t)
	transientReplay[float32](t)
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
		data, e := os.ReadFile(filepath.Clean("../src/" + module + ".rs"))
		require(t, e == nil, e)
		source, _, _ := strings.Cut(string(data), "#[cfg(test)]")
		for _, match := range pattern.FindAllStringSubmatch(source, -1) {
			name := match[1]
			found[name] = true
			require(t, ports[name] != nil, "missing Go port", name)
		}
	}
	for name := range ports {
		require(t, found[name], "missing Rust function", name)
	}
}
