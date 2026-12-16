export declare const STATUS: Readonly<{
  OK: 0; INVALID_INPUT: 1; OUT_OF_RANGE: 2; NO_VALUE: 3; NO_CONVERGENCE: 4;
  NULL_POINTER: 5; PANIC: 6; UNKNOWN_ERROR: 7; BAD_CALL: 100;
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
  constructor(status: number, code: string, field?: string, reason?: string);
}
/** File name of the module that the npm package holds next to fluid-particles.js. */
export declare const WASM_FILE: 'fluid-particles.wasm';
/** With no argument, loads the packaged fluid-particles.wasm (Node: file read; browser: fetch). */
export declare function load(source?: BufferSource | WebAssembly.Module): Promise<FluidParticles>;

export interface Functions {
  almedeijDragCoefficient(re: number): number;
  ceylanDragCoefficient(re: number): number;
  engelundHansenDragCoefficient(re: number): number;
  grafDragCoefficient(re: number): number;
  mikhailovFreireDragCoefficient(re: number): number;
  wenYuVoidageInertial(sphericity: number): number;
  wenYuVoidageViscous(sphericity: number): number;
  fluidizedBedPressureDrop(height: number, voidage: number, rho_particle: number, rho_fluid: number, g: number): number;
  bedHeightAtVoidage(height0: number, voidage0: number, voidage: number): number;
  richardsonMinimumFluidizationReynolds(ar: number): number;
  saxenaVogelMinimumFluidizationReynolds(ar: number): number;
  babuMinimumFluidizationReynolds(ar: number): number;
  thonglimpMinimumFluidizationReynolds(ar: number): number;
  powerLawParticleReynoldsNumber(velocity: number, diameter: number, rhoFluid: number, consistency: number, flowIndex: number): number;
  powerLawDragCoefficientAmu(re: number, flowIndex: number): number;
  powerLawDragCoefficientKmy(re: number, flowIndex: number): number;
  powerLawTerminalVelocityAmu(diameter: number, rhoParticle: number, rhoFluid: number, consistency: number, flowIndex: number, g: number): number;
  powerLawTerminalVelocityKmy(diameter: number, rhoParticle: number, rhoFluid: number, consistency: number, flowIndex: number, g: number): number;
  gravityYieldNumber(yieldStress: number, diameter: number, rhoParticle: number, rhoFluid: number, g: number): number;
  eotvosNumber(diameter: number, rhoParticle: number, rhoFluid: number, surfaceTension: number, g: number): number;
  mortonNumber(rhoParticle: number, rhoFluid: number, mu: number, surfaceTension: number, g: number): number;
  mendelsonBubbleVelocity(diameter: number, rhoFluid: number, surfaceTension: number, g: number): number;
  daviesTaylorBubbleVelocity(curvatureRadius: number, g: number): number;
  bubbleDragCoefficientTomiyamaClean(re: number, eotvos: number): number;
  bubbleDragCoefficientTomiyamaContaminated(re: number, eotvos: number): number;
  distortedDragCoefficientIshiiZuber(eotvos: number): number;
  graceTerminalVelocity(diameter: number, rhoParticle: number, rhoFluid: number, mu: number, surfaceTension: number, g: number): number;
  randomBedVoidageJeschar(diameterRatio: number): number;
  randomBedVoidageDixon(diameterRatio: number): number;
  call(name: string, args: number[]): number;
  particleReynoldsNumber(velocity: number, diameter: number, rhoFluid: number, mu: number): number;
  packedBedReynoldsNumber(velocity: number, diameter: number, rhoFluid: number, mu: number, voidage: number): number;
  archimedesNumber(diameter: number, rhoParticle: number, rhoFluid: number, mu: number, g: number): number;
  stokesDragCoefficient(re: number): number;
  oseenDragCoefficient(re: number): number;
  schillerNaumannDragCoefficient(re: number): number;
  cliftGauvinDragCoefficient(re: number): number;
  haiderLevenspielDragCoefficient(re: number): number;
  morrisonDragCoefficient(re: number): number;
  chengDragCoefficient(re: number): number;
  khanRichardsonDragCoefficient(re: number): number;
  swameeOjhaDragCoefficient(re: number): number;
  rouseDragCoefficient(re: number): number;
  haiderLevenspielShapeDragCoefficient(re: number, sphericity: number): number;
  ganserDragCoefficient(re: number, sphericity: number): number;
  ergunMinimumFluidizationReynolds(ar: number, voidage: number, sphericity: number): number;
  wenYuMinimumFluidizationReynolds(ar: number): number;
  chitesterMinimumFluidizationReynolds(ar: number): number;
  graceMinimumFluidizationReynolds(ar: number): number;
  richardsonZakiExponent(re: number, wallRatio: number): number;
  garsideAlDibouniExponent(re: number): number;
  roweExponent(re: number): number;
  hinderedSettlingVelocity(vTerminal: number, voidage: number, n: number): number;
  expandedBedVoidage(velocity: number, vTerminal: number, n: number): number;
  ergunPressureGradient(diameter: number, voidage: number, velocity: number, rhoFluid: number, mu: number): number;
  ktaPressureGradient(diameter: number, voidage: number, velocity: number, rhoFluid: number, mu: number): number;
  kozenyCarmanPressureGradient(diameter: number, voidage: number, velocity: number, rhoFluid: number, mu: number): number;
  ergunSuperficialVelocity(diameter: number, voidage: number, gradient: number, rhoFluid: number, mu: number): number;
  stokesRelaxationTime(diameter: number, rhoParticle: number, mu: number): number;
  stokesTransientVelocity(time: number, tau: number, v0: number, vTerminal: number): number;
  stokesTransientDistance(time: number, tau: number, v0: number, vTerminal: number): number;
  stokesTerminalVelocity(diameter: number, rhoParticle: number, rhoFluid: number, mu: number, g: number): number;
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
