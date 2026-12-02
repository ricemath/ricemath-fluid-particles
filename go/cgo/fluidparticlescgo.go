//go:build cgo

package fluidparticlescgo

/*
#cgo CFLAGS: -I${SRCDIR}/../../capi/include
#cgo LDFLAGS: ${SRCDIR}/../../target/release/libricemath_fluid_particles_capi.a -ldl -lpthread -lm
#include "ricemath_fluidparticles.h"
extern double goDrag(double re, void *ctx);
extern float goDragF32(float re, void *ctx);
static int32_t call(int id, uintptr_t handle, double *a, double *out, rm_fluidparticles_error_detail *detail) {
 switch (id) {
 case 0: return rm_fluidparticles_particle_reynolds_number(a[0], a[1], a[2], a[3], out, detail);
 case 1: return rm_fluidparticles_packed_bed_reynolds_number(a[0], a[1], a[2], a[3], a[4], out, detail);
 case 2: return rm_fluidparticles_archimedes_number(a[0], a[1], a[2], a[3], a[4], out, detail);
 case 3: return rm_fluidparticles_stokes_drag_coefficient(a[0], out, detail);
 case 4: return rm_fluidparticles_oseen_drag_coefficient(a[0], out, detail);
 case 5: return rm_fluidparticles_schiller_naumann_drag_coefficient(a[0], out, detail);
 case 6: return rm_fluidparticles_clift_gauvin_drag_coefficient(a[0], out, detail);
 case 7: return rm_fluidparticles_haider_levenspiel_drag_coefficient(a[0], out, detail);
 case 8: return rm_fluidparticles_morrison_drag_coefficient(a[0], out, detail);
 case 9: return rm_fluidparticles_cheng_drag_coefficient(a[0], out, detail);
 case 10: return rm_fluidparticles_khan_richardson_drag_coefficient(a[0], out, detail);
 case 11: return rm_fluidparticles_swamee_ojha_drag_coefficient(a[0], out, detail);
 case 12: return rm_fluidparticles_rouse_drag_coefficient(a[0], out, detail);
 case 13: return rm_fluidparticles_haider_levenspiel_shape_drag_coefficient(a[0], a[1], out, detail);
 case 14: return rm_fluidparticles_ganser_drag_coefficient(a[0], a[1], out, detail);
 case 15: return rm_fluidparticles_ergun_minimum_fluidization_reynolds(a[0], a[1], a[2], out, detail);
 case 16: return rm_fluidparticles_wen_yu_minimum_fluidization_reynolds(a[0], out, detail);
 case 17: return rm_fluidparticles_chitester_minimum_fluidization_reynolds(a[0], out, detail);
 case 18: return rm_fluidparticles_grace_minimum_fluidization_reynolds(a[0], out, detail);
 case 19: return rm_fluidparticles_richardson_zaki_exponent(a[0], a[1], out, detail);
 case 20: return rm_fluidparticles_garside_al_dibouni_exponent(a[0], out, detail);
 case 21: return rm_fluidparticles_rowe_exponent(a[0], out, detail);
 case 22: return rm_fluidparticles_hindered_settling_velocity(a[0], a[1], a[2], out, detail);
 case 23: return rm_fluidparticles_expanded_bed_voidage(a[0], a[1], a[2], out, detail);
 case 24: return rm_fluidparticles_ergun_pressure_gradient(a[0], a[1], a[2], a[3], a[4], out, detail);
 case 25: return rm_fluidparticles_kta_pressure_gradient(a[0], a[1], a[2], a[3], a[4], out, detail);
 case 26: return rm_fluidparticles_kozeny_carman_pressure_gradient(a[0], a[1], a[2], a[3], a[4], out, detail);
 case 27: return rm_fluidparticles_ergun_superficial_velocity(a[0], a[1], a[2], a[3], a[4], out, detail);
 case 28: return rm_fluidparticles_stokes_relaxation_time(a[0], a[1], a[2], out, detail);
 case 29: return rm_fluidparticles_stokes_transient_velocity(a[0], a[1], a[2], a[3], out, detail);
 case 30: return rm_fluidparticles_stokes_transient_distance(a[0], a[1], a[2], a[3], out, detail);
 case 31: return rm_fluidparticles_stokes_terminal_velocity(a[0], a[1], a[2], a[3], a[4], out, detail);
 case 32: return rm_fluidparticles_drag_coefficient((int32_t)a[0], a[1], a[2], out, detail);
 case 33: return rm_fluidparticles_settling_velocity((int32_t)a[0], a[1], a[2], a[3], a[4], a[5], a[6], out, detail);
 case 34: return rm_fluidparticles_terminal_reynolds_number(goDrag, &handle, a[0], a[1], out, detail);
 case 35: return rm_fluidparticles_terminal_velocity(goDrag, &handle, a[0], a[1], a[2], a[3], a[4], a[5], out, detail);
 default: return RM_FLUIDPARTICLES_UNKNOWN_ERROR;
 }
}
static int32_t call_f32(int id, uintptr_t handle, float *a, float *out, rm_fluidparticles_error_detail *detail) {
 switch (id) {
 case 0: return rm_fluidparticles_particle_reynolds_number_f32(a[0], a[1], a[2], a[3], out, detail);
 case 1: return rm_fluidparticles_packed_bed_reynolds_number_f32(a[0], a[1], a[2], a[3], a[4], out, detail);
 case 2: return rm_fluidparticles_archimedes_number_f32(a[0], a[1], a[2], a[3], a[4], out, detail);
 case 3: return rm_fluidparticles_stokes_drag_coefficient_f32(a[0], out, detail);
 case 4: return rm_fluidparticles_oseen_drag_coefficient_f32(a[0], out, detail);
 case 5: return rm_fluidparticles_schiller_naumann_drag_coefficient_f32(a[0], out, detail);
 case 6: return rm_fluidparticles_clift_gauvin_drag_coefficient_f32(a[0], out, detail);
 case 7: return rm_fluidparticles_haider_levenspiel_drag_coefficient_f32(a[0], out, detail);
 case 8: return rm_fluidparticles_morrison_drag_coefficient_f32(a[0], out, detail);
 case 9: return rm_fluidparticles_cheng_drag_coefficient_f32(a[0], out, detail);
 case 10: return rm_fluidparticles_khan_richardson_drag_coefficient_f32(a[0], out, detail);
 case 11: return rm_fluidparticles_swamee_ojha_drag_coefficient_f32(a[0], out, detail);
 case 12: return rm_fluidparticles_rouse_drag_coefficient_f32(a[0], out, detail);
 case 13: return rm_fluidparticles_haider_levenspiel_shape_drag_coefficient_f32(a[0], a[1], out, detail);
 case 14: return rm_fluidparticles_ganser_drag_coefficient_f32(a[0], a[1], out, detail);
 case 15: return rm_fluidparticles_ergun_minimum_fluidization_reynolds_f32(a[0], a[1], a[2], out, detail);
 case 16: return rm_fluidparticles_wen_yu_minimum_fluidization_reynolds_f32(a[0], out, detail);
 case 17: return rm_fluidparticles_chitester_minimum_fluidization_reynolds_f32(a[0], out, detail);
 case 18: return rm_fluidparticles_grace_minimum_fluidization_reynolds_f32(a[0], out, detail);
 case 19: return rm_fluidparticles_richardson_zaki_exponent_f32(a[0], a[1], out, detail);
 case 20: return rm_fluidparticles_garside_al_dibouni_exponent_f32(a[0], out, detail);
 case 21: return rm_fluidparticles_rowe_exponent_f32(a[0], out, detail);
 case 22: return rm_fluidparticles_hindered_settling_velocity_f32(a[0], a[1], a[2], out, detail);
 case 23: return rm_fluidparticles_expanded_bed_voidage_f32(a[0], a[1], a[2], out, detail);
 case 24: return rm_fluidparticles_ergun_pressure_gradient_f32(a[0], a[1], a[2], a[3], a[4], out, detail);
 case 25: return rm_fluidparticles_kta_pressure_gradient_f32(a[0], a[1], a[2], a[3], a[4], out, detail);
 case 26: return rm_fluidparticles_kozeny_carman_pressure_gradient_f32(a[0], a[1], a[2], a[3], a[4], out, detail);
 case 27: return rm_fluidparticles_ergun_superficial_velocity_f32(a[0], a[1], a[2], a[3], a[4], out, detail);
 case 28: return rm_fluidparticles_stokes_relaxation_time_f32(a[0], a[1], a[2], out, detail);
 case 29: return rm_fluidparticles_stokes_transient_velocity_f32(a[0], a[1], a[2], a[3], out, detail);
 case 30: return rm_fluidparticles_stokes_transient_distance_f32(a[0], a[1], a[2], a[3], out, detail);
 case 31: return rm_fluidparticles_stokes_terminal_velocity_f32(a[0], a[1], a[2], a[3], a[4], out, detail);
 case 32: return rm_fluidparticles_drag_coefficient_f32((int32_t)a[0], a[1], a[2], out, detail);
 case 33: return rm_fluidparticles_settling_velocity_f32((int32_t)a[0], a[1], a[2], a[3], a[4], a[5], a[6], out, detail);
 case 34: return rm_fluidparticles_terminal_reynolds_number_f32(goDragF32, &handle, a[0], a[1], out, detail);
 case 35: return rm_fluidparticles_terminal_velocity_f32(goDragF32, &handle, a[0], a[1], a[2], a[3], a[4], a[5], out, detail);
 default: return RM_FLUIDPARTICLES_UNKNOWN_ERROR;
 }
}
*/
import "C"

