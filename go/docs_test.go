package fluidparticles

import (
	"fmt"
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
	pkg, err := parser.ParseFile(token.NewFileSet(), "example_test.go", source, parser.ParseComments)
	if err != nil {
		t.Fatal(err)
	}
	examples := godoc.Examples(pkg)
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
	marked := regexp.MustCompile(`(?s)// docs:start
(.*?)// docs:end(.*?)
}`).FindAllStringSubmatch(source, -1)
	if len(marked) != 2 {
		t.Fatalf("got %d marked examples, want 2", len(marked))
	}
	for i, match := range marked {
		code, output := markedExampleParts(t, match[1]+"// docs:end"+match[2])
		found := false
		for _, block := range blocks {
			found = found || strings.TrimSpace(block[1]) == code
		}
		if !found {
			t.Errorf("marked example %d: code missing from docs/go.md Go blocks", i+1)
		}
		outputs = append(outputs, output...)
	}
	if problem := docOutputProblem(doc, strings.Join(outputs, "\n")); problem != "" {
		t.Error(problem)
	}
}

func markedExampleParts(t *testing.T, marked string) (string, []string) {
	t.Helper()
	code, rest, ok := strings.Cut(marked, "// docs:end")
	if !ok {
		t.Fatal("missing docs:end")
	}
	lines := strings.Split(strings.TrimRight(code, "\t\n "), "\n")
	for i := range lines {
		lines[i] = strings.TrimPrefix(lines[i], "\t")
	}
	_, output, ok := strings.Cut(rest, "// Output:\n")
	if !ok {
		t.Fatal("missing Output")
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
	ports := make(map[string]bool)
	// Reuse the port inventory without maintaining a second function list.
	inventory := readGoDoc(t, "transient_test.go")
	for _, match := range regexp.MustCompile(`"([a-z_]+)":`).FindAllStringSubmatch(inventory, -1) {
		ports[match[1]] = true
	}
	for _, c := range lawCases[float64]() {
		ports[c.name+"_drag_coefficient"] = true
	}
	for _, c := range append(numberFunctions[float64](), bedFunctions[float64]()...) {
		ports[c.name] = true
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
