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

// pendingGo lists the Rust uncertain forms that Go does not have yet. The Go row for uncertain
// numbers empties it.
var pendingGo = []string{
	"almedeij_drag_coefficient_propagate",
	"almedeij_drag_coefficient_u",
	"archimedes_number_propagate",
	"archimedes_number_u",
	"babu_minimum_fluidization_reynolds_propagate",
	"babu_minimum_fluidization_reynolds_u",
	"bed_height_at_voidage_propagate",
	"bed_height_at_voidage_u",
	"ceylan_drag_coefficient_propagate",
	"ceylan_drag_coefficient_u",
	"cheng_drag_coefficient_propagate",
	"cheng_drag_coefficient_u",
	"chitester_minimum_fluidization_reynolds_propagate",
	"chitester_minimum_fluidization_reynolds_u",
	"clift_gauvin_drag_coefficient_propagate",
	"clift_gauvin_drag_coefficient_u",
	"di_felice_wall_factor_propagate",
	"di_felice_wall_factor_u",
	"dimensionless_diameter_propagate",
	"dimensionless_diameter_u",
	"dimensionless_velocity_propagate",
	"dimensionless_velocity_u",
	"engelund_hansen_drag_coefficient_propagate",
	"engelund_hansen_drag_coefficient_u",
	"ergun_minimum_fluidization_reynolds_propagate",
	"ergun_minimum_fluidization_reynolds_u",
	"ergun_pressure_gradient_propagate",
	"ergun_pressure_gradient_u",
	"ergun_superficial_velocity_propagate",
	"ergun_superficial_velocity_u",
	"expanded_bed_voidage_propagate",
	"expanded_bed_voidage_u",
	"ferguson_church_dimensionless_velocity_propagate",
	"ferguson_church_dimensionless_velocity_u",
	"fluidized_bed_pressure_drop_propagate",
	"fluidized_bed_pressure_drop_u",
	"francis_wall_factor_propagate",
	"francis_wall_factor_u",
	"garside_al_dibouni_exponent_propagate",
	"garside_al_dibouni_exponent_u",
	"grace_minimum_fluidization_reynolds_propagate",
	"grace_minimum_fluidization_reynolds_u",
	"graf_drag_coefficient_propagate",
	"graf_drag_coefficient_u",
	"haberman_sayre_wall_factor_propagate",
	"haberman_sayre_wall_factor_u",
	"haider_levenspiel_drag_coefficient_propagate",
	"haider_levenspiel_drag_coefficient_u",
	"hindered_settling_velocity_propagate",
	"hindered_settling_velocity_u",
	"khan_richardson_drag_coefficient_propagate",
	"khan_richardson_drag_coefficient_u",
	"kozeny_carman_pressure_gradient_propagate",
	"kozeny_carman_pressure_gradient_u",
	"kta_pressure_gradient_propagate",
	"kta_pressure_gradient_u",
	"mikhailov_freire_drag_coefficient_propagate",
	"mikhailov_freire_drag_coefficient_u",
	"morrison_drag_coefficient_propagate",
	"morrison_drag_coefficient_u",
	"munroe_wall_factor_propagate",
	"munroe_wall_factor_u",
	"oseen_drag_coefficient_propagate",
	"oseen_drag_coefficient_u",
	"packed_bed_reynolds_number_propagate",
	"packed_bed_reynolds_number_u",
	"particle_reynolds_number_propagate",
	"particle_reynolds_number_u",
	"richardson_minimum_fluidization_reynolds_propagate",
	"richardson_minimum_fluidization_reynolds_u",
	"richardson_zaki_exponent_propagate",
	"richardson_zaki_exponent_u",
	"rouse_drag_coefficient_propagate",
	"rouse_drag_coefficient_u",
	"rowe_exponent_propagate",
	"rowe_exponent_u",
	"saxena_vogel_minimum_fluidization_reynolds_propagate",
	"saxena_vogel_minimum_fluidization_reynolds_u",
	"schiller_naumann_drag_coefficient_propagate",
	"schiller_naumann_drag_coefficient_u",
	"stokes_drag_coefficient_propagate",
	"stokes_drag_coefficient_u",
	"stokes_number_propagate",
	"stokes_number_u",
	"stokes_terminal_velocity_propagate",
	"stokes_terminal_velocity_u",
	"swamee_ojha_drag_coefficient_propagate",
	"swamee_ojha_drag_coefficient_u",
	"thonglimp_minimum_fluidization_reynolds_propagate",
	"thonglimp_minimum_fluidization_reynolds_u",
	"wen_yu_minimum_fluidization_reynolds_propagate",
	"wen_yu_minimum_fluidization_reynolds_u",
	"wen_yu_voidage_inertial_propagate",
	"wen_yu_voidage_inertial_u",
	"wen_yu_voidage_viscous_propagate",
	"wen_yu_voidage_viscous_u",
	// Part 5: drag_shape and transient.
	"ganser_drag_coefficient_propagate",
	"ganser_drag_coefficient_u",
	"hadamard_rybczynski_drag_coefficient_propagate",
	"hadamard_rybczynski_drag_coefficient_u",
	"hadamard_rybczynski_factor_propagate",
	"hadamard_rybczynski_factor_u",
	"hadamard_rybczynski_terminal_velocity_propagate",
	"hadamard_rybczynski_terminal_velocity_u",
	"haider_levenspiel_shape_drag_coefficient_propagate",
	"haider_levenspiel_shape_drag_coefficient_u",
	"holzer_sommerfeld_drag_coefficient_propagate",
	"holzer_sommerfeld_drag_coefficient_u",
	"stokes_relaxation_time_propagate",
	"stokes_relaxation_time_u",
	"stokes_transient_distance_propagate",
	"stokes_transient_distance_u",
	"stokes_transient_velocity_propagate",
	"stokes_transient_velocity_u",
	"tran_cong_drag_coefficient_propagate",
	"tran_cong_drag_coefficient_u",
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
	pending := make(map[string]bool)
	for _, name := range pendingGo {
		pending[name] = true
	}
	exceptions := goUncertaintyExceptions(t, ports)
	pattern := regexp.MustCompile(`(?m)^pub fn ([a-z_]+)`)
	for _, module := range strings.Fields("drag_basic drag_curve drag_shape drag_simple fluidization hindered law numbers packed_bed terminal transient") {
		data, e := fs.ReadFile(repoDir(t, "src"), module+".rs")
		require(t, e == nil, e)
		source, _, _ := strings.Cut(string(data), "#[cfg(test)]")
		for _, match := range pattern.FindAllStringSubmatch(source, -1) {
			name := match[1]
			found[name] = true
			if exceptions[name] {
				continue
			}
			if pending[name] {
				require(t, ports[name] == nil, "pendingGo name has a Go function", name)
				continue
			}
			require(t, ports[name] != nil, "missing Go port", name)
		}
	}
	for name := range ports {
		require(t, found[name], "missing Rust function", name)
	}
	for name := range exceptions {
		require(t, found[name], "page exception is no longer in Rust", name)
	}
	for name := range pending {
		require(t, found[name], "pendingGo name is no longer in Rust", name)
	}
}

