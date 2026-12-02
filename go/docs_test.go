package fluidparticles

import (
	"fmt"
	"go/ast"
	godoc "go/doc"
	"go/parser"
	"go/token"
	"os"
	"path/filepath"
	"regexp"
	"strings"
	"testing"
)

func readGoDoc(t *testing.T, path string) string {
	t.Helper()
	data, err := os.ReadFile(filepath.Clean(path))
	if err != nil {
		t.Fatal(err)
	}
	return string(data)
}

// Given the documented examples, when their marked source and output are read,
// then the Markdown blocks must match, with the document line in each diagnostic.
func TestDocsGoHoldsTheExample(t *testing.T) {
	doc := readGoDoc(t, "../docs/go.md")
	source := readGoDoc(t, "example_test.go")
	set := token.NewFileSet()
	file, err := parser.ParseFile(set, "example_test.go", source, parser.ParseComments)
	if err != nil {
		t.Fatal(err)
	}
	examples := godoc.Examples(file)
	if len(examples) != 5 {
		t.Fatalf("got %d examples, want 5", len(examples))
	}
	for _, example := range examples {
		if example.Output == "" {
			t.Errorf("Example%s: missing executable Output block", example.Name)
		}
	}
	blocks := regexp.MustCompile("(?ms)^```go\n(.*?)^```$").FindAllStringSubmatch(doc, -1)
	var outputs []string
	marked := 0
	for _, decl := range file.Decls {
		fn, ok := decl.(*ast.FuncDecl)
		if !ok {
			continue
		}
		body := source[set.Position(fn.Pos()).Offset:set.Position(fn.End()).Offset]
		_, code, ok := strings.Cut(body, "// docs:start\n")
		if !ok {
			continue
		}
		marked++
		want, output := markedExampleParts(t, fn.Name.Name, code)
		found := false
		for _, block := range blocks {
			if strings.TrimSpace(block[1]) == want {
				found = true
			}
		}
		if !found {
			t.Errorf("%s: marked code missing from docs/go.md Go blocks", fn.Name.Name)
		}
		outputs = append(outputs, output...)
	}
	if marked != 2 {
		t.Fatalf("got %d marked examples, want 2", marked)
	}
	if problem := docOutputProblem(doc, strings.Join(outputs, "\n")); problem != "" {
		t.Error(problem)
	}
}

func markedExampleParts(t *testing.T, name, marked string) (string, []string) {
	t.Helper()
	code, rest, ok := strings.Cut(marked, "// docs:end")
	if !ok {
		t.Fatalf("%s: missing docs:end", name)
	}
	lines := strings.Split(strings.TrimRight(code, "\t\n "), "\n")
	for i := range lines {
		lines[i] = strings.TrimPrefix(lines[i], "\t")
	}
	_, output, ok := strings.Cut(rest, "// Output:\n")
	if !ok {
		t.Fatalf("%s: missing Output", name)
	}
	var outputs []string
	for _, line := range strings.Split(output, "\n") {
		line = strings.TrimSpace(line)
		if strings.HasPrefix(line, "//") {
			outputs = append(outputs, strings.TrimPrefix(strings.TrimPrefix(line, "//"), " "))
		}
	}
	return strings.Join(lines, "\n"), outputs
}

func docOutputProblem(doc, want string) string {
	marker := "<!-- expected output of go/example_test.go -->"
	before, rest, ok := strings.Cut(doc, marker)
	if !ok {
		return "docs/go.md: missing expected output marker"
	}
	prefix, block, ok := strings.Cut(rest, "```text\n")
	if !ok {
		return "docs/go.md: missing expected output text block"
	}
	got, _, ok := strings.Cut(block, "\n```")
	if !ok {
		return "docs/go.md: unclosed expected output text block"
	}
	actual, expected := strings.Split(got, "\n"), strings.Split(want, "\n")
	first := strings.Count(before+marker+prefix+"```text\n", "\n") + 1
	for i := 0; i < max(len(actual), len(expected)); i++ {
		a, e := "<missing>", "<missing>"
		if i < len(actual) {
			a = actual[i]
		}
		if i < len(expected) {
			e = expected[i]
		}
		if a != e {
			return fmt.Sprintf("docs/go.md:%d: output line %d: got %q, want %q", first+i, i+1, a, e)
		}
	}
	return ""
}

// Given changed, missing, or extra output, when compared, then identify its line.
func TestDocsGoOutputDiagnostics(t *testing.T) {
	prefix := "# Example\n<!-- expected output of go/example_test.go -->\n```text\n"
	for _, tc := range []struct{ output, problem string }{
		{"changed\nsecond", "docs/go.md:4: output line 1"},
		{"first\nchanged", "docs/go.md:5: output line 2"},
		{"first", "docs/go.md:5: output line 2"},
		{"first\nsecond\nextra", "docs/go.md:6: output line 3"},
	} {
		if problem := docOutputProblem(prefix+tc.output+"\n```\n", "first\nsecond"); !strings.Contains(problem, tc.problem) {
			t.Fatalf("got %q, want %q", problem, tc.problem)
		}
	}
}

// Given every Rust port, when the guide is read, then it names all 62 Go functions.
func TestDocsGoNamesEveryFunction(t *testing.T) {
	doc := readGoDoc(t, "../docs/go.md")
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
	if len(ports) != 62 {
		t.Fatalf("got %d ports, want 62", len(ports))
	}
	for rustName := range ports {
		var goName strings.Builder
		for _, word := range strings.Split(rustName, "_") {
			goName.WriteString(strings.ToUpper(word[:1]) + word[1:])
		}
		if !strings.Contains(doc, "`"+goName.String()+"`") {
			t.Errorf("docs/go.md: missing %s (%s)", goName.String(), rustName)
		}
	}
}