import (
	"fmt"
	"runtime/cgo"

	fp "github.com/ricemath/ricemath-fluid-particles-rust/go"
)

func statusError(status C.int32_t, detail *C.rm_fluidparticles_error_detail) error {
	if status == 0 {
		return nil
	}
	name, reason := C.GoString(&detail.field[0]), C.GoString(&detail.reason[0])
	switch C.rm_fluidparticles_error_kind(status) {
	case C.RM_FLUIDPARTICLES_INVALID_INPUT:
		return &fp.InvalidInputError{Name: name, Reason: reason}
	case C.RM_FLUIDPARTICLES_OUT_OF_RANGE:
		return &fp.OutOfRangeError{Name: name, Reason: reason}
	case C.RM_FLUIDPARTICLES_NO_VALUE:
		return &fp.NoValueError{Reason: reason}
	case C.RM_FLUIDPARTICLES_NO_CONVERGENCE:
		return &fp.NoConvergenceError{Reason: reason}
	default:
		return fmt.Errorf("cgo status %d (%s): %s", int32(status), C.GoString(C.rm_fluidparticles_error_kind_name(status)), reason)
	}
}

// call uses separate output, detail and argument storage for every C invocation.
func call[T fp.Float](id int, handle uintptr, args ...T) (T, error) {
	var detail C.rm_fluidparticles_error_detail
	var zero T
	if _, ok := any(zero).(float32); ok {
		var a [7]C.float
		for i, v := range args {
			a[i] = C.float(v)
		}
		var out C.float
		status := C.call_f32(C.int(id), C.uintptr_t(handle), &a[0], &out, &detail)
		return T(out), statusError(status, &detail)
	}
	var a [7]C.double
	for i, v := range args {
		a[i] = C.double(v)
	}
	var out C.double
	status := C.call(C.int(id), C.uintptr_t(handle), &a[0], &out, &detail)
	return T(out), statusError(status, &detail)
}

