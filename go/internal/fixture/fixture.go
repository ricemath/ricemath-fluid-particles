// Package fixture reads the shared tab-separated oracle fixtures.
package fixture

import (
	"bufio"
	"fmt"
	"os"
	"path/filepath"
	"strconv"
	"strings"
)

// Table contains a header and rows with the same field count.
type Table struct {
	Columns []string
	Rows    [][]string
}

// Read loads a tab-separated table, skipping lines that begin with #.
func Read(path string) (*Table, error) {
	data, err := os.ReadFile(filepath.Clean(path))
	if err != nil {
		return nil, fmt.Errorf("read fixture: %w", err)
	}
	return Parse(data)
}

// Parse reads the bytes of a tab-separated table, skipping lines that begin with #.
func Parse(data []byte) (*Table, error) {
	table := &Table{}
	scanner := bufio.NewScanner(strings.NewReader(string(data)))
	for line := 1; scanner.Scan(); line++ {
		text := scanner.Text()
		if strings.HasPrefix(text, "#") {
			continue
		}
		fields := strings.Split(text, "\t")
		if table.Columns == nil {
			table.Columns = fields
			continue
		}
		if len(fields) != len(table.Columns) {
			return nil, fmt.Errorf("fixture line %d: got %d fields, want %d", line, len(fields), len(table.Columns))
		}
		table.Rows = append(table.Rows, fields)
	}
	if err := scanner.Err(); err != nil {
		return nil, fmt.Errorf("scan fixture: %w", err)
	}
	if table.Columns == nil {
		return nil, fmt.Errorf("fixture has no header")
	}
	return table, nil
}

// Col returns a column's index, or -1 when absent.
func (t *Table) Col(name string) int {
	for i, column := range t.Columns {
		if column == name {
			return i
		}
	}
	return -1
}

// Float parses a numeric field; - denotes an absent value.
func Float(field string) (v float64, ok bool, err error) {
	if field == "-" {
		return 0, false, nil
	}
	v, err = strconv.ParseFloat(field, 64)
	if err != nil {
		return 0, false, fmt.Errorf("fixture float %q: %w", field, err)
	}
	return v, true, nil
}

// Floats parses a separated numeric list; - denotes an absent list.
func Floats(field, sep string) ([]float64, error) {
	if field == "-" {
		return nil, nil
	}
	fields := strings.Split(field, sep)
	values := make([]float64, len(fields))
	for i, part := range fields {
		value, ok, err := Float(part)
		if err != nil {
			return nil, err
		}
		if !ok {
			return nil, fmt.Errorf("absent value in fixture list")
		}
		values[i] = value
	}
	return values, nil
}
