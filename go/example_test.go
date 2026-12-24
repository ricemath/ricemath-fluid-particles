package fluidparticles_test

import (
	"errors"
	"fmt"
	"math"

	fluidparticles "ricemath.com/fluid-particles"
)

func ExampleStokesDragCoefficient() {
	// docs:start
	value, err := fluidparticles.StokesDragCoefficient[float64](1e-38)
	if err != nil {
		fmt.Printf("error: %v\n", err)
		return
	}
	fmt.Printf("Stokes Cd: %.10g\n", value)
	// docs:end

	// Output:
	// Stokes Cd: 2.4e+39
}

func ExampleChengDragCoefficient() {
	value, err := fluidparticles.ChengDragCoefficient[float64](1e-38)
	if err != nil {
		fmt.Printf("error: %v\n", err)
		return
	}
	fmt.Printf("Cheng Cd: %.10g\n", value)
	// Output:
	// Cheng Cd: 2.4e+39
}

func ExampleRichardsonZakiExponent() {
	value, err := fluidparticles.RichardsonZakiExponent[float64](0.0, 0.0)
	if err != nil {
		fmt.Printf("error: %v\n", err)
		return
	}
	fmt.Printf("Richardson-Zaki exponent: %.10g\n", value)
	// Output:
	// Richardson-Zaki exponent: 4.65
}

func ExampleParticleReynoldsNumber() {
	value, err := fluidparticles.ParticleReynoldsNumber[float64](-0.5, 0.0001, 1000.0, 0.001)
	if err != nil {
		fmt.Printf("error: %v\n", err)
		return
	}
	fmt.Printf("Particle Reynolds number: %.10g\n", value)
	// Output:
	// Particle Reynolds number: 50
}

func Example_errors() {
	// docs:start
	_, err := fluidparticles.ParticleReynoldsNumber[float64](math.NaN(), 0.001, 1000.0, 0.001)
	fmt.Printf("Invalid input: %t\n", errors.Is(err, fluidparticles.ErrInvalidInput))
	var detail *fluidparticles.InvalidInputError
	if errors.As(err, &detail) {
		fmt.Printf("Field: %s; reason: %s\n", detail.Name, detail.Reason)
	}
	// docs:end

	// Output:
	// Invalid input: true
	// Field: velocity; reason: must be finite
}

func ExampleStokesDragCoefficientU() {
	// docs-u:start
	plain, err := fluidparticles.StokesDragCoefficient[float64](0.5)
	if err != nil {
		fmt.Printf("error: %v\n", err)
		return
	}
	measured, err := fluidparticles.NewMeasured(0.5, 0.01)
	if err != nil {
		fmt.Printf("error: %v\n", err)
		return
	}
	result, err := fluidparticles.StokesDragCoefficientU(measured)
	if err != nil {
		fmt.Printf("error: %v\n", err)
		return
	}
	fmt.Printf("Plain Cd: %.10g\n", plain)
	fmt.Printf("U Cd: %.10g +/- %.10g\n", result.Value, result.StdDev)
	fmt.Printf("Same bits: %t\n", math.Float64bits(plain) == math.Float64bits(result.Value))
	// docs-u:end

	// Output:
	// Plain Cd: 48
	// U Cd: 48 +/- 0.96
	// Same bits: true
}
