package fluidparticles

// DragLawKind identifies a dimensionless Cd(Re) correlation. Ceylan is excluded
// because its positive lower Re limit cannot be used by the settling solver.
type DragLawKind uint8

const (
	// DragLawStokes selects the Stokes correlation.
	DragLawStokes DragLawKind = iota
	// DragLawOseen selects the Oseen correlation.
	DragLawOseen
	// DragLawSchillerNaumann selects the SchillerNaumann correlation.
	DragLawSchillerNaumann
	// DragLawCliftGauvin selects the CliftGauvin correlation.
	DragLawCliftGauvin
	// DragLawHaiderLevenspiel selects the HaiderLevenspiel correlation.
	DragLawHaiderLevenspiel
	// DragLawMorrison selects the Morrison correlation.
	DragLawMorrison
	// DragLawCheng selects the Cheng correlation.
	DragLawCheng
	// DragLawKhanRichardson selects the KhanRichardson correlation.
	DragLawKhanRichardson
	// DragLawSwameeOjha selects the SwameeOjha correlation.
	DragLawSwameeOjha
	// DragLawRouse selects the Rouse correlation.
	DragLawRouse
	// DragLawEngelundHansen selects the EngelundHansen correlation.
	DragLawEngelundHansen
	// DragLawGraf selects the Graf correlation.
	DragLawGraf
	// DragLawMikhailovFreire selects the MikhailovFreire correlation.
	DragLawMikhailovFreire
	// DragLawAlmedeij selects the Almedeij correlation.
	DragLawAlmedeij
	// DragLawHolzerSommerfeld selects the HolzerSommerfeld correlation.
	DragLawHolzerSommerfeld
	// DragLawTranCong selects the TranCong correlation.
	DragLawTranCong
	// DragLawHaiderLevenspielShape selects the HaiderLevenspielShape correlation.
	DragLawHaiderLevenspielShape
	// DragLawGanser selects the Ganser correlation.
	DragLawGanser
)

// DragLaw selects Cd(Re) and its Reynolds range. Shape parameters are dimensionless;
// construction does not validate them. Evaluation returns the selected law's errors.
// The zero value selects Stokes. Use constructors to set the relevant shape fields.
type DragLaw[T Float] struct {
	Kind                DragLawKind
	Sphericity          T
	CrosswiseSphericity T
	DiameterRatio       T
	Circularity         T
}

// NewStokesDragLaw selects Stokes Cd(Re), dimensionless; validation is deferred to evaluation.
func NewStokesDragLaw[T Float]() DragLaw[T] {
	return DragLaw[T]{Kind: DragLawStokes}
}

// NewOseenDragLaw selects Oseen Cd(Re), dimensionless; validation is deferred to evaluation.
func NewOseenDragLaw[T Float]() DragLaw[T] {
	return DragLaw[T]{Kind: DragLawOseen}
}

// NewSchillerNaumannDragLaw selects SchillerNaumann Cd(Re), dimensionless; validation is deferred to evaluation.
func NewSchillerNaumannDragLaw[T Float]() DragLaw[T] {
	return DragLaw[T]{Kind: DragLawSchillerNaumann}
}

// NewCliftGauvinDragLaw selects CliftGauvin Cd(Re), dimensionless; validation is deferred to evaluation.
func NewCliftGauvinDragLaw[T Float]() DragLaw[T] {
	return DragLaw[T]{Kind: DragLawCliftGauvin}
}

// NewHaiderLevenspielDragLaw selects HaiderLevenspiel Cd(Re), dimensionless; validation is deferred to evaluation.
func NewHaiderLevenspielDragLaw[T Float]() DragLaw[T] {
	return DragLaw[T]{Kind: DragLawHaiderLevenspiel}
}

// NewMorrisonDragLaw selects Morrison Cd(Re), dimensionless; validation is deferred to evaluation.
func NewMorrisonDragLaw[T Float]() DragLaw[T] {
	return DragLaw[T]{Kind: DragLawMorrison}
}