func callback[T fp.Float](id int, drag func(T) (T, error), args ...T) (T, error) {
	state := &callbackState[T]{drag: drag}
	handle := cgo.NewHandle(state)
	defer handle.Delete()
	out, err := call(id, uintptr(handle), args...)
	if state.panicked {
		panic(state.panicValue)
	}
	if state.err != nil {
		return 0, state.err
	}
	return out, err
}

// lawCode maps the supported Go law kinds to the independent C enum.
func lawCode[T fp.Float](law fp.DragLaw[T]) T {
	if law.Kind <= fp.DragLawRouse {
		return T(law.Kind)
	}
	if law.Kind == fp.DragLawHaiderLevenspielShape {
		return 10
	}
	if law.Kind == fp.DragLawGanser {
		return 11
	}
	return -1
}

// Version returns the linked Rust core version.
func Version() string { return C.GoString(C.rm_fluidparticles_version()) }

// ErrorKind extracts the C error kind from a status code.
func ErrorKind(code int32) int32 { return int32(C.rm_fluidparticles_error_kind(C.int32_t(code))) }

// ErrorKindName returns the C name of a status kind.
func ErrorKindName(code int32) string {
	return C.GoString(C.rm_fluidparticles_error_kind_name(C.int32_t(code)))
}

// ParticleReynoldsNumber calls the Rust particle_reynolds_number operation; inputs use consistent units.
func ParticleReynoldsNumber(velocity float64, diameter float64, rhoFluid float64, mu float64) (float64, error) {
	return call(0, 0, velocity, diameter, rhoFluid, mu)
}

