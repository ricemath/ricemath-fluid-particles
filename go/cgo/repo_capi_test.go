//go:build cgo && ricemath_capi

package fluidparticlescgo

import (
	"os"
	"path/filepath"
	"testing"
)

// repoFile reads a file by its path from the repository root (two levels above go/cgo).
func repoFile(t *testing.T, rel string) []byte {
	t.Helper()
	dir, err := os.Getwd()
	if err != nil {
		t.Fatal(err)
	}
	data, err := os.ReadFile(filepath.Clean(filepath.Join(dir, "..", "..", filepath.FromSlash(rel))))
	if err != nil {
		if os.Getenv("RICEMATH_REPO_TESTS") == "1" {
			t.Fatalf("%s: missing repository path", rel)
		}
		t.Skipf("%s: not in a clone of the repository", rel)
	}
	return data
}
