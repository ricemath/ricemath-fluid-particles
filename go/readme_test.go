package fluidparticles

import (
	"os"
	"os/exec"
	"path/filepath"
	"regexp"
	"strconv"
	"strings"
	"testing"
)

// Given go/README.md, when each Go example block and the text block after it are
// read, then running the example prints exactly the text block.
func TestReadmeExamplesPrintTheShownOutput(t *testing.T) {
	data, err := os.ReadFile("README.md")
	require(t, err == nil, err)
	pairs := regexp.MustCompile("(?s)```go\n([^`]*?)\n```\n\n```text\n([^`]*?)\n```").FindAllStringSubmatch(string(data), -1)
	require(t, len(pairs) >= 38, "want at least 38 examples", len(pairs))

	root, err := filepath.Abs(".")
	require(t, err == nil, err)

	gomod := "module example.com/run\n\ngo 1.24\n\nrequire ricemath.com/fluid-particles v0.0.0\n\n" + "repl" + "ace ricemath.com/fluid-particles => " + root + "\n"
	// Snippets without a package line run as functions of one program.
	var program strings.Builder
	program.WriteString("package main\n\nimport (\n\t\"fmt\"\n\n\tfluidparticles \"ricemath.com/fluid-particles\"\n)\n\n")
	var wantSnippets []string
	var calls strings.Builder
	var full [][]string
	for _, pair := range pairs {
		code, want := pair[1], pair[2]
		if strings.HasPrefix(code, "package main") {
			full = append(full, []string{code, want})
			continue
		}
		n := len(wantSnippets)
		program.WriteString("func ex" + itoa(n) + "() {\n\t" + strings.ReplaceAll(code, "\n", "\n\t") + "\n}\n\n")
		calls.WriteString("\tex" + itoa(n) + "()\n\tfmt.Println(\"=====\")\n")
		wantSnippets = append(wantSnippets, want)
	}
	program.WriteString("func main() {\n" + calls.String() + "}\n")
	runExample(t, gomod, "snippets", program.String(), strings.Join(wantSnippets, "\n=====\n")+"\n=====")
	for i, f := range full {
		runExample(t, gomod, "program"+itoa(i), f[0], f[1])
	}
}

func itoa(n int) string { return strconv.Itoa(n) }

func runExample(t *testing.T, gomod, name, code, want string) {
	t.Helper()
	dir := t.TempDir()
	root, err := os.OpenRoot(dir)
	require(t, err == nil, err)
	defer func() { require(t, root.Close() == nil, "close root") }()
	for name, text := range map[string]string{"go.mod": gomod, "main.go": code} {
		file, createErr := root.Create(name)
		require(t, createErr == nil, createErr)
		_, writeErr := file.WriteString(text)
		require(t, writeErr == nil, writeErr)
		require(t, file.Close() == nil, name)
	}
	cmd := exec.Command("go", "run", ".")
	cmd.Dir = dir
	cmd.Env = append(os.Environ(), "GOWORK=off", "GOFLAGS=-mod=mod", "GOPROXY=off")
	out, err := cmd.CombinedOutput()
	if err != nil {
		t.Fatalf("%s: go run failed: %v\n%s", name, err, out)
	}
	if got := strings.TrimSpace(string(out)); got != strings.TrimSpace(want) {
		t.Errorf("%s: output differs from README.md\ngot:\n%s\nwant:\n%s", name, got, want)
	}
}

// Given go/README.md, when its function sections are read, then each section has
// the plain words, call, inputs, result, errors, example and method.
func TestReadmeFunctionSectionsHaveEveryPart(t *testing.T) {
	data, err := os.ReadFile("README.md")
	require(t, err == nil, err)
	_, rest, ok := strings.Cut(string(data), "\n### `")
	require(t, ok, "no function section")
	parts := strings.Split("### `"+rest, "\n### `")
	require(t, len(parts) == 36, "want 36 function sections", len(parts))
	for _, part := range parts {
		name, _, _ := strings.Cut(part, "`")
		for _, label := range []string{"**In plain words:**", "**Call:**", "**Inputs:**", "**Result:**", "**Errors:**", "**Example:**", "**Method:**"} {
			if !strings.Contains(part, label) {
				t.Errorf("section %s: missing %s", name, label)
			}
		}
	}
}
