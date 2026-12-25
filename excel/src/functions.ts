import { call, engine } from "./engine.ts";

/** Drag coefficient of a sphere in creeping flow using Stokes' law.
 * @customfunction STOKES_DRAG_COEFFICIENT
 * @param re Particle Reynolds number (dimensionless), 0 < re <= 1.
 * @returns Drag coefficient (dimensionless). */
export function stokes_drag_coefficient(re: number): number {
  return call(() => engine().f64.stokesDragCoefficient(re));
}
/** Drag coefficient of a sphere with Oseen's first correction.
 * @customfunction OSEEN_DRAG_COEFFICIENT
 * @param re Particle Reynolds number (dimensionless), 0 < re <= 5.
 * @returns Drag coefficient (dimensionless). */
export function oseen_drag_coefficient(re: number): number {
  return call(() => engine().f64.oseenDragCoefficient(re));
}
/** Drag coefficient of a sphere using the Schiller-Naumann correlation.
 * @customfunction SCHILLER_NAUMANN_DRAG_COEFFICIENT
 * @param re Particle Reynolds number (dimensionless), 0 < re <= 1000.
 * @returns Drag coefficient (dimensionless). */
export function schiller_naumann_drag_coefficient(re: number): number {
  return call(() => engine().f64.schillerNaumannDragCoefficient(re));
}
/** Drag coefficient of a sphere below the drag crisis using the Clift-Gauvin fit.
 * @customfunction CLIFT_GAUVIN_DRAG_COEFFICIENT
 * @param re Particle Reynolds number (dimensionless), 0 < re <= 300000.
 * @returns Drag coefficient (dimensionless). */
export function clift_gauvin_drag_coefficient(re: number): number {
  return call(() => engine().f64.cliftGauvinDragCoefficient(re));
}
/** Drag coefficient of a sphere using the haider-levenspiel correlation.
 * @customfunction HAIDER_LEVENSPIEL_DRAG_COEFFICIENT
 * @param re Particle Reynolds number (dimensionless), finite, 0 < re <= 260000.
 * @returns Drag coefficient (dimensionless). */
export function haider_levenspiel_drag_coefficient(re: number): number {
  return call(() => engine().f64.haiderLevenspielDragCoefficient(re));
}
/** Drag coefficient of a sphere using the morrison correlation.
 * @customfunction MORRISON_DRAG_COEFFICIENT
 * @param re Particle Reynolds number (dimensionless), finite, 0 < re <= 1000000.
 * @returns Drag coefficient (dimensionless). */
export function morrison_drag_coefficient(re: number): number {
  return call(() => engine().f64.morrisonDragCoefficient(re));
}
/** Drag coefficient of a sphere using the almedeij correlation.
 * @customfunction ALMEDEIJ_DRAG_COEFFICIENT
 * @param re Particle Reynolds number (dimensionless), finite, 0 < re <= 1000000.
 * @returns Drag coefficient (dimensionless). */
export function almedeij_drag_coefficient(re: number): number {
  return call(() => engine().f64.almedeijDragCoefficient(re));
}
/** Drag coefficient of a sphere using the ceylan correlation.
 * @customfunction CEYLAN_DRAG_COEFFICIENT
 * @param re Particle Reynolds number (dimensionless), finite, 0.1 <= re <= 1000000.
 * @returns Drag coefficient (dimensionless). */
export function ceylan_drag_coefficient(re: number): number {
  return call(() => engine().f64.ceylanDragCoefficient(re));
}
/** Drag coefficient of a sphere using the cheng correlation.
 * @customfunction CHENG_DRAG_COEFFICIENT
 * @param re Particle Reynolds number (dimensionless), finite, 0 < re <= 200000.
 * @returns Drag coefficient (dimensionless). */
export function cheng_drag_coefficient(re: number): number {
  return call(() => engine().f64.chengDragCoefficient(re));
}
/** Drag coefficient of a sphere using the khan-richardson correlation.
 * @customfunction KHAN_RICHARDSON_DRAG_COEFFICIENT
 * @param re Particle Reynolds number (dimensionless), finite, 0 < re <= 100000.
 * @returns Drag coefficient (dimensionless). */
export function khan_richardson_drag_coefficient(re: number): number {
  return call(() => engine().f64.khanRichardsonDragCoefficient(re));
}
/** Drag coefficient of a sphere using the swamee-ojha correlation.
 * @customfunction SWAMEE_OJHA_DRAG_COEFFICIENT
 * @param re Particle Reynolds number (dimensionless), finite, 0 < re <= 150000.
 * @returns Drag coefficient (dimensionless). */
export function swamee_ojha_drag_coefficient(re: number): number {
  return call(() => engine().f64.swameeOjhaDragCoefficient(re));
}
/** Drag coefficient of a sphere using the rouse correlation.
 * @customfunction ROUSE_DRAG_COEFFICIENT
 * @param re Particle Reynolds number (dimensionless), finite, 0 < re <= 200000.
 * @returns Drag coefficient (dimensionless). */
export function rouse_drag_coefficient(re: number): number {
  return call(() => engine().f64.rouseDragCoefficient(re));
}
/** Drag coefficient of a sphere using the engelund-hansen correlation.
 * @customfunction ENGELUND_HANSEN_DRAG_COEFFICIENT
 * @param re Particle Reynolds number (dimensionless), finite, 0 < re <= 200000.
 * @returns Drag coefficient (dimensionless). */
export function engelund_hansen_drag_coefficient(re: number): number {
  return call(() => engine().f64.engelundHansenDragCoefficient(re));
}
/** Drag coefficient of a sphere using the graf correlation.
 * @customfunction GRAF_DRAG_COEFFICIENT
 * @param re Particle Reynolds number (dimensionless), finite, 0 < re <= 200000.
 * @returns Drag coefficient (dimensionless). */