// ParticleReynoldsNumberF32 calls the Rust particle_reynolds_number operation; inputs use consistent units.
func ParticleReynoldsNumberF32(velocity float32, diameter float32, rhoFluid float32, mu float32) (float32, error) {
	return call(0, 0, velocity, diameter, rhoFluid, mu)
}

// PackedBedReynoldsNumber calls the Rust packed_bed_reynolds_number operation; inputs use consistent units.
func PackedBedReynoldsNumber(velocity float64, diameter float64, rhoFluid float64, mu float64, voidage float64) (float64, error) {
	return call(1, 0, velocity, diameter, rhoFluid, mu, voidage)
}

// PackedBedReynoldsNumberF32 calls the Rust packed_bed_reynolds_number operation; inputs use consistent units.
func PackedBedReynoldsNumberF32(velocity float32, diameter float32, rhoFluid float32, mu float32, voidage float32) (float32, error) {
	return call(1, 0, velocity, diameter, rhoFluid, mu, voidage)
}

// ArchimedesNumber calls the Rust archimedes_number operation; inputs use consistent units.
func ArchimedesNumber(diameter float64, rhoParticle float64, rhoFluid float64, mu float64, g float64) (float64, error) {
	return call(2, 0, diameter, rhoParticle, rhoFluid, mu, g)
}

// ArchimedesNumberF32 calls the Rust archimedes_number operation; inputs use consistent units.
func ArchimedesNumberF32(diameter float32, rhoParticle float32, rhoFluid float32, mu float32, g float32) (float32, error) {
	return call(2, 0, diameter, rhoParticle, rhoFluid, mu, g)
}

// StokesDragCoefficient calls the Rust stokes_drag_coefficient operation; inputs use consistent units.
func StokesDragCoefficient(re float64) (float64, error) { return call(3, 0, re) }

// StokesDragCoefficientF32 calls the Rust stokes_drag_coefficient operation; inputs use consistent units.
func StokesDragCoefficientF32(re float32) (float32, error) { return call(3, 0, re) }

// OseenDragCoefficient calls the Rust oseen_drag_coefficient operation; inputs use consistent units.
func OseenDragCoefficient(re float64) (float64, error) { return call(4, 0, re) }

// OseenDragCoefficientF32 calls the Rust oseen_drag_coefficient operation; inputs use consistent units.
func OseenDragCoefficientF32(re float32) (float32, error) { return call(4, 0, re) }

// SchillerNaumannDragCoefficient calls the Rust schiller_naumann_drag_coefficient operation; inputs use consistent units.
func SchillerNaumannDragCoefficient(re float64) (float64, error) { return call(5, 0, re) }

// SchillerNaumannDragCoefficientF32 calls the Rust schiller_naumann_drag_coefficient operation; inputs use consistent units.
func SchillerNaumannDragCoefficientF32(re float32) (float32, error) { return call(5, 0, re) }

