package fluidparticles

import (
	"errors"
	"testing"
)

// Given an invalid input, when a particle-motion function is called, then Go returns an invalid-input error.
func TestParticleMotionInvalidInput(t *testing.T) {
	if _, err := BassetHistoryForce([]float64{0.1}, 0.01, 1e-4, 1000, 1e-3); !errors.Is(err, ErrInvalidInput) {
		t.Fatalf("one sample: got %v", err)
	}
	if _, err := BassetHistoryForce([]float64{0, 0.1}, -0.01, 1e-4, 1000, 1e-3); !errors.Is(err, ErrInvalidInput) {
		t.Fatalf("negative dt: got %v", err)
	}
	sphere := SphereInFluid[float64]{Diameter: -1e-4, RhoParticle: 2650, RhoFluid: 1000, Mu: 1e-3, G: 9.81}
	_, err := ParticleTrajectoryStep([4]float64{}, sphere, 1e-4, SchillerNaumannDragCoefficient[float64])
	if !errors.Is(err, ErrInvalidInput) {
		t.Fatalf("negative diameter: got %v", err)
	}
}