// goUncertaintyExceptions validates documented omissions against the plain Go ports.
func goUncertaintyExceptions(t *testing.T, ports map[string]any) map[string]bool {
	t.Helper()
	// Only uncertainty forms of an existing plain port may have a page exception.
	page, err := fs.ReadFile(repoDir(t, "docs"), "go.md")
	require(t, err == nil, err)
	_, section, _ := strings.Cut(string(page), "## Forms with uncertainty that are not in this language yet\n")
	section, _, _ = strings.Cut(section, "\n## ")
	exceptions := make(map[string]bool)
	goNames := publicGoFunctionNames(t)
	for _, row := range strings.Split(section, "\n") {
		if !strings.HasPrefix(row, "| `") {
			continue
		}
		cells := strings.Split(row, "|")
		require(t, len(cells) == 4, row)
		name := strings.Trim(strings.TrimSpace(cells[1]), "`")
		base := strings.TrimSuffix(strings.TrimSuffix(name, "_propagate"), "_u")
		require(t, base != name && ports[base] != nil, "exception needs an uncertainty form of a plain Go function", name)
		require(t, strings.TrimSpace(cells[2]) != "", "exception needs a reason", name)
		require(t, !goNames[strings.ReplaceAll(name, "_", "")], "exception has a Go function", name)
		require(t, !exceptions[name], "duplicate exception", name)
		exceptions[name] = true
	}
	return exceptions
}

// publicGoFunctionNames returns case-folded names from non-test Go source files.
func publicGoFunctionNames(t *testing.T) map[string]bool {
	t.Helper()
	goNames := make(map[string]bool)
	files, err := fs.Glob(repoDir(t, "go"), "*.go")
	require(t, err == nil, err)
	goPattern := regexp.MustCompile(`(?m)^func ([A-Za-z0-9_]+)[\[(]`)
	for _, file := range files {
		if strings.HasSuffix(file, "_test.go") {
			continue
		}
		data, readErr := fs.ReadFile(repoDir(t, "go"), file)
		require(t, readErr == nil, readErr)
		for _, match := range goPattern.FindAllStringSubmatch(string(data), -1) {
			goNames[strings.ToLower(match[1])] = true
		}
	}
	return goNames
}
