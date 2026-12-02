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

func agree(t *testing.T, narrow func(float32) (float32, error), wide func(float64) (float64, error), re float32, k float64) {
	t.Helper()
	a, b := must(t, narrow, re), must(t, wide, float64(re))
	require(t, !(math.Abs(float64(a)-b) > k*b), "precision at %g: %g %g", re, a, b)
}

func TestCliftGauvinDragCoefficientProperties(t *testing.T) {
	for i, f := range []func(float64) (float64, error){CliftGauvinDragCoefficient[float64], HaiderLevenspielDragCoefficient[float64], MorrisonDragCoefficient[float64]} {
		narrow := []func(float32) (float32, error){CliftGauvinDragCoefficient[float32], HaiderLevenspielDragCoefficient[float32], MorrisonDragCoefficient[float32]}[i]
		for _, re := range []float64{1e-9, 1e-6} {
			require(t, !(math.Abs(must(t, f, re)-24/re) > 1e-3*24/re), "Stokes limit")
		}
		falls(t, f, []float64{0.01, 0.1, 1, 10, 100, 1000})
		for _, re := range []float32{1e-3, 0.7, 50, 2e4} {
			agree(t, narrow, f, re, 16*eps[float32]())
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
	require(t, !(math.Abs(must(t, AlmedeijDragCoefficient[float64], 1e-6)*1e-6/24-1) > 1e-3), "Stokes limit")
	for _, re := range []float32{1, 100} {
		agree(t, AlmedeijDragCoefficient[float32], AlmedeijDragCoefficient[float64], re, 1e-5)
	}
	grid := make([]float64, 41)
	for step := range grid {
		grid[step] = math.Max(math.Pow(10, float64(step)/10-1), 0.1)
	}
	falls(t, AlmedeijDragCoefficient[float64], grid)
	falls(t, CeylanDragCoefficient[float64], grid)
}
