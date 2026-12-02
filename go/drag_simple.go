package fluidparticles

// ChengDragCoefficient returns dimensionless Cd = (24/re)(1+0.27re)^0.43 - 0.47expm1(-0.04re^0.38), 0 < re <= 2e5.
// Errors: InvalidInputError for nonfinite/nonpositive re, OutOfRangeError above range, NoValueError on overflow.
func ChengDragCoefficient[T Float](re T) (T, error) {
	return checkedDrag(re, 2e5, func() T {
		stokes := fromF64[T](24) / re
		y := fromF64[T](0.04) * powf(re, fromF64[T](0.38))
		return T(stokes*powf(1+T(fromF64[T](0.27)*re), fromF64[T](0.43))) - fromF64[T](0.47)*expM1(-y)
	})
}

// KhanRichardsonDragCoefficient returns dimensionless Cd = (2.49re^-0.328+0.34re^0.067)^3.18, 0 < re <= 1e5.
// Errors: InvalidInputError for nonfinite/nonpositive re, OutOfRangeError above range, NoValueError on overflow.
func KhanRichardsonDragCoefficient[T Float](re T) (T, error) {
	return checkedDrag(re, 1e5, func() T {
		return powf(T(fromF64[T](2.49)*powf(re, fromF64[T](-0.328)))+fromF64[T](0.34)*powf(re, fromF64[T](0.067)), fromF64[T](3.18))
	})
}

// SwameeOjhaDragCoefficient returns dimensionless Cd = 0.5[16((24/re)^1.6+(130/re)^0.72)^2.5+((40000/re)^2+1)^-0.25]^0.25, 0 < re <= 1.5e5.
// The factored evaluation avoids overflow at small re in float32.
// Errors: InvalidInputError for nonfinite/nonpositive re, OutOfRangeError above range, NoValueError on overflow.
func SwameeOjhaDragCoefficient[T Float](re T) (T, error) {
	return checkedDrag(re, 1.5e5, func() T {
		u := fromF64[T](24) / re
		r := powf(fromF64[T](130)/re, fromF64[T](0.72)) * powf(re/fromF64[T](24), fromF64[T](1.6))
		b := powf(powf(fromF64[T](40000)/re, fromF64[T](2))+1, fromF64[T](-0.25))
		q := b * powf(re/fromF64[T](24), fromF64[T](4)) / (fromF64[T](16) * powf(1+r, fromF64[T](2.5)))
		return u * powf(1+r, fromF64[T](0.625)) * powf(1+q, fromF64[T](0.25))
	})
}

// RouseDragCoefficient returns dimensionless Cd = 24/re + 3/sqrt(re) + 0.34, 0 < re <= 2e5.
// Errors: InvalidInputError for nonfinite/nonpositive re, OutOfRangeError above range, NoValueError on overflow.
func RouseDragCoefficient[T Float](re T) (T, error) {
	return checkedDrag(re, 2e5, func() T { return (fromF64[T](24)/re + fromF64[T](3)/sqrt(re)) + fromF64[T](0.34) })
}

// EngelundHansenDragCoefficient returns dimensionless Cd = 24/re + 1.5, 0 < re <= 2e5.
// Errors: InvalidInputError for nonfinite/nonpositive re, OutOfRangeError above range, NoValueError on overflow.
func EngelundHansenDragCoefficient[T Float](re T) (T, error) {
	return checkedDrag(re, 2e5, func() T { return fromF64[T](24)/re + fromF64[T](1.5) })
}

// GrafDragCoefficient returns dimensionless Cd = 24/re + 7.3/(1+sqrt(re)) + 0.25, 0 < re <= 2e5.
// Errors: InvalidInputError for nonfinite/nonpositive re, OutOfRangeError above range, NoValueError on overflow.
func GrafDragCoefficient[T Float](re T) (T, error) {
	return checkedDrag(re, 2e5, func() T { return (fromF64[T](24)/re + fromF64[T](7.3)/(1+sqrt(re))) + fromF64[T](0.25) })
}

// MikhailovFreireDragCoefficient returns dimensionless Cd = (3808/681)a/b/re,
// a=1617933/2030+re(178861/1063+1219re/1084), b=77531/422+re(13529/976-re/71154), 0 < re <= 118300.
// Errors: InvalidInputError for nonfinite/nonpositive re, OutOfRangeError above range, NoValueError on overflow.
func MikhailovFreireDragCoefficient[T Float](re T) (T, error) {
	return checkedDrag(re, 118300, func() T {
		a := fromF64[T](1617933.0/2030) + T(re*(fromF64[T](178861.0/1063)+T(fromF64[T](1219.0/1084)*re)))
		b := fromF64[T](77531.0/422) + T(re*(fromF64[T](13529.0/976)-fromF64[T](1.0/71154)*re))
		return fromF64[T](3808.0/681) * a / b / re
	})
}