// CliftGauvinDragCoefficient calls the Rust clift_gauvin_drag_coefficient operation; inputs use consistent units.
func CliftGauvinDragCoefficient(re float64) (float64, error) { return call(6, 0, re) }

// CliftGauvinDragCoefficientF32 calls the Rust clift_gauvin_drag_coefficient operation; inputs use consistent units.
func CliftGauvinDragCoefficientF32(re float32) (float32, error) { return call(6, 0, re) }

// HaiderLevenspielDragCoefficient calls the Rust haider_levenspiel_drag_coefficient operation; inputs use consistent units.
func HaiderLevenspielDragCoefficient(re float64) (float64, error) { return call(7, 0, re) }

// HaiderLevenspielDragCoefficientF32 calls the Rust haider_levenspiel_drag_coefficient operation; inputs use consistent units.
func HaiderLevenspielDragCoefficientF32(re float32) (float32, error) { return call(7, 0, re) }

// MorrisonDragCoefficient calls the Rust morrison_drag_coefficient operation; inputs use consistent units.
func MorrisonDragCoefficient(re float64) (float64, error) { return call(8, 0, re) }

// MorrisonDragCoefficientF32 calls the Rust morrison_drag_coefficient operation; inputs use consistent units.
func MorrisonDragCoefficientF32(re float32) (float32, error) { return call(8, 0, re) }

// ChengDragCoefficient calls the Rust cheng_drag_coefficient operation; inputs use consistent units.
func ChengDragCoefficient(re float64) (float64, error) { return call(9, 0, re) }

// ChengDragCoefficientF32 calls the Rust cheng_drag_coefficient operation; inputs use consistent units.
func ChengDragCoefficientF32(re float32) (float32, error) { return call(9, 0, re) }

// KhanRichardsonDragCoefficient calls the Rust khan_richardson_drag_coefficient operation; inputs use consistent units.
func KhanRichardsonDragCoefficient(re float64) (float64, error) { return call(10, 0, re) }

// KhanRichardsonDragCoefficientF32 calls the Rust khan_richardson_drag_coefficient operation; inputs use consistent units.
func KhanRichardsonDragCoefficientF32(re float32) (float32, error) { return call(10, 0, re) }

// SwameeOjhaDragCoefficient calls the Rust swamee_ojha_drag_coefficient operation; inputs use consistent units.
func SwameeOjhaDragCoefficient(re float64) (float64, error) { return call(11, 0, re) }

// SwameeOjhaDragCoefficientF32 calls the Rust swamee_ojha_drag_coefficient operation; inputs use consistent units.
func SwameeOjhaDragCoefficientF32(re float32) (float32, error) { return call(11, 0, re) }

// RouseDragCoefficient calls the Rust rouse_drag_coefficient operation; inputs use consistent units.
func RouseDragCoefficient(re float64) (float64, error) { return call(12, 0, re) }

// RouseDragCoefficientF32 calls the Rust rouse_drag_coefficient operation; inputs use consistent units.
func RouseDragCoefficientF32(re float32) (float32, error) { return call(12, 0, re) }

// HaiderLevenspielShapeDragCoefficient calls the Rust haider_levenspiel_shape_drag_coefficient operation; inputs use consistent units.
func HaiderLevenspielShapeDragCoefficient(re float64, sphericity float64) (float64, error) {
	return call(13, 0, re, sphericity)
}

// HaiderLevenspielShapeDragCoefficientF32 calls the Rust haider_levenspiel_shape_drag_coefficient operation; inputs use consistent units.
func HaiderLevenspielShapeDragCoefficientF32(re float32, sphericity float32) (float32, error) {
	return call(13, 0, re, sphericity)
}

// GanserDragCoefficient calls the Rust ganser_drag_coefficient operation; inputs use consistent units.
func GanserDragCoefficient(re float64, sphericity float64) (float64, error) {
	return call(14, 0, re, sphericity)
}

// GanserDragCoefficientF32 calls the Rust ganser_drag_coefficient operation; inputs use consistent units.
func GanserDragCoefficientF32(re float32, sphericity float32) (float32, error) {
	return call(14, 0, re, sphericity)
}

