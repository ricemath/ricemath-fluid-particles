package fluidparticles

// DragLawKind identifies a dimensionless Cd(Re) correlation. Ceylan is excluded
// because its positive lower Re limit cannot be used by the settling solver.
type DragLawKind uint8

const (
	DragLawStokes                DragLawKind = iota // DragLawStokes selects the Stokes correlation.
	DragLawOseen                                    // DragLawOseen selects the Oseen correlation.
	DragLawSchillerNaumann                          // DragLawSchillerNaumann selects the SchillerNaumann correlation.
	DragLawCliftGauvin                              // DragLawCliftGauvin selects the CliftGauvin correlation.
	DragLawHaiderLevenspiel                         // DragLawHaiderLevenspiel selects the HaiderLevenspiel correlation.
	DragLawMorrison                                 // DragLawMorrison selects the Morrison correlation.
	DragLawCheng                                    // DragLawCheng selects the Cheng correlation.
	DragLawKhanRichardson                           // DragLawKhanRichardson selects the KhanRichardson correlation.
	DragLawSwameeOjha                               // DragLawSwameeOjha selects the SwameeOjha correlation.
	DragLawRouse                                    // DragLawRouse selects the Rouse correlation.
	DragLawEngelundHansen                           // DragLawEngelundHansen selects the EngelundHansen correlation.
	DragLawGraf                                     // DragLawGraf selects the Graf correlation.
	DragLawMikhailovFreire                          // DragLawMikhailovFreire selects the MikhailovFreire correlation.
	DragLawAlmedeij                                 // DragLawAlmedeij selects the Almedeij correlation.
	DragLawHolzerSommerfeld                         // DragLawHolzerSommerfeld selects the HolzerSommerfeld correlation.
	DragLawTranCong                                 // DragLawTranCong selects the TranCong correlation.
	DragLawHaiderLevenspielShape                    // DragLawHaiderLevenspielShape selects the HaiderLevenspielShape correlation.
	DragLawGanser                                   // DragLawGanser selects the Ganser correlation.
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
func NewStokesDragLaw[T Float]() DragLaw[T] { return DragLaw[T]{Kind: DragLawStokes} }

// NewOseenDragLaw selects Oseen Cd(Re), dimensionless; validation is deferred to evaluation.
func NewOseenDragLaw[T Float]() DragLaw[T] { return DragLaw[T]{Kind: DragLawOseen} }

// NewSchillerNaumannDragLaw selects SchillerNaumann Cd(Re), dimensionless; validation is deferred to evaluation.
func NewSchillerNaumannDragLaw[T Float]() DragLaw[T] { return DragLaw[T]{Kind: DragLawSchillerNaumann} }

// NewCliftGauvinDragLaw selects CliftGauvin Cd(Re), dimensionless; validation is deferred to evaluation.
func NewCliftGauvinDragLaw[T Float]() DragLaw[T] { return DragLaw[T]{Kind: DragLawCliftGauvin} }

// NewHaiderLevenspielDragLaw selects HaiderLevenspiel Cd(Re), dimensionless; validation is deferred to evaluation.
func NewHaiderLevenspielDragLaw[T Float]() DragLaw[T] {
	return DragLaw[T]{Kind: DragLawHaiderLevenspiel}
}

// NewMorrisonDragLaw selects Morrison Cd(Re), dimensionless; validation is deferred to evaluation.
func NewMorrisonDragLaw[T Float]() DragLaw[T] { return DragLaw[T]{Kind: DragLawMorrison} }

// NewChengDragLaw selects Cheng Cd(Re), dimensionless; validation is deferred to evaluation.
func NewChengDragLaw[T Float]() DragLaw[T] { return DragLaw[T]{Kind: DragLawCheng} }

// NewKhanRichardsonDragLaw selects KhanRichardson Cd(Re), dimensionless; validation is deferred to evaluation.
func NewKhanRichardsonDragLaw[T Float]() DragLaw[T] { return DragLaw[T]{Kind: DragLawKhanRichardson} }

// NewSwameeOjhaDragLaw selects SwameeOjha Cd(Re), dimensionless; validation is deferred to evaluation.
func NewSwameeOjhaDragLaw[T Float]() DragLaw[T] { return DragLaw[T]{Kind: DragLawSwameeOjha} }

// NewRouseDragLaw selects Rouse Cd(Re), dimensionless; validation is deferred to evaluation.
func NewRouseDragLaw[T Float]() DragLaw[T] { return DragLaw[T]{Kind: DragLawRouse} }

// NewEngelundHansenDragLaw selects EngelundHansen Cd(Re), dimensionless; validation is deferred to evaluation.
func NewEngelundHansenDragLaw[T Float]() DragLaw[T] { return DragLaw[T]{Kind: DragLawEngelundHansen} }

// NewGrafDragLaw selects Graf Cd(Re), dimensionless; validation is deferred to evaluation.
func NewGrafDragLaw[T Float]() DragLaw[T] { return DragLaw[T]{Kind: DragLawGraf} }

// NewMikhailovFreireDragLaw selects MikhailovFreire Cd(Re), dimensionless; validation is deferred to evaluation.
func NewMikhailovFreireDragLaw[T Float]() DragLaw[T] { return DragLaw[T]{Kind: DragLawMikhailovFreire} }

// NewAlmedeijDragLaw selects Almedeij Cd(Re), dimensionless; validation is deferred to evaluation.
func NewAlmedeijDragLaw[T Float]() DragLaw[T] { return DragLaw[T]{Kind: DragLawAlmedeij} }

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
	limits := [...]float64{1, 5, 1000, 3e5, 2.6e5, 1e6, 2e5, 1e5, 1.5e5, 2e5, 2e5, 2e5, 118300, 1e6, 3e5, 1500, 2.6e5, 1e5}
	if int(law.Kind) >= len(limits) {
		return 0
	}
	return fromF64[T](limits[law.Kind])
}

// DragCoefficient returns dimensionless Cd(Re) from the selected law, preserving its arithmetic.
// InvalidInputError names nonfinite/nonpositive re or invalid shape inputs;
// OutOfRangeError names re or a shape parameter outside the correlation's range;
// NoValueError reports nonfinite results. An unknown Kind is InvalidInputError on law.
func DragCoefficient[T Float](law DragLaw[T], re T) (T, error) {
	sphere := [...]func(T) (T, error){StokesDragCoefficient[T], OseenDragCoefficient[T], SchillerNaumannDragCoefficient[T], CliftGauvinDragCoefficient[T], HaiderLevenspielDragCoefficient[T], MorrisonDragCoefficient[T], ChengDragCoefficient[T], KhanRichardsonDragCoefficient[T], SwameeOjhaDragCoefficient[T], RouseDragCoefficient[T], EngelundHansenDragCoefficient[T], GrafDragCoefficient[T], MikhailovFreireDragCoefficient[T], AlmedeijDragCoefficient[T]}
	if int(law.Kind) < len(sphere) {
		return sphere[law.Kind](re)
	}
	switch law.Kind {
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