export function graf_drag_coefficient(re: number): number {
  return call(() => engine().f64.grafDragCoefficient(re));
}
/** Drag coefficient of a sphere using the mikhailov-freire correlation.
 * @customfunction MIKHAILOV_FREIRE_DRAG_COEFFICIENT
 * @param re Particle Reynolds number (dimensionless), finite, 0 < re <= 118300.
 * @returns Drag coefficient (dimensionless). */
export function mikhailov_freire_drag_coefficient(re: number): number {
  return call(() => engine().f64.mikhailovFreireDragCoefficient(re));
}
/** Wen-Yu inertial-limit minimum-fluidization voidage.
 * @customfunction WEN_YU_VOIDAGE_INERTIAL
 * @param sphericity Particle sphericity (dimensionless), finite, 0 < sphericity <= 1.
 * @returns Voidage (dimensionless). */
export function wen_yu_voidage_inertial(sphericity: number): number {
  return call(() => engine().f64.wenYuVoidageInertial(sphericity));
}
/** Wen-Yu viscous-limit minimum-fluidization voidage.
 * @customfunction WEN_YU_VOIDAGE_VISCOUS
 * @param sphericity Particle sphericity (dimensionless), finite, 0 < sphericity <= 1.
 * @returns Voidage (dimensionless). */
export function wen_yu_voidage_viscous(sphericity: number): number {
  return call(() => engine().f64.wenYuVoidageViscous(sphericity));
}
/** Pressure drop across a fluidized bed.
 * @customfunction FLUIDIZED_BED_PRESSURE_DROP
 * @param height Bed height (m), finite, height > 0.
 * @param voidage Fluid volume fraction (dimensionless), finite, 0 < voidage < 1.
 * @param rho_particle Particle density (kg/m^3), finite, rho_particle > rho_fluid.
 * @param rho_fluid Fluid density (kg/m^3), finite, rho_fluid > 0.
 * @param g Acceleration (m/s^2), finite, g > 0.
 * @returns Pressure drop (Pa). */
export function fluidized_bed_pressure_drop(
  height: number,
  voidage: number,
  rho_particle: number,
  rho_fluid: number,
  g: number,
): number {
  return call(() =>
    engine().f64.fluidizedBedPressureDrop(height, voidage, rho_particle, rho_fluid, g),
  );
}
/** Bed height after expansion to a different voidage.
 * @customfunction BED_HEIGHT_AT_VOIDAGE
 * @param height0 Initial bed height (m), finite, height0 > 0.
 * @param voidage0 Initial fluid volume fraction (dimensionless), finite, 0 < voidage0 < 1.
 * @param voidage Fluid volume fraction (dimensionless), finite, 0 < voidage < 1.
 * @returns Bed height (m). */
export function bed_height_at_voidage(height0: number, voidage0: number, voidage: number): number {
  return call(() => engine().f64.bedHeightAtVoidage(height0, voidage0, voidage));
}
/** Minimum-fluidization Reynolds number using the ergun fit.
 * @customfunction ERGUN_MINIMUM_FLUIDIZATION_REYNOLDS
 * @param ar Archimedes number (dimensionless), finite, ar >= 0.
 * @param voidage Fluid volume fraction (dimensionless), finite, 0 < voidage < 1.
 * @param sphericity Particle sphericity (dimensionless), finite, 0 < sphericity <= 1.
 * @returns Reynolds number (dimensionless). */
export function ergun_minimum_fluidization_reynolds(
  ar: number,
  voidage: number,
  sphericity: number,
): number {
  return call(() => engine().f64.ergunMinimumFluidizationReynolds(ar, voidage, sphericity));
}
/** Minimum-fluidization Reynolds number using the wen-yu fit.
 * @customfunction WEN_YU_MINIMUM_FLUIDIZATION_REYNOLDS
 * @param ar Archimedes number (dimensionless), finite, ar >= 0.
 * @returns Reynolds number (dimensionless). */
export function wen_yu_minimum_fluidization_reynolds(ar: number): number {
  return call(() => engine().f64.wenYuMinimumFluidizationReynolds(ar));
}
/** Minimum-fluidization Reynolds number using the chitester fit.
 * @customfunction CHITESTER_MINIMUM_FLUIDIZATION_REYNOLDS
 * @param ar Archimedes number (dimensionless), finite, ar >= 0.
 * @returns Reynolds number (dimensionless). */
export function chitester_minimum_fluidization_reynolds(ar: number): number {
  return call(() => engine().f64.chitesterMinimumFluidizationReynolds(ar));
}
/** Minimum-fluidization Reynolds number using the grace fit.
 * @customfunction GRACE_MINIMUM_FLUIDIZATION_REYNOLDS
 * @param ar Archimedes number (dimensionless), finite, ar >= 0.
 * @returns Reynolds number (dimensionless). */
export function grace_minimum_fluidization_reynolds(ar: number): number {
  return call(() => engine().f64.graceMinimumFluidizationReynolds(ar));
}
/** Minimum-fluidization Reynolds number using the richardson fit.
 * @customfunction RICHARDSON_MINIMUM_FLUIDIZATION_REYNOLDS
 * @param ar Archimedes number (dimensionless), finite, ar >= 0.
 * @returns Reynolds number (dimensionless). */
export function richardson_minimum_fluidization_reynolds(ar: number): number {
  return call(() => engine().f64.richardsonMinimumFluidizationReynolds(ar));
}
/** Minimum-fluidization Reynolds number using the saxena-vogel fit.
 * @customfunction SAXENA_VOGEL_MINIMUM_FLUIDIZATION_REYNOLDS
 * @param ar Archimedes number (dimensionless), finite, ar >= 0.
 * @returns Reynolds number (dimensionless). */
export function saxena_vogel_minimum_fluidization_reynolds(ar: number): number {
  return call(() => engine().f64.saxenaVogelMinimumFluidizationReynolds(ar));
}
/** Minimum-fluidization Reynolds number using the babu fit.
 * @customfunction BABU_MINIMUM_FLUIDIZATION_REYNOLDS
 * @param ar Archimedes number (dimensionless), finite, ar >= 0.
 * @returns Reynolds number (dimensionless). */