// NewChengDragLaw selects Cheng Cd(Re), dimensionless; validation is deferred to evaluation.
func NewChengDragLaw[T Float]() DragLaw[T] {
	return DragLaw[T]{Kind: DragLawCheng}
}

// NewKhanRichardsonDragLaw selects KhanRichardson Cd(Re), dimensionless; validation is deferred to evaluation.
func NewKhanRichardsonDragLaw[T Float]() DragLaw[T] {
	return DragLaw[T]{Kind: DragLawKhanRichardson}
}

// NewSwameeOjhaDragLaw selects SwameeOjha Cd(Re), dimensionless; validation is deferred to evaluation.
func NewSwameeOjhaDragLaw[T Float]() DragLaw[T] {
	return DragLaw[T]{Kind: DragLawSwameeOjha}
}

// NewRouseDragLaw selects Rouse Cd(Re), dimensionless; validation is deferred to evaluation.
func NewRouseDragLaw[T Float]() DragLaw[T] {
	return DragLaw[T]{Kind: DragLawRouse}
}

// NewEngelundHansenDragLaw selects EngelundHansen Cd(Re), dimensionless; validation is deferred to evaluation.
func NewEngelundHansenDragLaw[T Float]() DragLaw[T] {
	return DragLaw[T]{Kind: DragLawEngelundHansen}
}

// NewGrafDragLaw selects Graf Cd(Re), dimensionless; validation is deferred to evaluation.
func NewGrafDragLaw[T Float]() DragLaw[T] {
	return DragLaw[T]{Kind: DragLawGraf}
}

// NewMikhailovFreireDragLaw selects MikhailovFreire Cd(Re), dimensionless; validation is deferred to evaluation.
func NewMikhailovFreireDragLaw[T Float]() DragLaw[T] {
	return DragLaw[T]{Kind: DragLawMikhailovFreire}
}

// NewAlmedeijDragLaw selects Almedeij Cd(Re), dimensionless; validation is deferred to evaluation.
func NewAlmedeijDragLaw[T Float]() DragLaw[T] {
	return DragLaw[T]{Kind: DragLawAlmedeij}
}

// NewHolzerSommerfeldDragLaw selects HolzerSommerfeld Cd(Re), dimensionless; validation is deferred to evaluation.
func NewHolzerSommerfeldDragLaw[T Float](sphericity, crosswiseSphericity T) DragLaw[T] {
	return DragLaw[T]{Kind: DragLawHolzerSommerfeld, Sphericity: sphericity, CrosswiseSphericity: crosswiseSphericity}
}

// NewTranCongDragLaw selects TranCong Cd(Re), dimensionless; validation is deferred to evaluation.
func NewTranCongDragLaw[T Float](diameterRatio, circularity T) DragLaw[T] {
	return DragLaw[T]{Kind: DragLawTranCong, DiameterRatio: diameterRatio, Circularity: circularity}
}

// NewHaiderLevenspielShapeDragLaw selects HaiderLevenspielShape Cd(Re), dimensionless; validation is deferred to evaluation.
func NewHaiderLevenspielShapeDragLaw[T Float](sphericity T) DragLaw[T] {
	return DragLaw[T]{Kind: DragLawHaiderLevenspielShape, Sphericity: sphericity}
}

// NewGanserDragLaw selects Ganser Cd(Re), dimensionless; validation is deferred to evaluation.
func NewGanserDragLaw[T Float](sphericity T) DragLaw[T] {
	return DragLaw[T]{Kind: DragLawGanser, Sphericity: sphericity}
}