// ErgunMinimumFluidizationReynolds calls the Rust ergun_minimum_fluidization_reynolds operation; inputs use consistent units.
func ErgunMinimumFluidizationReynolds(ar float64, voidage float64, sphericity float64) (float64, error) {
	return call(15, 0, ar, voidage, sphericity)
}

// ErgunMinimumFluidizationReynoldsF32 calls the Rust ergun_minimum_fluidization_reynolds operation; inputs use consistent units.
func ErgunMinimumFluidizationReynoldsF32(ar float32, voidage float32, sphericity float32) (float32, error) {
	return call(15, 0, ar, voidage, sphericity)
}

// WenYuMinimumFluidizationReynolds calls the Rust wen_yu_minimum_fluidization_reynolds operation; inputs use consistent units.
func WenYuMinimumFluidizationReynolds(ar float64) (float64, error) { return call(16, 0, ar) }

// WenYuMinimumFluidizationReynoldsF32 calls the Rust wen_yu_minimum_fluidization_reynolds operation; inputs use consistent units.
func WenYuMinimumFluidizationReynoldsF32(ar float32) (float32, error) { return call(16, 0, ar) }

// ChitesterMinimumFluidizationReynolds calls the Rust chitester_minimum_fluidization_reynolds operation; inputs use consistent units.
func ChitesterMinimumFluidizationReynolds(ar float64) (float64, error) { return call(17, 0, ar) }

// ChitesterMinimumFluidizationReynoldsF32 calls the Rust chitester_minimum_fluidization_reynolds operation; inputs use consistent units.
func ChitesterMinimumFluidizationReynoldsF32(ar float32) (float32, error) { return call(17, 0, ar) }

// GraceMinimumFluidizationReynolds calls the Rust grace_minimum_fluidization_reynolds operation; inputs use consistent units.
func GraceMinimumFluidizationReynolds(ar float64) (float64, error) { return call(18, 0, ar) }

// GraceMinimumFluidizationReynoldsF32 calls the Rust grace_minimum_fluidization_reynolds operation; inputs use consistent units.
func GraceMinimumFluidizationReynoldsF32(ar float32) (float32, error) { return call(18, 0, ar) }

// RichardsonZakiExponent calls the Rust richardson_zaki_exponent operation; inputs use consistent units.
func RichardsonZakiExponent(re float64, wallRatio float64) (float64, error) {
	return call(19, 0, re, wallRatio)
}

// RichardsonZakiExponentF32 calls the Rust richardson_zaki_exponent operation; inputs use consistent units.
func RichardsonZakiExponentF32(re float32, wallRatio float32) (float32, error) {
	return call(19, 0, re, wallRatio)
}

// GarsideAlDibouniExponent calls the Rust garside_al_dibouni_exponent operation; inputs use consistent units.
func GarsideAlDibouniExponent(re float64) (float64, error) { return call(20, 0, re) }

// GarsideAlDibouniExponentF32 calls the Rust garside_al_dibouni_exponent operation; inputs use consistent units.
func GarsideAlDibouniExponentF32(re float32) (float32, error) { return call(20, 0, re) }

// RoweExponent calls the Rust rowe_exponent operation; inputs use consistent units.
func RoweExponent(re float64) (float64, error) { return call(21, 0, re) }

// RoweExponentF32 calls the Rust rowe_exponent operation; inputs use consistent units.
func RoweExponentF32(re float32) (float32, error) { return call(21, 0, re) }

// HinderedSettlingVelocity calls the Rust hindered_settling_velocity operation; inputs use consistent units.
func HinderedSettlingVelocity(vTerminal float64, voidage float64, n float64) (float64, error) {
	return call(22, 0, vTerminal, voidage, n)
}

// HinderedSettlingVelocityF32 calls the Rust hindered_settling_velocity operation; inputs use consistent units.
func HinderedSettlingVelocityF32(vTerminal float32, voidage float32, n float32) (float32, error) {
	return call(22, 0, vTerminal, voidage, n)
}