export function babu_minimum_fluidization_reynolds(ar: number): number {
  return call(() => engine().f64.babuMinimumFluidizationReynolds(ar));
}
/** Minimum-fluidization Reynolds number using the thonglimp fit.
 * @customfunction THONGLIMP_MINIMUM_FLUIDIZATION_REYNOLDS
 * @param ar Archimedes number (dimensionless), finite, ar >= 0.
 * @returns Reynolds number (dimensionless). */
export function thonglimp_minimum_fluidization_reynolds(ar: number): number {
  return call(() => engine().f64.thonglimpMinimumFluidizationReynolds(ar));
}
/** Richardson-Zaki hindered-settling exponent.
 * @customfunction RICHARDSON_ZAKI_EXPONENT
 * @param re Terminal Reynolds number (dimensionless), finite, re >= 0.
 * @param wall_ratio Particle/vessel diameter ratio (dimensionless), finite, 0 <= wall_ratio < 1.
 * @returns Exponent (dimensionless). */
export function richardson_zaki_exponent(re: number, wall_ratio: number): number {
  return call(() => engine().f64.richardsonZakiExponent(re, wall_ratio));
}
/** Garside-al-dibouni hindered-settling exponent.
 * @customfunction GARSIDE_AL_DIBOUNI_EXPONENT
 * @param re Terminal Reynolds number (dimensionless), finite, re >= 0.
 * @returns Exponent (dimensionless). */
export function garside_al_dibouni_exponent(re: number): number {
  return call(() => engine().f64.garsideAlDibouniExponent(re));
}
/** Rowe hindered-settling exponent.
 * @customfunction ROWE_EXPONENT
 * @param re Terminal Reynolds number (dimensionless), finite, re >= 0.
 * @returns Exponent (dimensionless). */
export function rowe_exponent(re: number): number {
  return call(() => engine().f64.roweExponent(re));
}
/** Hindered settling velocity retaining the terminal velocity sign.
 * @customfunction HINDERED_SETTLING_VELOCITY
 * @param v_terminal Signed terminal velocity (m/s), finite.
 * @param voidage Fluid volume fraction (dimensionless), finite, 0 < voidage <= 1.
 * @param n Exponent (dimensionless), finite, n >= 0.
 * @returns Velocity (m/s). */
export function hindered_settling_velocity(v_terminal: number, voidage: number, n: number): number {
  return call(() => engine().f64.hinderedSettlingVelocity(v_terminal, voidage, n));
}
/** Expanded bed voidage from the hindered-settling relation.
 * @customfunction EXPANDED_BED_VOIDAGE
 * @param velocity Superficial velocity (m/s), finite, 0 <= velocity <= v_terminal.
 * @param v_terminal Terminal velocity (m/s), finite, v_terminal > 0.
 * @param n Exponent (dimensionless), finite, n > 0.
 * @returns Voidage (dimensionless). */
export function expanded_bed_voidage(velocity: number, v_terminal: number, n: number): number {
  return call(() => engine().f64.expandedBedVoidage(velocity, v_terminal, n));
}
/** Particle Reynolds number from velocity, diameter and fluid properties.
 * @customfunction PARTICLE_REYNOLDS_NUMBER
 * @param velocity Relative velocity (m/s), finite.
 * @param diameter Particle diameter (m), finite, > 0.
 * @param rho_fluid Fluid density (kg/m^3), finite, > 0.
 * @param mu Dynamic viscosity (Pa s), finite, > 0.
 * @returns Reynolds number (dimensionless). */
export function particle_reynolds_number(
  velocity: number,
  diameter: number,
  rho_fluid: number,
  mu: number,
): number {
  return call(() => engine().f64.particleReynoldsNumber(velocity, diameter, rho_fluid, mu));
}
/** Packed-bed Reynolds number.
 * @customfunction PACKED_BED_REYNOLDS_NUMBER
 * @param velocity Superficial velocity (m/s), finite.
 * @param diameter Particle diameter (m), finite, > 0.
 * @param rho_fluid Fluid density (kg/m^3), finite, > 0.
 * @param mu Dynamic viscosity (Pa s), finite, > 0.
 * @param voidage Bed voidage (dimensionless), 0 < voidage < 1.
 * @returns Reynolds number (dimensionless). */
export function packed_bed_reynolds_number(
  velocity: number,
  diameter: number,
  rho_fluid: number,
  mu: number,
  voidage: number,
): number {
  return call(() =>
    engine().f64.packedBedReynoldsNumber(velocity, diameter, rho_fluid, mu, voidage),
  );
}
/** Archimedes number of a particle in a fluid.
 * @customfunction ARCHIMEDES_NUMBER
 * @param diameter Particle diameter (m), finite, > 0.
 * @param rho_particle Particle density (kg/m^3), finite, > 0.
 * @param rho_fluid Fluid density (kg/m^3), finite, > 0.
 * @param mu Dynamic viscosity (Pa s), finite, > 0.
 * @param g Gravity (m/s^2), finite, > 0.
 * @returns Archimedes number (dimensionless). */
export function archimedes_number(
  diameter: number,
  rho_particle: number,
  rho_fluid: number,
  mu: number,
  g: number,
): number {
  return call(() => engine().f64.archimedesNumber(diameter, rho_particle, rho_fluid, mu, g));
}
/** Pressure gradient of a packed bed from the Ergun equation.
 * @customfunction ERGUN_PRESSURE_GRADIENT
 * @param diameter Particle diameter (m), finite, > 0.
 * @param voidage Bed voidage (dimensionless), 0 < voidage < 1.
 * @param velocity Superficial velocity (m/s), finite.
 * @param rho_fluid Fluid density (kg/m^3), finite, > 0.
 * @param mu Dynamic viscosity (Pa s), finite, > 0.
 * @returns Pressure gradient (Pa/m). */