// ReMax returns the inclusive dimensionless upper Reynolds limit of the law.
// It does not validate shape parameters; an unknown Kind returns zero.
func (law DragLaw[T]) ReMax() T {
	switch law.Kind {
	case DragLawStokes:
		return fromF64[T](1)
	case DragLawOseen:
		return fromF64[T](5)
	case DragLawSchillerNaumann:
		return fromF64[T](1000)
	case DragLawCliftGauvin:
		return fromF64[T](300000.0)
	case DragLawHaiderLevenspiel:
		return fromF64[T](260000.0)
	case DragLawMorrison:
		return fromF64[T](1000000.0)
	case DragLawCheng:
		return fromF64[T](200000.0)
	case DragLawKhanRichardson:
		return fromF64[T](100000.0)
	case DragLawSwameeOjha:
		return fromF64[T](150000.0)
	case DragLawRouse:
		return fromF64[T](200000.0)
	case DragLawEngelundHansen:
		return fromF64[T](200000.0)
	case DragLawGraf:
		return fromF64[T](200000.0)
	case DragLawMikhailovFreire:
		return fromF64[T](118300)
	case DragLawAlmedeij:
		return fromF64[T](1000000.0)
	case DragLawHolzerSommerfeld:
		return fromF64[T](300000.0)
	case DragLawTranCong:
		return fromF64[T](1500)
	case DragLawHaiderLevenspielShape:
		return fromF64[T](260000.0)
	case DragLawGanser:
		return fromF64[T](100000.0)
	default:
		return 0
	}
}

// DragCoefficient returns dimensionless Cd(Re) from the selected law, preserving its arithmetic.
// InvalidInputError names nonfinite/nonpositive re or invalid shape inputs;
// OutOfRangeError names re or a shape parameter outside the correlation's range;
// NoValueError reports nonfinite results. An unknown Kind is InvalidInputError on law.
func DragCoefficient[T Float](law DragLaw[T], re T) (T, error) {
	switch law.Kind {
	case DragLawStokes:
		return StokesDragCoefficient(re)
	case DragLawOseen:
		return OseenDragCoefficient(re)
	case DragLawSchillerNaumann:
		return SchillerNaumannDragCoefficient(re)
	case DragLawCliftGauvin:
		return CliftGauvinDragCoefficient(re)
	case DragLawHaiderLevenspiel:
		return HaiderLevenspielDragCoefficient(re)
	case DragLawMorrison:
		return MorrisonDragCoefficient(re)
	case DragLawCheng:
		return ChengDragCoefficient(re)
	case DragLawKhanRichardson:
		return KhanRichardsonDragCoefficient(re)
	case DragLawSwameeOjha:
		return SwameeOjhaDragCoefficient(re)
	case DragLawRouse:
		return RouseDragCoefficient(re)
	case DragLawEngelundHansen:
		return EngelundHansenDragCoefficient(re)
	case DragLawGraf:
		return GrafDragCoefficient(re)
	case DragLawMikhailovFreire:
		return MikhailovFreireDragCoefficient(re)
	case DragLawAlmedeij:
		return AlmedeijDragCoefficient(re)
	case DragLawHolzerSommerfeld:
		return HolzerSommerfeldDragCoefficient(re, law.Sphericity, law.CrosswiseSphericity)
	case DragLawTranCong:
		return TranCongDragCoefficient(re, law.DiameterRatio, law.Circularity)
	case DragLawHaiderLevenspielShape:
		return HaiderLevenspielShapeDragCoefficient(re, law.Sphericity)
	case DragLawGanser:
		return GanserDragCoefficient(re, law.Sphericity)
	default:
		return 0, &InvalidInputError{"law", "unknown drag law kind"}
	}
}

// SettlingVelocity returns terminal speed, (Re/diameter)(mu/rhoFluid), in consistent units (SI: m/s).
// Positive diameter, densities, mu and g are checked in order; equal densities give zero.
// InvalidInputError names invalid physical or shape inputs; OutOfRangeError names ar
// when the root exceeds ReMax. NoValueError reports overflow or bracket failure.
// Errors from the selected drag correlation propagate unchanged.
func SettlingVelocity[T Float](law DragLaw[T], diameter, rhoParticle, rhoFluid, mu, g T) (T, error) {
	return TerminalVelocity(diameter, rhoParticle, rhoFluid, mu, g, law.ReMax(), func(re T) (T, error) { return DragCoefficient(law, re) })
}
