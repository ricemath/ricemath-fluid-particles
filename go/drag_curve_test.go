package fluidparticles

import (
	"math"
	"testing"
)

func falls(t *testing.T, f func(float64) (float64, error), grid []float64) {
	t.Helper()
	last := math.Inf(1)
	for _, re := range grid {
		y := must(t, f, re)
		require(t, !(y >= last), "not falling at %g", re)
		last = y
	}
}

func TestCliftGauvinDragCoefficientProperties(t *testing.T) {
	for i, f := range dragFunctions[float64]()[2:7] {
		narrow := dragFunctions[float32]()[i+2]
		grid, precision, k := []float64{0.01, 0.1, 1, 10, 100, 1000}, []float32{1e-3, 0.7, 50, 2e4}, 16*eps[float32]()
		if i == 0 {
			grid, precision = []float64{1e-3, 0.1, 1, 10, 100, 1000}, []float32{1e-6, 0.01, 0.9, 3, 77, 999}
		}
		if i == 4 {
			precision, k = []float32{1, 100}, 1e-5
		}
		for _, re := range []float64{1e-9, 1e-6} {
			require(t, closeTo(must(t, f, re), 24/re, 1e-3/eps[float64]()), "Stokes limit")
		}
		falls(t, f, grid)
		for _, re := range precision {
			require(t, closeTo(float64(must(t, narrow, re)), must(t, f, float64(re)), k/eps[float64]()), "precision", re)
		}
		require(t, isFinite(must(t, narrow, 1e-6)), "small f32")
	}
}

func TestMorrisonDragCoefficientEndsOfTheRanges(t *testing.T) {
	_, err := StokesDragCoefficient(float32(1e-40))
	require(t, isError("NoValue", err), err)
	must(t, CeylanDragCoefficient[float32], 0.1)
	must(t, CeylanDragCoefficient[float64], 0.1)
	_, err = CeylanDragCoefficient(math.Nextafter(0.1, 0))
	require(t, isError("OutOfRange:re", err), err)
}

func TestAlmedeijDragCoefficientCeylanDragCoefficientProperties(t *testing.T) {
	grid := make([]float64, 41)
	for step := range grid {
		grid[step] = math.Max(math.Pow(10, float64(step)/10-1), 0.1)
	}
	falls(t, AlmedeijDragCoefficient[float64], grid)
	falls(t, CeylanDragCoefficient[float64], grid)
}
