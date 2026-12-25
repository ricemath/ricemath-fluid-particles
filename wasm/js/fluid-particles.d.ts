export declare const STATUS: Readonly<{
  OK: 0; INVALID_INPUT: 1; OUT_OF_RANGE: 2; NO_VALUE: 3; NO_CONVERGENCE: 4;
  NULL_POINTER: 5; PANIC: 6; UNKNOWN_ERROR: 7; BAD_STD_DEV: 8; BAD_CORRELATION: 9;
  UNAVAILABLE: 10; BAD_CALL: 100;
}>;
export declare const LAW: Readonly<{
  STOKES: 0; OSEEN: 1; SCHILLER_NAUMANN: 2; CLIFT_GAUVIN: 3;
  HAIDER_LEVENSPIEL: 4; MORRISON: 5; CHENG: 6; KHAN_RICHARDSON: 7;
  SWAMEE_OJHA: 8; ROUSE: 9; HAIDER_LEVENSPIEL_SHAPE: 10; GANSER: 11;
}>;
export declare class FluidParticlesError extends Error {
  name: string;
  status: number;
  kind: number;
  code: string;
  position: number;
  field: string;
  reason: string;
  constructor(status: number, code: string, field?: string, reason?: string, position?: number);
}
/** File name of the module that the npm package holds next to fluid-particles.js. */
export declare const WASM_FILE: 'fluid-particles.wasm';
/** With no argument, loads the packaged fluid-particles.wasm (Node: file read; browser: fetch). */
export declare function load(source?: BufferSource | WebAssembly.Module): Promise<FluidParticles>;

/** A measured input: a nominal value and its standard deviation. */
export interface Measured {
  value: number;
  stdDev: number;
}
/** A near_limit warning that names the input whose interval reaches a limit or a corner. */
export interface UncertainWarning {
  kind: 'near_limit';
  input: string;
  position: number;
  message: string;
}
/** Result of an uncertain call: gradient follows the plain argument order. */
export interface Uncertain {
  value: number;
  stdDev: number;
  gradient: number[];
  warnings: UncertainWarning[];
  /** Outputs without a finite uncertainty, with a reason; a single-output call throws. */
  unavailable: Array<{ output: string; reason: string }>;
}

