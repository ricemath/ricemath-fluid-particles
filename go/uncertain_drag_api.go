package fluidparticles

// StokesDragCoefficientU returns the first-order uncertainty of StokesDragCoefficient for one measured Reynolds number.
func StokesDragCoefficientU[T Float](re Measured[T]) (Uncertain[T], error) {
	return dragU(StokesDragCoefficient[T], "stokes", 0.0, 1.0, re)
}

// StokesDragCoefficientPropagate returns the output and gradient of StokesDragCoefficient; a nil correlation means identity.
func StokesDragCoefficientPropagate[T Float](values, stdDev []T, correlation [][]T) (Propagated[T], error) {
	return dragPropagate(StokesDragCoefficient[T], "stokes", 0.0, 1.0, values, stdDev, correlation)
}

// OseenDragCoefficientU returns the first-order uncertainty of OseenDragCoefficient for one measured Reynolds number.
func OseenDragCoefficientU[T Float](re Measured[T]) (Uncertain[T], error) {
	return dragU(OseenDragCoefficient[T], "oseen", 0.0, 5.0, re)
}

// OseenDragCoefficientPropagate returns the output and gradient of OseenDragCoefficient; a nil correlation means identity.
func OseenDragCoefficientPropagate[T Float](values, stdDev []T, correlation [][]T) (Propagated[T], error) {
	return dragPropagate(OseenDragCoefficient[T], "oseen", 0.0, 5.0, values, stdDev, correlation)
}

// SchillerNaumannDragCoefficientU returns the first-order uncertainty of SchillerNaumannDragCoefficient for one measured Reynolds number.
func SchillerNaumannDragCoefficientU[T Float](re Measured[T]) (Uncertain[T], error) {
	return dragU(SchillerNaumannDragCoefficient[T], "schiller_naumann", 0.0, 1000.0, re)
}

// SchillerNaumannDragCoefficientPropagate returns the output and gradient of SchillerNaumannDragCoefficient; a nil correlation means identity.
func SchillerNaumannDragCoefficientPropagate[T Float](values, stdDev []T, correlation [][]T) (Propagated[T], error) {
	return dragPropagate(SchillerNaumannDragCoefficient[T], "schiller_naumann", 0.0, 1000.0, values, stdDev, correlation)
}

// CliftGauvinDragCoefficientU returns the first-order uncertainty of CliftGauvinDragCoefficient for one measured Reynolds number.
func CliftGauvinDragCoefficientU[T Float](re Measured[T]) (Uncertain[T], error) {
	return dragU(CliftGauvinDragCoefficient[T], "clift_gauvin", 0.0, 300000.0, re)
}

// CliftGauvinDragCoefficientPropagate returns the output and gradient of CliftGauvinDragCoefficient; a nil correlation means identity.
func CliftGauvinDragCoefficientPropagate[T Float](values, stdDev []T, correlation [][]T) (Propagated[T], error) {
	return dragPropagate(CliftGauvinDragCoefficient[T], "clift_gauvin", 0.0, 300000.0, values, stdDev, correlation)
}

// HaiderLevenspielDragCoefficientU returns the first-order uncertainty of HaiderLevenspielDragCoefficient for one measured Reynolds number.
func HaiderLevenspielDragCoefficientU[T Float](re Measured[T]) (Uncertain[T], error) {
	return dragU(HaiderLevenspielDragCoefficient[T], "haider_levenspiel", 0.0, 260000.0, re)
}

// HaiderLevenspielDragCoefficientPropagate returns the output and gradient of HaiderLevenspielDragCoefficient; a nil correlation means identity.
func HaiderLevenspielDragCoefficientPropagate[T Float](values, stdDev []T, correlation [][]T) (Propagated[T], error) {
	return dragPropagate(HaiderLevenspielDragCoefficient[T], "haider_levenspiel", 0.0, 260000.0, values, stdDev, correlation)
}

// MorrisonDragCoefficientU returns the first-order uncertainty of MorrisonDragCoefficient for one measured Reynolds number.
func MorrisonDragCoefficientU[T Float](re Measured[T]) (Uncertain[T], error) {
	return dragU(MorrisonDragCoefficient[T], "morrison", 0.0, 1000000.0, re)
}

// MorrisonDragCoefficientPropagate returns the output and gradient of MorrisonDragCoefficient; a nil correlation means identity.
func MorrisonDragCoefficientPropagate[T Float](values, stdDev []T, correlation [][]T) (Propagated[T], error) {
	return dragPropagate(MorrisonDragCoefficient[T], "morrison", 0.0, 1000000.0, values, stdDev, correlation)
}

// AlmedeijDragCoefficientU returns the first-order uncertainty of AlmedeijDragCoefficient for one measured Reynolds number.
func AlmedeijDragCoefficientU[T Float](re Measured[T]) (Uncertain[T], error) {
	return dragU(AlmedeijDragCoefficient[T], "almedeij", 0.0, 1000000.0, re)
}

// AlmedeijDragCoefficientPropagate returns the output and gradient of AlmedeijDragCoefficient; a nil correlation means identity.
func AlmedeijDragCoefficientPropagate[T Float](values, stdDev []T, correlation [][]T) (Propagated[T], error) {
	return dragPropagate(AlmedeijDragCoefficient[T], "almedeij", 0.0, 1000000.0, values, stdDev, correlation)
}

// CeylanDragCoefficientU returns the first-order uncertainty of CeylanDragCoefficient for one measured Reynolds number.
func CeylanDragCoefficientU[T Float](re Measured[T]) (Uncertain[T], error) {
	return dragU(CeylanDragCoefficient[T], "ceylan", 0.1, 1000000.0, re)
}