export function ergun_pressure_gradient(
  diameter: number,
  voidage: number,
  velocity: number,
  rho_fluid: number,
  mu: number,
): number {
  return call(() => engine().f64.ergunPressureGradient(diameter, voidage, velocity, rho_fluid, mu));
}
/** Pressure gradient of a packed bed from the KTA equation.
 * @customfunction KTA_PRESSURE_GRADIENT
 * @param diameter Particle diameter (m), finite, > 0.
 * @param voidage Bed voidage (dimensionless), 0 < voidage < 1.
 * @param velocity Superficial velocity (m/s), finite.
 * @param rho_fluid Fluid density (kg/m^3), finite, > 0.
 * @param mu Dynamic viscosity (Pa s), finite, > 0.
 * @returns Pressure gradient (Pa/m). */
export function kta_pressure_gradient(
  diameter: number,
  voidage: number,
  velocity: number,
  rho_fluid: number,
  mu: number,
): number {
  return call(() => engine().f64.ktaPressureGradient(diameter, voidage, velocity, rho_fluid, mu));
}
/** Pressure gradient of a packed bed from the Kozeny-Carman equation.
 * @customfunction KOZENY_CARMAN_PRESSURE_GRADIENT
 * @param diameter Particle diameter (m), finite, > 0.
 * @param voidage Bed voidage (dimensionless), 0 < voidage < 1.
 * @param velocity Superficial velocity (m/s), finite.
 * @param rho_fluid Fluid density (kg/m^3), finite, > 0.
 * @param mu Dynamic viscosity (Pa s), finite, > 0.
 * @returns Pressure gradient (Pa/m). */
export function kozeny_carman_pressure_gradient(
  diameter: number,
  voidage: number,
  velocity: number,
  rho_fluid: number,
  mu: number,
): number {
  return call(() =>
    engine().f64.kozenyCarmanPressureGradient(diameter, voidage, velocity, rho_fluid, mu),
  );
}
/** Superficial velocity of a packed bed for a given Ergun pressure gradient.
 * @customfunction ERGUN_SUPERFICIAL_VELOCITY
 * @param diameter Particle diameter (m), finite, > 0.
 * @param voidage Bed voidage (dimensionless), 0 < voidage < 1.
 * @param gradient Pressure gradient (Pa/m), finite.
 * @param rho_fluid Fluid density (kg/m^3), finite, > 0.
 * @param mu Dynamic viscosity (Pa s), finite, > 0.
 * @returns Velocity (m/s). */
export function ergun_superficial_velocity(
  diameter: number,
  voidage: number,
  gradient: number,
  rho_fluid: number,
  mu: number,
): number {
  return call(() =>
    engine().f64.ergunSuperficialVelocity(diameter, voidage, gradient, rho_fluid, mu),
  );
}
/** Terminal velocity of a sphere in creeping flow.
 * @customfunction STOKES_TERMINAL_VELOCITY
 * @param diameter Particle diameter (m), finite, > 0.
 * @param rho_particle Particle density (kg/m^3), finite, > 0.
 * @param rho_fluid Fluid density (kg/m^3), finite, > 0.
 * @param mu Dynamic viscosity (Pa s), finite, > 0.
 * @param g Gravity (m/s^2), finite, > 0.
 * @returns Velocity (m/s). */
export function stokes_terminal_velocity(
  diameter: number,
  rho_particle: number,
  rho_fluid: number,
  mu: number,
  g: number,
): number {
  return call(() => engine().f64.stokesTerminalVelocity(diameter, rho_particle, rho_fluid, mu, g));
}
/** Drag coefficient of a non-spherical particle using the haider-levenspiel correlation.
 * @customfunction HAIDER_LEVENSPIEL_SHAPE_DRAG_COEFFICIENT
 * @param re Particle Reynolds number (dimensionless), finite, > 0.
 * @param sphericity Sphericity (dimensionless), 0 < sphericity <= 1.
 * @returns Drag coefficient (dimensionless). */
export function haider_levenspiel_shape_drag_coefficient(re: number, sphericity: number): number {
  return call(() => engine().f64.haiderLevenspielShapeDragCoefficient(re, sphericity));
}
/** Drag coefficient of a non-spherical particle using the ganser correlation.
 * @customfunction GANSER_DRAG_COEFFICIENT
 * @param re Particle Reynolds number (dimensionless), finite, > 0.
 * @param sphericity Sphericity (dimensionless), 0 < sphericity <= 1.
 * @returns Drag coefficient (dimensionless). */
export function ganser_drag_coefficient(re: number, sphericity: number): number {
  return call(() => engine().f64.ganserDragCoefficient(re, sphericity));
}
/** Drag coefficient from a drag law.
 * @customfunction DRAG_COEFFICIENT
 * @param law Drag law code (number of the LAW table).
 * @param sphericity Sphericity (dimensionless), 0 < sphericity <= 1.
 * @param re Particle Reynolds number (dimensionless), finite, > 0.
 * @returns Drag coefficient (dimensionless). */
export function drag_coefficient(law: number, sphericity: number, re: number): number {
  return call(() => engine().f64.dragCoefficient(law, sphericity, re));
}
/** Settling velocity from a drag law.
 * @customfunction SETTLING_VELOCITY
 * @param law Drag law code (number of the LAW table).
 * @param sphericity Sphericity (dimensionless), 0 < sphericity <= 1.
 * @param diameter Particle diameter (m), finite, > 0.
 * @param rho_particle Particle density (kg/m^3), finite, > 0.
 * @param rho_fluid Fluid density (kg/m^3), finite, > 0.
 * @param mu Dynamic viscosity (Pa s), finite, > 0.
 * @param g Gravity (m/s^2), finite, > 0.
 * @returns Velocity (m/s). */
