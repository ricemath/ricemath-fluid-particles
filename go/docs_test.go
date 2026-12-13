package fluidparticles

import (
	"fmt"
	"os"
	"path/filepath"
	"regexp"
	"strings"
	"testing"
)

func readGoDoc(t *testing.T, path string) string {
	t.Helper()
	data, err := os.ReadFile(filepath.Clean(path))
	require(t, err == nil, err)
	return string(data)
}

// Given the documented examples, when their marked source and output are read,
// then the Markdown blocks must match, with the document line in each diagnostic.
func TestDocsGoHoldsTheExample(t *testing.T) {
	doc := string(repoFile(t, "docs/go.md"))
	source := readGoDoc(t, "example_test.go")
	blocks := regexp.MustCompile("(?s)(?:^|\n)```go\n(.*?)\n```(?:\n|$)").FindAllStringSubmatch(doc, -1)
	marked := regexp.MustCompile("(?s)// docs:start\n(.*?)// docs:end\\s*// Output:\n(.*?)\n}").FindAllStringSubmatch(source, -1)
	outputs := make([]string, 0, len(marked))
	require(t, len(marked) == 2, "want 2 marked examples", len(marked))
	for i, match := range marked {
		code := strings.TrimSpace(strings.ReplaceAll(match[1], "\n\t", "\n"))
		output := strings.TrimPrefix(strings.ReplaceAll(strings.TrimSpace(match[2]), "\n\t// ", "\n"), "// ")
		found := false
		for _, block := range blocks {
			found = found || strings.TrimSpace(block[1]) == code
		}
		if !found {
			t.Errorf("marked example %d: code missing from docs/go.md Go blocks", i+1)
		}
		outputs = append(outputs, output)
	}
	if problem := docOutputProblem(doc, strings.Join(outputs, "\n")); problem != "" {
		t.Error(problem)
	}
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
	doc := string(repoFile(t, "docs/go.md"))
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
	require(t, len(ports) == 62, "want 62 ports", len(ports))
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

func firstMarkedExample(t *testing.T) (code, output string) {
	t.Helper()
	source := readGoDoc(t, "example_test.go")
	match := regexp.MustCompile("(?s)// docs:start\n(.*?)// docs:end\\s*// Output:\n(.*?)\n}").FindStringSubmatch(source)
	require(t, match != nil, "no marked example")
	code = strings.TrimSpace(strings.ReplaceAll(match[1], "\n\t", "\n"))
	output = strings.TrimPrefix(strings.ReplaceAll(strings.TrimSpace(match[2]), "\n\t// ", "\n"), "// ")
	return code, output
}

// Given go/README.md, when its headings are read, then the sections are in order.
func TestGoReadmeSections(t *testing.T) {
	readme := readGoDoc(t, "README.md")
	want := []string{"# fluidparticles", "## Install", "## Example", "## Functions", "## Errors", "## Accuracy", "## Versions", "## Documentation", "## Lic" + "ence"}
	var got []string
	inFence := false
	for _, line := range strings.Split(readme, "\n") {
		if strings.HasPrefix(line, "```") {
			inFence = !inFence
		}
		if !inFence && strings.HasPrefix(line, "#") {
			got = append(got, line)
		}
	}
	require(t, strings.Join(got, "|") == strings.Join(want, "|"), "README sections", got)
	badge := "[![Go Reference](https://pkg.go.dev/badge/ricemath.com/fluid-particles.svg)](https://pkg.go.dev/ricemath.com/fluid-particles)"
	require(t, strings.Contains(readme, badge), "badge")
}

// Given go/README.md, when its example is read, then code and output match the first marked example.
func TestGoReadmeHoldsTheExample(t *testing.T) {
	readme := readGoDoc(t, "README.md")
	code, output := firstMarkedExample(t)
	goBlock := regexp.MustCompile("(?s)(?:^|\n)```go\n(.*?)\n```(?:\n|$)").FindStringSubmatch(readme)
	require(t, goBlock != nil, "no go block")
	var body []string
	inMain := false
	for _, line := range strings.Split(goBlock[1], "\n") {
		switch {
		case strings.HasPrefix(line, "func main"):
			inMain = true
		case inMain && line == "}":
			inMain = false
		case inMain:
			body = append(body, strings.TrimPrefix(line, "\t"))
		}
	}
	if got := strings.TrimSpace(strings.Join(body, "\n")); got != code {
		t.Errorf("README.md go block differs from example_test.go: got %q, want %q", got, code)
	}
	textBlock := regexp.MustCompile("(?s)(?:^|\n)```text\n(.*?)\n```(?:\n|$)").FindStringSubmatch(readme)
	require(t, textBlock != nil, "no text block")
	got, want := strings.Split(strings.TrimSpace(textBlock[1]), "\n"), strings.Split(output, "\n")
	for i := 0; i < max(len(got), len(want)); i++ {
		g, w := "<missing>", "<missing>"
		if i < len(got) {
			g = got[i]
		}
		if i < len(want) {
			w = want[i]
		}
		if g != w {
			t.Fatalf("README.md output line %d: got %q, want %q", i+1, g, w)
		}
	}
}

// Given the Markdown files of go/, when links are read, then each is https or a relative existing file.
func TestGoMarkdownLinks(t *testing.T) {
	link := regexp.MustCompile(`\]\(([^)]+)\)`)
	for _, name := range []string{"README.md", "INSTALL.md", "CONTRIBUTING.md"} {
		prose := regexp.MustCompile("(?s)(?:^|\n)```.*?\n```(?:\n|$)").ReplaceAllString(readGoDoc(t, name), "\n")
		for _, match := range link.FindAllStringSubmatch(prose, -1) {
			target := match[1]
			if strings.HasPrefix(target, "https://") {
				continue
			}
			_, err := os.Stat(filepath.Clean(strings.SplitN(target, "#", 2)[0]))
			if err != nil || strings.Contains(target, "://") {
				t.Errorf("%s: bad link %q", name, target)
			}
		}
	}
}

// Given go/CHANGELOG.md, when its top entry is read, then it equals Version.
func TestGoChangelogTopVersion(t *testing.T) {
	text := readGoDoc(t, "CHANGELOG.md")
	match := regexp.MustCompile(`(?m)^## \[([^\]]+)\]`).FindStringSubmatch(text)
	require(t, match != nil, "no version entry")
	require(t, match[1] == Version, "top version", match[1], Version)
	require(t, strings.Contains(text, "go/v<version>"), "tag form")
}

// Given the files of go/, when read, then none holds a replace line for this module.
func TestGoNoReplaceText(t *testing.T) {
	module := "ricemath.com/" + "fluid-particles"
	old := "github.com/ricemath/ricemath-fluid-particles-" + "rust/go"
	err := filepath.WalkDir(".", func(path string, entry os.DirEntry, err error) error {
		if err != nil || entry.IsDir() || strings.HasPrefix(path, "testdata") {
			return err
		}
		data := readGoDoc(t, path)
		if strings.Contains(data, old) {
			t.Errorf("%s names %s", path, old)
		}
		for _, line := range strings.Split(data, "\n") {
			if strings.Contains(line, "replace "+module) {
				t.Errorf("%s: replace line for %s", path, module)
			}
		}
		return nil
	})
	require(t, err == nil, err)
}