// CeylanDragCoefficientPropagate returns the output and gradient of CeylanDragCoefficient; a nil correlation means identity.
func CeylanDragCoefficientPropagate[T Float](values, stdDev []T, correlation [][]T) (Propagated[T], error) {
	return dragPropagate(CeylanDragCoefficient[T], "ceylan", 0.1, 1000000.0, values, stdDev, correlation)
}

// ChengDragCoefficientU returns the first-order uncertainty of ChengDragCoefficient for one measured Reynolds number.
func ChengDragCoefficientU[T Float](re Measured[T]) (Uncertain[T], error) {
	return dragU(ChengDragCoefficient[T], "cheng", 0.0, 200000.0, re)
}

// ChengDragCoefficientPropagate returns the output and gradient of ChengDragCoefficient; a nil correlation means identity.
func ChengDragCoefficientPropagate[T Float](values, stdDev []T, correlation [][]T) (Propagated[T], error) {
	return dragPropagate(ChengDragCoefficient[T], "cheng", 0.0, 200000.0, values, stdDev, correlation)
}

// KhanRichardsonDragCoefficientU returns the first-order uncertainty of KhanRichardsonDragCoefficient for one measured Reynolds number.
func KhanRichardsonDragCoefficientU[T Float](re Measured[T]) (Uncertain[T], error) {
	return dragU(KhanRichardsonDragCoefficient[T], "khan_richardson", 0.0, 100000.0, re)
}

// KhanRichardsonDragCoefficientPropagate returns the output and gradient of KhanRichardsonDragCoefficient; a nil correlation means identity.
func KhanRichardsonDragCoefficientPropagate[T Float](values, stdDev []T, correlation [][]T) (Propagated[T], error) {
	return dragPropagate(KhanRichardsonDragCoefficient[T], "khan_richardson", 0.0, 100000.0, values, stdDev, correlation)
}

// SwameeOjhaDragCoefficientU returns the first-order uncertainty of SwameeOjhaDragCoefficient for one measured Reynolds number.
func SwameeOjhaDragCoefficientU[T Float](re Measured[T]) (Uncertain[T], error) {
	return dragU(SwameeOjhaDragCoefficient[T], "swamee_ojha", 0.0, 150000.0, re)
}

// SwameeOjhaDragCoefficientPropagate returns the output and gradient of SwameeOjhaDragCoefficient; a nil correlation means identity.
func SwameeOjhaDragCoefficientPropagate[T Float](values, stdDev []T, correlation [][]T) (Propagated[T], error) {
	return dragPropagate(SwameeOjhaDragCoefficient[T], "swamee_ojha", 0.0, 150000.0, values, stdDev, correlation)
}

// RouseDragCoefficientU returns the first-order uncertainty of RouseDragCoefficient for one measured Reynolds number.
func RouseDragCoefficientU[T Float](re Measured[T]) (Uncertain[T], error) {
	return dragU(RouseDragCoefficient[T], "rouse", 0.0, 200000.0, re)
}

// RouseDragCoefficientPropagate returns the output and gradient of RouseDragCoefficient; a nil correlation means identity.
func RouseDragCoefficientPropagate[T Float](values, stdDev []T, correlation [][]T) (Propagated[T], error) {
	return dragPropagate(RouseDragCoefficient[T], "rouse", 0.0, 200000.0, values, stdDev, correlation)
}

// EngelundHansenDragCoefficientU returns the first-order uncertainty of EngelundHansenDragCoefficient for one measured Reynolds number.
func EngelundHansenDragCoefficientU[T Float](re Measured[T]) (Uncertain[T], error) {
	return dragU(EngelundHansenDragCoefficient[T], "engelund_hansen", 0.0, 200000.0, re)
}

// EngelundHansenDragCoefficientPropagate returns the output and gradient of EngelundHansenDragCoefficient; a nil correlation means identity.
func EngelundHansenDragCoefficientPropagate[T Float](values, stdDev []T, correlation [][]T) (Propagated[T], error) {
	return dragPropagate(EngelundHansenDragCoefficient[T], "engelund_hansen", 0.0, 200000.0, values, stdDev, correlation)
}

// GrafDragCoefficientU returns the first-order uncertainty of GrafDragCoefficient for one measured Reynolds number.
func GrafDragCoefficientU[T Float](re Measured[T]) (Uncertain[T], error) {
	return dragU(GrafDragCoefficient[T], "graf", 0.0, 200000.0, re)
}

// GrafDragCoefficientPropagate returns the output and gradient of GrafDragCoefficient; a nil correlation means identity.
func GrafDragCoefficientPropagate[T Float](values, stdDev []T, correlation [][]T) (Propagated[T], error) {
	return dragPropagate(GrafDragCoefficient[T], "graf", 0.0, 200000.0, values, stdDev, correlation)
}

// MikhailovFreireDragCoefficientU returns the first-order uncertainty of MikhailovFreireDragCoefficient for one measured Reynolds number.
func MikhailovFreireDragCoefficientU[T Float](re Measured[T]) (Uncertain[T], error) {
	return dragU(MikhailovFreireDragCoefficient[T], "mikhailov_freire", 0.0, 118300.0, re)
}

// MikhailovFreireDragCoefficientPropagate returns the output and gradient of MikhailovFreireDragCoefficient; a nil correlation means identity.
func MikhailovFreireDragCoefficientPropagate[T Float](values, stdDev []T, correlation [][]T) (Propagated[T], error) {
	return dragPropagate(MikhailovFreireDragCoefficient[T], "mikhailov_freire", 0.0, 118300.0, values, stdDev, correlation)
}