export function settling_velocity(
  law: number,
  sphericity: number,
  diameter: number,
  rho_particle: number,
  rho_fluid: number,
  mu: number,
  g: number,
): number {
  return call(() =>
    engine().f64.settlingVelocity(law, sphericity, diameter, rho_particle, rho_fluid, mu, g),
  );
}
/** Terminal Reynolds number from a drag law and the Archimedes number.
 * @customfunction TERMINAL_REYNOLDS_NUMBER
 * @param law Drag law code (number of the LAW table).
 * @param sphericity Sphericity (dimensionless), 0 < sphericity <= 1.
 * @param ar Archimedes number (dimensionless), finite, > 0.
 * @param re_max Upper search bound of the Reynolds number (dimensionless), finite, > 0.
 * @returns Reynolds number (dimensionless). */
export function terminal_reynolds_number(
  law: number,
  sphericity: number,
  ar: number,
  re_max: number,
): number {
  return call(() => engine().f64.terminalReynoldsNumber(law, sphericity, ar, re_max));
}
/** Terminal velocity from a drag law.
 * @customfunction TERMINAL_VELOCITY
 * @param law Drag law code (number of the LAW table).
 * @param sphericity Sphericity (dimensionless), 0 < sphericity <= 1.
 * @param diameter Particle diameter (m), finite, > 0.
 * @param rho_particle Particle density (kg/m^3), finite, > 0.
 * @param rho_fluid Fluid density (kg/m^3), finite, > 0.
 * @param mu Dynamic viscosity (Pa s), finite, > 0.
 * @param g Gravity (m/s^2), finite, > 0.
 * @param re_max Upper search bound of the Reynolds number (dimensionless), finite, > 0.
 * @returns Velocity (m/s). */
export function terminal_velocity(
  law: number,
  sphericity: number,
  diameter: number,
  rho_particle: number,
  rho_fluid: number,
  mu: number,
  g: number,
  re_max: number,
): number {
  return call(() =>
    engine().f64.terminalVelocity(
      law,
      sphericity,
      diameter,
      rho_particle,
      rho_fluid,
      mu,
      g,
      re_max,
    ),
  );
}
/** Stokes relaxation time of a particle.
 * @customfunction STOKES_RELAXATION_TIME
 * @param diameter Particle diameter (m), finite, > 0.
 * @param rho_particle Particle density (kg/m^3), finite, > 0.
 * @param mu Dynamic viscosity (Pa s), finite, > 0.
 * @returns Time (s). */
export function stokes_relaxation_time(diameter: number, rho_particle: number, mu: number): number {
  return call(() => engine().f64.stokesRelaxationTime(diameter, rho_particle, mu));
}
/** Particle velocity at a time under Stokes drag.
 * @customfunction STOKES_TRANSIENT_VELOCITY
 * @param time Time (s), finite, >= 0.
 * @param tau Relaxation time (s), finite, > 0.
 * @param v0 Initial velocity (m/s), finite.
 * @param v_terminal Terminal velocity (m/s), finite.
 * @returns Velocity (m/s). */
export function stokes_transient_velocity(
  time: number,
  tau: number,
  v0: number,
  v_terminal: number,
): number {
  return call(() => engine().f64.stokesTransientVelocity(time, tau, v0, v_terminal));
}
/** Particle travel distance at a time under Stokes drag.
 * @customfunction STOKES_TRANSIENT_DISTANCE
 * @param time Time (s), finite, >= 0.
 * @param tau Relaxation time (s), finite, > 0.
 * @param v0 Initial velocity (m/s), finite.
 * @param v_terminal Terminal velocity (m/s), finite.
 * @returns Distance (m). */
export function stokes_transient_distance(
  time: number,
  tau: number,
  v0: number,
  v_terminal: number,
): number {
  return call(() => engine().f64.stokesTransientDistance(time, tau, v0, v_terminal));
}
/** Particle Reynolds number in a power-law fluid.
 * @customfunction POWER_LAW_PARTICLE_REYNOLDS_NUMBER
 * @param velocity Relative velocity (m/s), finite.
 * @param diameter Particle diameter (m), finite, > 0.
 * @param rho_fluid Fluid density (kg/m^3), finite, > 0.
 * @param consistency Consistency index of the power law (Pa s^n), finite, > 0.
 * @param flow_index Flow behaviour index (dimensionless), finite, > 0.
 * @returns Reynolds number (dimensionless). */
export function power_law_particle_reynolds_number(
  velocity: number,
  diameter: number,
  rho_fluid: number,
  consistency: number,
  flow_index: number,
): number {
  return call(() =>
    engine().f64.powerLawParticleReynoldsNumber(
      velocity,
      diameter,
      rho_fluid,
      consistency,
      flow_index,
    ),
  );
}
/** Creeping-flow drag coefficient of a sphere in a power-law fluid, first correction factor.
 * @customfunction POWER_LAW_DRAG_COEFFICIENT_AMU
 * @param re Particle Reynolds number of a power-law fluid (dimensionless), 0 < re <= 1.
 * @param flow_index Flow behaviour index (dimensionless), 0.1 <= flow_index <= 1.
 * @returns Drag coefficient (dimensionless). */
export function power_law_drag_coefficient_amu(re: number, flow_index: number): number {
  return call(() => engine().f64.powerLawDragCoefficientAmu(re, flow_index));
}
/** Creeping-flow drag coefficient of a sphere in a power-law fluid, second correction factor.
 * @customfunction POWER_LAW_DRAG_COEFFICIENT_KMY
 * @param re Particle Reynolds number of a power-law fluid (dimensionless), 0 < re <= 1.
 * @param flow_index Flow behaviour index (dimensionless), 0.1 <= flow_index <= 1.
 * @returns Drag coefficient (dimensionless). */