export interface Functions {
  almedeijDragCoefficient(re: number): number;
  almedeijDragCoefficient(re: number | Measured): Uncertain;
  ceylanDragCoefficient(re: number): number;
  ceylanDragCoefficient(re: number | Measured): Uncertain;
  engelundHansenDragCoefficient(re: number): number;
  engelundHansenDragCoefficient(re: number | Measured): Uncertain;
  grafDragCoefficient(re: number): number;
  grafDragCoefficient(re: number | Measured): Uncertain;
  mikhailovFreireDragCoefficient(re: number): number;
  mikhailovFreireDragCoefficient(re: number | Measured): Uncertain;
  wenYuVoidageInertial(sphericity: number): number;
  wenYuVoidageInertial(sphericity: number | Measured): Uncertain;
  wenYuVoidageViscous(sphericity: number): number;
  wenYuVoidageViscous(sphericity: number | Measured): Uncertain;
  fluidizedBedPressureDrop(height: number, voidage: number, rho_particle: number, rho_fluid: number, g: number): number;
  fluidizedBedPressureDrop(height: number | Measured, voidage: number | Measured, rho_particle: number | Measured, rho_fluid: number | Measured, g: number | Measured): Uncertain;
  bedHeightAtVoidage(height0: number, voidage0: number, voidage: number): number;
  bedHeightAtVoidage(height0: number | Measured, voidage0: number | Measured, voidage: number | Measured): Uncertain;
  richardsonMinimumFluidizationReynolds(ar: number): number;
  richardsonMinimumFluidizationReynolds(ar: number | Measured): Uncertain;
  saxenaVogelMinimumFluidizationReynolds(ar: number): number;
  saxenaVogelMinimumFluidizationReynolds(ar: number | Measured): Uncertain;
  babuMinimumFluidizationReynolds(ar: number): number;
  babuMinimumFluidizationReynolds(ar: number | Measured): Uncertain;
  thonglimpMinimumFluidizationReynolds(ar: number): number;
  thonglimpMinimumFluidizationReynolds(ar: number | Measured): Uncertain;
  powerLawParticleReynoldsNumber(velocity: number, diameter: number, rhoFluid: number, consistency: number, flowIndex: number): number;
  powerLawParticleReynoldsNumber(velocity: number | Measured, diameter: number | Measured, rhoFluid: number | Measured, consistency: number | Measured, flowIndex: number | Measured): Uncertain;
  powerLawDragCoefficientAmu(re: number, flowIndex: number): number;
  powerLawDragCoefficientAmu(re: number | Measured, flowIndex: number | Measured): Uncertain;
  powerLawDragCoefficientKmy(re: number, flowIndex: number): number;
  powerLawDragCoefficientKmy(re: number | Measured, flowIndex: number | Measured): Uncertain;
  powerLawTerminalVelocityAmu(diameter: number, rhoParticle: number, rhoFluid: number, consistency: number, flowIndex: number, g: number): number;
  powerLawTerminalVelocityAmu(diameter: number | Measured, rhoParticle: number | Measured, rhoFluid: number | Measured, consistency: number | Measured, flowIndex: number | Measured, g: number | Measured): Uncertain;
  powerLawTerminalVelocityKmy(diameter: number, rhoParticle: number, rhoFluid: number, consistency: number, flowIndex: number, g: number): number;
  powerLawTerminalVelocityKmy(diameter: number | Measured, rhoParticle: number | Measured, rhoFluid: number | Measured, consistency: number | Measured, flowIndex: number | Measured, g: number | Measured): Uncertain;
  gravityYieldNumber(yieldStress: number, diameter: number, rhoParticle: number, rhoFluid: number, g: number): number;
  gravityYieldNumber(yieldStress: number | Measured, diameter: number | Measured, rhoParticle: number | Measured, rhoFluid: number | Measured, g: number | Measured): Uncertain;
  eotvosNumber(diameter: number, rhoParticle: number, rhoFluid: number, surfaceTension: number, g: number): number;
  eotvosNumber(diameter: number | Measured, rhoParticle: number | Measured, rhoFluid: number | Measured, surfaceTension: number | Measured, g: number | Measured): Uncertain;
  mortonNumber(rhoParticle: number, rhoFluid: number, mu: number, surfaceTension: number, g: number): number;
  mortonNumber(rhoParticle: number | Measured, rhoFluid: number | Measured, mu: number | Measured, surfaceTension: number | Measured, g: number | Measured): Uncertain;
  mendelsonBubbleVelocity(diameter: number, rhoFluid: number, surfaceTension: number, g: number): number;
  mendelsonBubbleVelocity(diameter: number | Measured, rhoFluid: number | Measured, surfaceTension: number | Measured, g: number | Measured): Uncertain;
  daviesTaylorBubbleVelocity(curvatureRadius: number, g: number): number;
  daviesTaylorBubbleVelocity(curvatureRadius: number | Measured, g: number | Measured): Uncertain;
  bubbleDragCoefficientTomiyamaClean(re: number, eotvos: number): number;
  bubbleDragCoefficientTomiyamaClean(re: number | Measured, eotvos: number | Measured): Uncertain;
  bubbleDragCoefficientTomiyamaContaminated(re: number, eotvos: number): number;
  bubbleDragCoefficientTomiyamaContaminated(re: number | Measured, eotvos: number | Measured): Uncertain;
  distortedDragCoefficientIshiiZuber(eotvos: number): number;
  distortedDragCoefficientIshiiZuber(eotvos: number | Measured): Uncertain;
  graceTerminalVelocity(diameter: number, rhoParticle: number, rhoFluid: number, mu: number, surfaceTension: number, g: number): number;
  graceTerminalVelocity(diameter: number | Measured, rhoParticle: number | Measured, rhoFluid: number | Measured, mu: number | Measured, surfaceTension: number | Measured, g: number | Measured): Uncertain;
  randomBedVoidageJeschar(diameterRatio: number): number;
  randomBedVoidageJeschar(diameterRatio: number | Measured): Uncertain;
  randomBedVoidageDixon(diameterRatio: number): number;
  randomBedVoidageDixon(diameterRatio: number | Measured): Uncertain;
  diFeliceWallFactor(re: number, wallRatio: number): number;
  diFeliceWallFactor(re: number | Measured, wallRatio: number | Measured): Uncertain;
  dimensionlessDiameter(diameter: number, rhoParticle: number, rhoFluid: number, mu: number, g: number): number;
  dimensionlessDiameter(diameter: number | Measured, rhoParticle: number | Measured, rhoFluid: number | Measured, mu: number | Measured, g: number | Measured): Uncertain;
  dimensionlessVelocity(velocity: number, rhoParticle: number, rhoFluid: number, mu: number, g: number): number;
  dimensionlessVelocity(velocity: number | Measured, rhoParticle: number | Measured, rhoFluid: number | Measured, mu: number | Measured, g: number | Measured): Uncertain;
  fergusonChurchDimensionlessVelocity(dStar: number, c1: number, c2: number): number;
  fergusonChurchDimensionlessVelocity(dStar: number | Measured, c1: number | Measured, c2: number | Measured): Uncertain;
  francisWallFactor(wallRatio: number): number;
  francisWallFactor(wallRatio: number | Measured): Uncertain;
  habermanSayreWallFactor(wallRatio: number): number;
  habermanSayreWallFactor(wallRatio: number | Measured): Uncertain;
  hadamardRybczynskiDragCoefficient(re: number, viscosityRatio: number): number;
  hadamardRybczynskiDragCoefficient(re: number | Measured, viscosityRatio: number | Measured): Uncertain;
  hadamardRybczynskiFactor(viscosityRatio: number): number;
  hadamardRybczynskiFactor(viscosityRatio: number | Measured): Uncertain;
  hadamardRybczynskiTerminalVelocity(diameter: number, rhoParticle: number, rhoFluid: number, mu: number, muParticle: number, g: number): number;
  hadamardRybczynskiTerminalVelocity(diameter: number | Measured, rhoParticle: number | Measured, rhoFluid: number | Measured, mu: number | Measured, muParticle: number | Measured, g: number | Measured): Uncertain;
  holzerSommerfeldDragCoefficient(re: number, sphericity: number, crosswiseSphericity: number): number;
  holzerSommerfeldDragCoefficient(re: number | Measured, sphericity: number | Measured, crosswiseSphericity: number | Measured): Uncertain;
  munroeWallFactor(wallRatio: number): number;
  munroeWallFactor(wallRatio: number | Measured): Uncertain;
  stokesNumber(velocity: number, diameter: number, rhoParticle: number, mu: number, length: number): number;
  stokesNumber(velocity: number | Measured, diameter: number | Measured, rhoParticle: number | Measured, mu: number | Measured, length: number | Measured): Uncertain;
  tranCongDragCoefficient(re: number, diameterRatio: number, circularity: number): number;
  tranCongDragCoefficient(re: number | Measured, diameterRatio: number | Measured, circularity: number | Measured): Uncertain;
  call(name: string, args: number[]): number;
  propagate(name: string, values: number[], stdDevs: number[], correlation?: number[][] | null): Uncertain;
  particleReynoldsNumber(velocity: number, diameter: number, rhoFluid: number, mu: number): number;
  particleReynoldsNumber(velocity: number | Measured, diameter: number | Measured, rhoFluid: number | Measured, mu: number | Measured): Uncertain;
  packedBedReynoldsNumber(velocity: number, diameter: number, rhoFluid: number, mu: number, voidage: number): number;
  packedBedReynoldsNumber(velocity: number | Measured, diameter: number | Measured, rhoFluid: number | Measured, mu: number | Measured, voidage: number | Measured): Uncertain;
  archimedesNumber(diameter: number, rhoParticle: number, rhoFluid: number, mu: number, g: number): number;
  archimedesNumber(diameter: number | Measured, rhoParticle: number | Measured, rhoFluid: number | Measured, mu: number | Measured, g: number | Measured): Uncertain;
  stokesDragCoefficient(re: number): number;
  stokesDragCoefficient(re: number | Measured): Uncertain;
  oseenDragCoefficient(re: number): number;
  oseenDragCoefficient(re: number | Measured): Uncertain;
  schillerNaumannDragCoefficient(re: number): number;
  schillerNaumannDragCoefficient(re: number | Measured): Uncertain;
  cliftGauvinDragCoefficient(re: number): number;
  cliftGauvinDragCoefficient(re: number | Measured): Uncertain;
  haiderLevenspielDragCoefficient(re: number): number;
  haiderLevenspielDragCoefficient(re: number | Measured): Uncertain;
  morrisonDragCoefficient(re: number): number;
  morrisonDragCoefficient(re: number | Measured): Uncertain;
  chengDragCoefficient(re: number): number;
  chengDragCoefficient(re: number | Measured): Uncertain;
  khanRichardsonDragCoefficient(re: number): number;
  khanRichardsonDragCoefficient(re: number | Measured): Uncertain;
  swameeOjhaDragCoefficient(re: number): number;
  swameeOjhaDragCoefficient(re: number | Measured): Uncertain;
  rouseDragCoefficient(re: number): number;
  rouseDragCoefficient(re: number | Measured): Uncertain;
  haiderLevenspielShapeDragCoefficient(re: number, sphericity: number): number;
  haiderLevenspielShapeDragCoefficient(re: number | Measured, sphericity: number | Measured): Uncertain;
  ganserDragCoefficient(re: number, sphericity: number): number;
  ganserDragCoefficient(re: number | Measured, sphericity: number | Measured): Uncertain;
  ergunMinimumFluidizationReynolds(ar: number, voidage: number, sphericity: number): number;
  ergunMinimumFluidizationReynolds(ar: number | Measured, voidage: number | Measured, sphericity: number | Measured): Uncertain;
  wenYuMinimumFluidizationReynolds(ar: number): number;
  wenYuMinimumFluidizationReynolds(ar: number | Measured): Uncertain;
  chitesterMinimumFluidizationReynolds(ar: number): number;
  chitesterMinimumFluidizationReynolds(ar: number | Measured): Uncertain;
  graceMinimumFluidizationReynolds(ar: number): number;
  graceMinimumFluidizationReynolds(ar: number | Measured): Uncertain;
  richardsonZakiExponent(re: number, wallRatio: number): number;
  richardsonZakiExponent(re: number | Measured, wallRatio: number | Measured): Uncertain;
  garsideAlDibouniExponent(re: number): number;
  garsideAlDibouniExponent(re: number | Measured): Uncertain;
  roweExponent(re: number): number;
  roweExponent(re: number | Measured): Uncertain;
  hinderedSettlingVelocity(vTerminal: number, voidage: number, n: number): number;
  hinderedSettlingVelocity(vTerminal: number | Measured, voidage: number | Measured, n: number | Measured): Uncertain;
  expandedBedVoidage(velocity: number, vTerminal: number, n: number): number;
  expandedBedVoidage(velocity: number | Measured, vTerminal: number | Measured, n: number | Measured): Uncertain;
  ergunPressureGradient(diameter: number, voidage: number, velocity: number, rhoFluid: number, mu: number): number;
  ergunPressureGradient(diameter: number | Measured, voidage: number | Measured, velocity: number | Measured, rhoFluid: number | Measured, mu: number | Measured): Uncertain;
  ktaPressureGradient(diameter: number, voidage: number, velocity: number, rhoFluid: number, mu: number): number;
  ktaPressureGradient(diameter: number | Measured, voidage: number | Measured, velocity: number | Measured, rhoFluid: number | Measured, mu: number | Measured): Uncertain;
  kozenyCarmanPressureGradient(diameter: number, voidage: number, velocity: number, rhoFluid: number, mu: number): number;
  kozenyCarmanPressureGradient(diameter: number | Measured, voidage: number | Measured, velocity: number | Measured, rhoFluid: number | Measured, mu: number | Measured): Uncertain;
  ergunSuperficialVelocity(diameter: number, voidage: number, gradient: number, rhoFluid: number, mu: number): number;
  ergunSuperficialVelocity(diameter: number | Measured, voidage: number | Measured, gradient: number | Measured, rhoFluid: number | Measured, mu: number | Measured): Uncertain;
  stokesRelaxationTime(diameter: number, rhoParticle: number, mu: number): number;
  stokesRelaxationTime(diameter: number | Measured, rhoParticle: number | Measured, mu: number | Measured): Uncertain;
  stokesTransientVelocity(time: number, tau: number, v0: number, vTerminal: number): number;
  stokesTransientVelocity(time: number | Measured, tau: number | Measured, v0: number | Measured, vTerminal: number | Measured): Uncertain;
  stokesTransientDistance(time: number, tau: number, v0: number, vTerminal: number): number;
  stokesTransientDistance(time: number | Measured, tau: number | Measured, v0: number | Measured, vTerminal: number | Measured): Uncertain;
  stokesTerminalVelocity(diameter: number, rhoParticle: number, rhoFluid: number, mu: number, g: number): number;
  stokesTerminalVelocity(diameter: number | Measured, rhoParticle: number | Measured, rhoFluid: number | Measured, mu: number | Measured, g: number | Measured): Uncertain;
  dragCoefficient(law: number, sphericity: number, re: number): number;
  settlingVelocity(law: number, sphericity: number, diameter: number, rhoParticle: number, rhoFluid: number, mu: number, g: number): number;
  terminalReynoldsNumber(law: number, sphericity: number, ar: number, reMax: number): number;
  terminalVelocity(law: number, sphericity: number, diameter: number, rhoParticle: number, rhoFluid: number, mu: number, g: number, reMax: number): number;
}

export interface FluidParticles {
  version: string;
  exports: WebAssembly.Exports;
  functionNames: readonly string[];
  f64: Functions;
  f32: Functions;
}