// ExpandedBedVoidage calls the Rust expanded_bed_voidage operation; inputs use consistent units.
func ExpandedBedVoidage(velocity float64, vTerminal float64, n float64) (float64, error) {
	return call(23, 0, velocity, vTerminal, n)
}

// ExpandedBedVoidageF32 calls the Rust expanded_bed_voidage operation; inputs use consistent units.
func ExpandedBedVoidageF32(velocity float32, vTerminal float32, n float32) (float32, error) {
	return call(23, 0, velocity, vTerminal, n)
}

// ErgunPressureGradient calls the Rust ergun_pressure_gradient operation; inputs use consistent units.
func ErgunPressureGradient(diameter float64, voidage float64, velocity float64, rhoFluid float64, mu float64) (float64, error) {
	return call(24, 0, diameter, voidage, velocity, rhoFluid, mu)
}

// ErgunPressureGradientF32 calls the Rust ergun_pressure_gradient operation; inputs use consistent units.
func ErgunPressureGradientF32(diameter float32, voidage float32, velocity float32, rhoFluid float32, mu float32) (float32, error) {
	return call(24, 0, diameter, voidage, velocity, rhoFluid, mu)
}

// KtaPressureGradient calls the Rust kta_pressure_gradient operation; inputs use consistent units.
func KtaPressureGradient(diameter float64, voidage float64, velocity float64, rhoFluid float64, mu float64) (float64, error) {
	return call(25, 0, diameter, voidage, velocity, rhoFluid, mu)
}

// KtaPressureGradientF32 calls the Rust kta_pressure_gradient operation; inputs use consistent units.
func KtaPressureGradientF32(diameter float32, voidage float32, velocity float32, rhoFluid float32, mu float32) (float32, error) {
	return call(25, 0, diameter, voidage, velocity, rhoFluid, mu)
}

// KozenyCarmanPressureGradient calls the Rust kozeny_carman_pressure_gradient operation; inputs use consistent units.
func KozenyCarmanPressureGradient(diameter float64, voidage float64, velocity float64, rhoFluid float64, mu float64) (float64, error) {
	return call(26, 0, diameter, voidage, velocity, rhoFluid, mu)
}

// KozenyCarmanPressureGradientF32 calls the Rust kozeny_carman_pressure_gradient operation; inputs use consistent units.
func KozenyCarmanPressureGradientF32(diameter float32, voidage float32, velocity float32, rhoFluid float32, mu float32) (float32, error) {
	return call(26, 0, diameter, voidage, velocity, rhoFluid, mu)
}

// ErgunSuperficialVelocity calls the Rust ergun_superficial_velocity operation; inputs use consistent units.
func ErgunSuperficialVelocity(diameter float64, voidage float64, gradient float64, rhoFluid float64, mu float64) (float64, error) {
	return call(27, 0, diameter, voidage, gradient, rhoFluid, mu)
}

// ErgunSuperficialVelocityF32 calls the Rust ergun_superficial_velocity operation; inputs use consistent units.
func ErgunSuperficialVelocityF32(diameter float32, voidage float32, gradient float32, rhoFluid float32, mu float32) (float32, error) {
	return call(27, 0, diameter, voidage, gradient, rhoFluid, mu)
}

// StokesRelaxationTime calls the Rust stokes_relaxation_time operation; inputs use consistent units.
func StokesRelaxationTime(diameter float64, rhoParticle float64, mu float64) (float64, error) {
	return call(28, 0, diameter, rhoParticle, mu)
}

// StokesRelaxationTimeF32 calls the Rust stokes_relaxation_time operation; inputs use consistent units.
func StokesRelaxationTimeF32(diameter float32, rhoParticle float32, mu float32) (float32, error) {
	return call(28, 0, diameter, rhoParticle, mu)
}

// StokesTransientVelocity calls the Rust stokes_transient_velocity operation; inputs use consistent units.
func StokesTransientVelocity(time float64, tau float64, v0 float64, vTerminal float64) (float64, error) {
	return call(29, 0, time, tau, v0, vTerminal)
}