export function power_law_drag_coefficient_kmy(re: number, flow_index: number): number {
  return call(() => engine().f64.powerLawDragCoefficientKmy(re, flow_index));
}
/** Creeping-flow terminal velocity of a sphere in a power-law fluid, first correction factor.
 * @customfunction POWER_LAW_TERMINAL_VELOCITY_AMU
 * @param diameter Particle diameter (m), finite, > 0.
 * @param rho_particle Particle density (kg/m^3), finite, >= rho_fluid.
 * @param rho_fluid Fluid density (kg/m^3), finite, > 0.
 * @param consistency Consistency index of the power law (Pa s^n), finite, > 0.
 * @param flow_index Flow behaviour index (dimensionless), 0.1 <= flow_index <= 1.
 * @param g Gravity (m/s^2), finite, > 0.
 * @returns Velocity (m/s). */
export function power_law_terminal_velocity_amu(
  diameter: number,
  rho_particle: number,
  rho_fluid: number,
  consistency: number,
  flow_index: number,
  g: number,
): number {
  return call(() =>
    engine().f64.powerLawTerminalVelocityAmu(
      diameter,
      rho_particle,
      rho_fluid,
      consistency,
      flow_index,
      g,
    ),
  );
}
/** Creeping-flow terminal velocity of a sphere in a power-law fluid, second correction factor.
 * @customfunction POWER_LAW_TERMINAL_VELOCITY_KMY
 * @param diameter Particle diameter (m), finite, > 0.
 * @param rho_particle Particle density (kg/m^3), finite, >= rho_fluid.
 * @param rho_fluid Fluid density (kg/m^3), finite, > 0.
 * @param consistency Consistency index of the power law (Pa s^n), finite, > 0.
 * @param flow_index Flow behaviour index (dimensionless), 0.1 <= flow_index <= 1.
 * @param g Gravity (m/s^2), finite, > 0.
 * @returns Velocity (m/s). */
export function power_law_terminal_velocity_kmy(
  diameter: number,
  rho_particle: number,
  rho_fluid: number,
  consistency: number,
  flow_index: number,
  g: number,
): number {
  return call(() =>
    engine().f64.powerLawTerminalVelocityKmy(
      diameter,
      rho_particle,
      rho_fluid,
      consistency,
      flow_index,
      g,
    ),
  );
}
/** Gravity yield number of a particle in a fluid with a yield stress.
 * @customfunction GRAVITY_YIELD_NUMBER
 * @param yield_stress Yield stress (Pa), finite, >= 0.
 * @param diameter Particle diameter (m), finite, > 0.
 * @param rho_particle Particle density (kg/m^3), finite, > 0, not equal to rho_fluid.
 * @param rho_fluid Fluid density (kg/m^3), finite, > 0.
 * @param g Gravity (m/s^2), finite, > 0.
 * @returns Yield number (dimensionless). */
export function gravity_yield_number(
  yield_stress: number,
  diameter: number,
  rho_particle: number,
  rho_fluid: number,
  g: number,
): number {
  return call(() =>
    engine().f64.gravityYieldNumber(yield_stress, diameter, rho_particle, rho_fluid, g),
  );
}
/** Eotvos number of a bubble or drop.
 * @customfunction EOTVOS_NUMBER
 * @param diameter Particle diameter (m), finite, > 0.
 * @param rho_particle Particle density (kg/m^3), finite, > 0.
 * @param rho_fluid Fluid density (kg/m^3), finite, > 0.
 * @param surface_tension Surface tension (N/m), finite, > 0.
 * @param g Gravity (m/s^2), finite, > 0.
 * @returns Eotvos number (dimensionless). */
export function eotvos_number(
  diameter: number,
  rho_particle: number,
  rho_fluid: number,
  surface_tension: number,
  g: number,
): number {
  return call(() =>
    engine().f64.eotvosNumber(diameter, rho_particle, rho_fluid, surface_tension, g),
  );
}
/** Morton number of a bubble or drop system.
 * @customfunction MORTON_NUMBER
 * @param rho_particle Particle density (kg/m^3), finite, > 0.
 * @param rho_fluid Fluid density (kg/m^3), finite, > 0.
 * @param mu Dynamic viscosity (Pa s), finite, > 0.
 * @param surface_tension Surface tension (N/m), finite, > 0.
 * @param g Gravity (m/s^2), finite, > 0.
 * @returns Morton number (dimensionless). */
export function morton_number(
  rho_particle: number,
  rho_fluid: number,
  mu: number,
  surface_tension: number,
  g: number,
): number {
  return call(() => engine().f64.mortonNumber(rho_particle, rho_fluid, mu, surface_tension, g));
}
/** Rise velocity of a bubble by the Mendelson wave analogy.
 * @customfunction MENDELSON_BUBBLE_VELOCITY
 * @param diameter Particle diameter (m), finite, > 0.
 * @param rho_fluid Fluid density (kg/m^3), finite, > 0.
 * @param surface_tension Surface tension (N/m), finite, > 0.
 * @param g Gravity (m/s^2), finite, > 0.
 * @returns Velocity (m/s). */
export function mendelson_bubble_velocity(
  diameter: number,
  rho_fluid: number,
  surface_tension: number,
  g: number,
): number {
  return call(() => engine().f64.mendelsonBubbleVelocity(diameter, rho_fluid, surface_tension, g));
}
/** Rise velocity of a spherical-cap bubble by Davies and Taylor.
 * @customfunction DAVIES_TAYLOR_BUBBLE_VELOCITY
 * @param curvature_radius Radius of curvature of the cap (m), finite, > 0.
 * @param g Gravity (m/s^2), finite, > 0.
 * @returns Velocity (m/s). */
export function davies_taylor_bubble_velocity(curvature_radius: number, g: number): number {
  return call(() => engine().f64.daviesTaylorBubbleVelocity(curvature_radius, g));
}
/** Drag coefficient of a bubble in a clean system by Tomiyama.
 * @customfunction BUBBLE_DRAG_COEFFICIENT_TOMIYAMA_CLEAN
 * @param re Bubble Reynolds number (dimensionless), finite, > 0.
 * @param eotvos Eotvos number (dimensionless), finite, >= 0.
 * @returns Drag coefficient (dimensionless). */
