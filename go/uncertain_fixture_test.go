package fluidparticles

import (
	"bytes"
	"errors"
	"io/fs"
	"os"
	"testing"
)

// The standalone copy of the reference table must equal the canonical table byte for byte.
func TestReferenceCopyMatchesCanonical(t *testing.T) {
	canonical, err := os.ReadFile("../tests/data/uncertain_reference.tsv")
	if errors.Is(err, fs.ErrNotExist) {
		t.Skip("standalone module: the canonical table is not present")
	}
	if err != nil {
		t.Fatal(err)
	}
	local, err := os.ReadFile("testdata/uncertain_reference.tsv")
	if err != nil {
		t.Fatal(err)
	}
	if !bytes.Equal(canonical, local) {
		t.Fatal("go/testdata/uncertain_reference.tsv differs from tests/data/uncertain_reference.tsv")
	}
}