// StokesTransientVelocityF32 calls the Rust stokes_transient_velocity operation; inputs use consistent units.
func StokesTransientVelocityF32(time float32, tau float32, v0 float32, vTerminal float32) (float32, error) {
	return call(29, 0, time, tau, v0, vTerminal)
}

// StokesTransientDistance calls the Rust stokes_transient_distance operation; inputs use consistent units.
func StokesTransientDistance(time float64, tau float64, v0 float64, vTerminal float64) (float64, error) {
	return call(30, 0, time, tau, v0, vTerminal)
}

// StokesTransientDistanceF32 calls the Rust stokes_transient_distance operation; inputs use consistent units.
func StokesTransientDistanceF32(time float32, tau float32, v0 float32, vTerminal float32) (float32, error) {
	return call(30, 0, time, tau, v0, vTerminal)
}

// StokesTerminalVelocity calls the Rust stokes_terminal_velocity operation; inputs use consistent units.
func StokesTerminalVelocity(diameter float64, rhoParticle float64, rhoFluid float64, mu float64, g float64) (float64, error) {
	return call(31, 0, diameter, rhoParticle, rhoFluid, mu, g)
}

// StokesTerminalVelocityF32 calls the Rust stokes_terminal_velocity operation; inputs use consistent units.
func StokesTerminalVelocityF32(diameter float32, rhoParticle float32, rhoFluid float32, mu float32, g float32) (float32, error) {
	return call(31, 0, diameter, rhoParticle, rhoFluid, mu, g)
}

// DragCoefficient calls the Rust drag_coefficient operation; inputs use consistent units.
func DragCoefficient(law fp.DragLaw[float64], re float64) (float64, error) {
	return call(32, 0, lawCode(law), law.Sphericity, re)
}

// DragCoefficientF32 calls the Rust drag_coefficient operation; inputs use consistent units.
func DragCoefficientF32(law fp.DragLaw[float32], re float32) (float32, error) {
	return call(32, 0, lawCode(law), law.Sphericity, re)
}

// SettlingVelocity calls the Rust settling_velocity operation; inputs use consistent units.
func SettlingVelocity(law fp.DragLaw[float64], diameter float64, rhoParticle float64, rhoFluid float64, mu float64, g float64) (float64, error) {
	return call(33, 0, lawCode(law), law.Sphericity, diameter, rhoParticle, rhoFluid, mu, g)
}

// SettlingVelocityF32 calls the Rust settling_velocity operation; inputs use consistent units.
func SettlingVelocityF32(law fp.DragLaw[float32], diameter float32, rhoParticle float32, rhoFluid float32, mu float32, g float32) (float32, error) {
	return call(33, 0, lawCode(law), law.Sphericity, diameter, rhoParticle, rhoFluid, mu, g)
}

// TerminalReynoldsNumber calls the Rust terminal_reynolds_number operation; inputs use consistent units.
func TerminalReynoldsNumber(ar float64, reMax float64, drag func(float64) (float64, error)) (float64, error) {
	return callback(34, drag, ar, reMax)
}

// TerminalReynoldsNumberF32 calls the Rust terminal_reynolds_number operation; inputs use consistent units.
func TerminalReynoldsNumberF32(ar float32, reMax float32, drag func(float32) (float32, error)) (float32, error) {
	return callback(34, drag, ar, reMax)
}

// TerminalVelocity calls the Rust terminal_velocity operation; inputs use consistent units.
func TerminalVelocity(diameter float64, rhoParticle float64, rhoFluid float64, mu float64, g float64, reMax float64, drag func(float64) (float64, error)) (float64, error) {
	return callback(35, drag, diameter, rhoParticle, rhoFluid, mu, g, reMax)
}

// TerminalVelocityF32 calls the Rust terminal_velocity operation; inputs use consistent units.
func TerminalVelocityF32(diameter float32, rhoParticle float32, rhoFluid float32, mu float32, g float32, reMax float32, drag func(float32) (float32, error)) (float32, error) {
	return callback(35, drag, diameter, rhoParticle, rhoFluid, mu, g, reMax)
}