export function bubble_drag_coefficient_tomiyama_clean(re: number, eotvos: number): number {
  return call(() => engine().f64.bubbleDragCoefficientTomiyamaClean(re, eotvos));
}
/** Drag coefficient of a bubble in a contaminated system by Tomiyama.
 * @customfunction BUBBLE_DRAG_COEFFICIENT_TOMIYAMA_CONTAMINATED
 * @param re Bubble Reynolds number (dimensionless), finite, > 0.
 * @param eotvos Eotvos number (dimensionless), finite, >= 0.
 * @returns Drag coefficient (dimensionless). */
export function bubble_drag_coefficient_tomiyama_contaminated(re: number, eotvos: number): number {
  return call(() => engine().f64.bubbleDragCoefficientTomiyamaContaminated(re, eotvos));
}
/** Drag coefficient of a distorted bubble or drop by Ishii and Zuber.
 * @customfunction DISTORTED_DRAG_COEFFICIENT_ISHII_ZUBER
 * @param eotvos Eotvos number (dimensionless), finite, > 0.
 * @returns Drag coefficient (dimensionless). */
export function distorted_drag_coefficient_ishii_zuber(eotvos: number): number {
  return call(() => engine().f64.distortedDragCoefficientIshiiZuber(eotvos));
}
/** Terminal velocity of a bubble or drop by the Grace correlation.
 * @customfunction GRACE_TERMINAL_VELOCITY
 * @param diameter Particle diameter (m), finite, > 0.
 * @param rho_particle Particle density (kg/m^3), finite, > 0.
 * @param rho_fluid Fluid density (kg/m^3), finite, > 0.
 * @param mu Dynamic viscosity (Pa s), finite, > 0.
 * @param surface_tension Surface tension (N/m), finite, > 0.
 * @param g Gravity (m/s^2), finite, > 0.
 * @returns Velocity (m/s). */
export function grace_terminal_velocity(
  diameter: number,
  rho_particle: number,
  rho_fluid: number,
  mu: number,
  surface_tension: number,
  g: number,
): number {
  return call(() =>
    engine().f64.graceTerminalVelocity(diameter, rho_particle, rho_fluid, mu, surface_tension, g),
  );
}
/** Voidage of a random bed of spheres by the Jeschar relation.
 * @customfunction RANDOM_BED_VOIDAGE_JESCHAR
 * @param diameter_ratio Particle diameter divided by bed diameter (dimensionless), 0 < diameter_ratio <= 0.5.
 * @returns Voidage (dimensionless). */
export function random_bed_voidage_jeschar(diameter_ratio: number): number {
  return call(() => engine().f64.randomBedVoidageJeschar(diameter_ratio));
}
/** Voidage of a random bed of spheres by the Dixon relation.
 * @customfunction RANDOM_BED_VOIDAGE_DIXON
 * @param diameter_ratio Particle diameter divided by bed diameter (dimensionless), 0 < diameter_ratio <= 0.5.
 * @returns Voidage (dimensionless). */
export function random_bed_voidage_dixon(diameter_ratio: number): number {
  return call(() => engine().f64.randomBedVoidageDixon(diameter_ratio));
}
/** Wall factor of a sphere in a tube by the Di Felice relation.
 * @customfunction DI_FELICE_WALL_FACTOR
 * @param re Particle Reynolds number (dimensionless), finite, re >= 0.
 * @param wall_ratio Particle diameter divided by tube diameter (dimensionless), 0 <= wall_ratio < 1.
 * @returns Wall factor (dimensionless). */
export function di_felice_wall_factor(re: number, wall_ratio: number): number {
  return call(() => engine().f64.diFeliceWallFactor(re, wall_ratio));
}
/** Dimensionless particle diameter d* of settling theory.
 * @customfunction DIMENSIONLESS_DIAMETER
 * @param diameter Particle diameter (m), positive.
 * @param rho_particle Particle density (kg/m^3), positive.
 * @param rho_fluid Fluid density (kg/m^3), positive.
 * @param mu Fluid dynamic viscosity (Pa s), positive.
 * @param g Gravitational acceleration (m/s^2), positive.
 * @returns Dimensionless diameter (dimensionless). */
export function dimensionless_diameter(
  diameter: number,
  rho_particle: number,
  rho_fluid: number,
  mu: number,
  g: number,
): number {
  return call(() => engine().f64.dimensionlessDiameter(diameter, rho_particle, rho_fluid, mu, g));
}
/** Dimensionless settling velocity v* of settling theory; the sign of the velocity is ignored.
 * @customfunction DIMENSIONLESS_VELOCITY
 * @param velocity Particle velocity (m/s), finite, either sign.
 * @param rho_particle Particle density (kg/m^3), positive.
 * @param rho_fluid Fluid density (kg/m^3), positive.
 * @param mu Fluid dynamic viscosity (Pa s), positive.
 * @param g Gravitational acceleration (m/s^2), positive.
 * @returns Dimensionless velocity (dimensionless). */
export function dimensionless_velocity(
  velocity: number,
  rho_particle: number,
  rho_fluid: number,
  mu: number,
  g: number,
): number {
  return call(() => engine().f64.dimensionlessVelocity(velocity, rho_particle, rho_fluid, mu, g));
}
/** Dimensionless settling velocity by the Ferguson-Church law.
 * @customfunction FERGUSON_CHURCH_DIMENSIONLESS_VELOCITY
 * @param d_star Dimensionless diameter (dimensionless), nonnegative.
 * @param c1 Shape constant c1 (dimensionless), positive.
 * @param c2 Drag constant c2 (dimensionless), positive.
 * @returns Dimensionless velocity (dimensionless). */
