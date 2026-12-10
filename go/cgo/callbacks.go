//go:build cgo

package fluidparticlescgo

/*
#include <stdint.h>
*/
import "C"

import (
	"math"
	"runtime/cgo"
	"unsafe"

	fp "github.com/ricemath/ricemath-fluid-particles-rust/go"
)

type callbackState[T fp.Float] struct {
	drag       func(T) (T, error)
	err        error
	panicked   bool
	panicValue any
}

func (s *callbackState[T]) invoke(re T) (out T) {
	out = T(math.NaN())
	if s.panicked || s.err != nil {
		return out
	}
	completed := false
	defer func() {
		if !completed {
			s.panicValue = recover()
			s.panicked = true
			out = T(math.NaN())
		}
	}()
	value, err := s.drag(re)
	completed = true
	if err != nil {
		s.err = err
		return out
	}
	return value
}

//export goDrag
func goDrag(re C.double, ctx unsafe.Pointer) C.double {
	// ctx points to C-owned uintptr_t storage valid for this synchronous callback.
	handle := cgo.Handle(*(*C.uintptr_t)(ctx))
	state, ok := handle.Value().(*callbackState[float64])
	if !ok {
		return C.double(math.NaN())
	}
	return C.double(state.invoke(float64(re)))
}

//export goDragF32
func goDragF32(re C.float, ctx unsafe.Pointer) C.float {
	// ctx points to C-owned uintptr_t storage valid for this synchronous callback.
	handle := cgo.Handle(*(*C.uintptr_t)(ctx))
	state, ok := handle.Value().(*callbackState[float32])
	if !ok {
		return C.float(math.NaN())
	}
	return C.float(state.invoke(float32(re)))
}