export function ferguson_church_dimensionless_velocity(
  d_star: number,
  c1: number,
  c2: number,
): number {
  return call(() => engine().f64.fergusonChurchDimensionlessVelocity(d_star, c1, c2));
}
/** Wall factor of a sphere in a tube by the Francis relation.
 * @customfunction FRANCIS_WALL_FACTOR
 * @param wall_ratio Particle diameter divided by tube diameter (dimensionless), 0 <= wall_ratio < 1.
 * @returns Wall factor (dimensionless). */
export function francis_wall_factor(wall_ratio: number): number {
  return call(() => engine().f64.francisWallFactor(wall_ratio));
}
/** Wall factor of a sphere in a tube by the Haberman-Sayre relation.
 * @customfunction HABERMAN_SAYRE_WALL_FACTOR
 * @param wall_ratio Particle diameter divided by tube diameter (dimensionless), 0 <= wall_ratio < 1.
 * @returns Wall factor (dimensionless). */
export function haberman_sayre_wall_factor(wall_ratio: number): number {
  return call(() => engine().f64.habermanSayreWallFactor(wall_ratio));
}
/** Drag coefficient of a fluid sphere by the Hadamard-Rybczynski relation.
 * @customfunction HADAMARD_RYBCZYNSKI_DRAG_COEFFICIENT
 * @param re Particle Reynolds number (dimensionless), 0 < re <= 1.
 * @param viscosity_ratio Internal to external dynamic viscosity ratio (dimensionless), nonnegative.
 * @returns Drag coefficient (dimensionless). */
export function hadamard_rybczynski_drag_coefficient(re: number, viscosity_ratio: number): number {
  return call(() => engine().f64.hadamardRybczynskiDragCoefficient(re, viscosity_ratio));
}
/** Viscosity factor of a fluid sphere by Hadamard-Rybczynski.
 * @customfunction HADAMARD_RYBCZYNSKI_FACTOR
 * @param viscosity_ratio Internal to external dynamic viscosity ratio (dimensionless), nonnegative.
 * @returns Viscosity factor (dimensionless). */
export function hadamard_rybczynski_factor(viscosity_ratio: number): number {
  return call(() => engine().f64.hadamardRybczynskiFactor(viscosity_ratio));
}
/** Terminal velocity of a bubble or drop in the Stokes range by Hadamard-Rybczynski.
 * @customfunction HADAMARD_RYBCZYNSKI_TERMINAL_VELOCITY
 * @param diameter Sphere diameter (m), positive.
 * @param rho_particle Sphere density (kg/m^3), positive.
 * @param rho_fluid Fluid density (kg/m^3), positive.
 * @param mu External dynamic viscosity (Pa s), positive.
 * @param mu_particle Internal dynamic viscosity (Pa s), nonnegative.
 * @param g Gravitational acceleration (m/s^2), positive.
 * @returns Terminal velocity magnitude (m/s). */
export function hadamard_rybczynski_terminal_velocity(
  diameter: number,
  rho_particle: number,
  rho_fluid: number,
  mu: number,
  mu_particle: number,
  g: number,
): number {
  return call(() =>
    engine().f64.hadamardRybczynskiTerminalVelocity(
      diameter,
      rho_particle,
      rho_fluid,
      mu,
      mu_particle,
      g,
    ),
  );
}
/** Drag coefficient of a non-spherical particle by Holzer-Sommerfeld.
 * @customfunction HOLZER_SOMMERFELD_DRAG_COEFFICIENT
 * @param re Particle Reynolds number (dimensionless), 0 < re <= 300000.
 * @param sphericity Sphericity (dimensionless), 0 < sphericity <= 1.
 * @param crosswise_sphericity Crosswise sphericity (dimensionless), 0 < crosswise_sphericity <= 1.
 * @returns Drag coefficient (dimensionless). */
export function holzer_sommerfeld_drag_coefficient(
  re: number,
  sphericity: number,
  crosswise_sphericity: number,
): number {
  return call(() =>
    engine().f64.holzerSommerfeldDragCoefficient(re, sphericity, crosswise_sphericity),
  );
}
/** Wall factor of a sphere in a tube by the Munroe relation.
 * @customfunction MUNROE_WALL_FACTOR
 * @param wall_ratio Particle diameter divided by tube diameter (dimensionless), 0 <= wall_ratio < 1.
 * @returns Wall factor (dimensionless). */
export function munroe_wall_factor(wall_ratio: number): number {
  return call(() => engine().f64.munroeWallFactor(wall_ratio));
}
/** Stokes number of a particle in a flow.
 * @customfunction STOKES_NUMBER
 * @param velocity Flow velocity (m/s), finite, either sign.
 * @param diameter Particle diameter (m), positive.
 * @param rho_particle Particle density (kg/m^3), positive.
 * @param mu Fluid dynamic viscosity (Pa s), positive.
 * @param length Characteristic length (m), positive.
 * @returns Stokes number (dimensionless). */
export function stokes_number(
  velocity: number,
  diameter: number,
  rho_particle: number,
  mu: number,
  length: number,
): number {
  return call(() => engine().f64.stokesNumber(velocity, diameter, rho_particle, mu, length));
}
/** Drag coefficient of a non-spherical particle by Tran-Cong.
 * @customfunction TRAN_CONG_DRAG_COEFFICIENT
 * @param re Particle Reynolds number (dimensionless), 0 < re <= 1500.
 * @param diameter_ratio Area diameter over equal-volume diameter (dimensionless), positive.
 * @param circularity Circularity (dimensionless), 0 < circularity <= 1.
 * @returns Drag coefficient (dimensionless). */
export function tran_cong_drag_coefficient(
  re: number,
  diameter_ratio: number,
  circularity: number,
): number {
  return call(() => engine().f64.tranCongDragCoefficient(re, diameter_ratio, circularity));
}
