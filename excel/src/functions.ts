import { call, engine } from "./engine.ts";

/**
 * Drag coefficient of a sphere in creeping flow using Stokes' law.
 * @customfunction STOKES_DRAG_COEFFICIENT
 * @param re Particle Reynolds number (dimensionless), 0 < re <= 1.
 * @returns Drag coefficient (dimensionless).
 */
export function stokes_drag_coefficient(re: number): number {
  return call(() => engine().f64.stokesDragCoefficient(re));
}

/**
 * Drag coefficient of a sphere with Oseen's first correction.
 * @customfunction OSEEN_DRAG_COEFFICIENT
 * @param re Particle Reynolds number (dimensionless), 0 < re <= 5.
 * @returns Drag coefficient (dimensionless).
 */
export function oseen_drag_coefficient(re: number): number {
  return call(() => engine().f64.oseenDragCoefficient(re));
}

/**
 * Drag coefficient of a sphere using the Schiller-Naumann correlation.
 * @customfunction SCHILLER_NAUMANN_DRAG_COEFFICIENT
 * @param re Particle Reynolds number (dimensionless), 0 < re <= 1000.
 * @returns Drag coefficient (dimensionless).
 */
export function schiller_naumann_drag_coefficient(re: number): number {
  return call(() => engine().f64.schillerNaumannDragCoefficient(re));
}

/**
 * Drag coefficient of a sphere below the drag crisis using the Clift-Gauvin fit.
 * @customfunction CLIFT_GAUVIN_DRAG_COEFFICIENT
 * @param re Particle Reynolds number (dimensionless), 0 < re <= 300000.
 * @returns Drag coefficient (dimensionless).
 */
export function clift_gauvin_drag_coefficient(re: number): number {
  return call(() => engine().f64.cliftGauvinDragCoefficient(re));
}

/** Drag coefficient of a sphere using the haider-levenspiel correlation.
 * @customfunction HAIDER_LEVENSPIEL_DRAG_COEFFICIENT
 * @param re Particle Reynolds number (dimensionless), finite, 0 < re <= 260000.
 * @returns Drag coefficient (dimensionless).
 */
export function haider_levenspiel_drag_coefficient(re: number): number {
  return call(() => engine().f64.haiderLevenspielDragCoefficient(re));
}

/** Drag coefficient of a sphere using the morrison correlation.
 * @customfunction MORRISON_DRAG_COEFFICIENT
 * @param re Particle Reynolds number (dimensionless), finite, 0 < re <= 1000000.
 * @returns Drag coefficient (dimensionless).
 */
export function morrison_drag_coefficient(re: number): number {
  return call(() => engine().f64.morrisonDragCoefficient(re));
}

/** Drag coefficient of a sphere using the almedeij correlation.
 * @customfunction ALMEDEIJ_DRAG_COEFFICIENT
 * @param re Particle Reynolds number (dimensionless), finite, 0 < re <= 1000000.
 * @returns Drag coefficient (dimensionless).
 */
export function almedeij_drag_coefficient(re: number): number {
  return call(() => engine().f64.almedeijDragCoefficient(re));
}

/** Drag coefficient of a sphere using the ceylan correlation.
 * @customfunction CEYLAN_DRAG_COEFFICIENT
 * @param re Particle Reynolds number (dimensionless), finite, 0.1 <= re <= 1000000.
 * @returns Drag coefficient (dimensionless).
 */
export function ceylan_drag_coefficient(re: number): number {
  return call(() => engine().f64.ceylanDragCoefficient(re));
}

/** Drag coefficient of a sphere using the cheng correlation.
 * @customfunction CHENG_DRAG_COEFFICIENT
 * @param re Particle Reynolds number (dimensionless), finite, 0 < re <= 200000.
 * @returns Drag coefficient (dimensionless).
 */
export function cheng_drag_coefficient(re: number): number {
  return call(() => engine().f64.chengDragCoefficient(re));
}

/** Drag coefficient of a sphere using the khan-richardson correlation.
 * @customfunction KHAN_RICHARDSON_DRAG_COEFFICIENT
 * @param re Particle Reynolds number (dimensionless), finite, 0 < re <= 100000.
 * @returns Drag coefficient (dimensionless).
 */
export function khan_richardson_drag_coefficient(re: number): number {
  return call(() => engine().f64.khanRichardsonDragCoefficient(re));
}

/** Drag coefficient of a sphere using the swamee-ojha correlation.
 * @customfunction SWAMEE_OJHA_DRAG_COEFFICIENT
 * @param re Particle Reynolds number (dimensionless), finite, 0 < re <= 150000.
 * @returns Drag coefficient (dimensionless).
 */
export function swamee_ojha_drag_coefficient(re: number): number {
  return call(() => engine().f64.swameeOjhaDragCoefficient(re));
}

/** Drag coefficient of a sphere using the rouse correlation.
 * @customfunction ROUSE_DRAG_COEFFICIENT
 * @param re Particle Reynolds number (dimensionless), finite, 0 < re <= 200000.
 * @returns Drag coefficient (dimensionless).
 */
export function rouse_drag_coefficient(re: number): number {
  return call(() => engine().f64.rouseDragCoefficient(re));
}

/** Drag coefficient of a sphere using the engelund-hansen correlation.
 * @customfunction ENGELUND_HANSEN_DRAG_COEFFICIENT
 * @param re Particle Reynolds number (dimensionless), finite, 0 < re <= 200000.
 * @returns Drag coefficient (dimensionless).
 */
export function engelund_hansen_drag_coefficient(re: number): number {
  return call(() => engine().f64.engelundHansenDragCoefficient(re));
}

/** Drag coefficient of a sphere using the graf correlation.
 * @customfunction GRAF_DRAG_COEFFICIENT
 * @param re Particle Reynolds number (dimensionless), finite, 0 < re <= 200000.
 * @returns Drag coefficient (dimensionless).
 */
export function graf_drag_coefficient(re: number): number {
  return call(() => engine().f64.grafDragCoefficient(re));
}

/** Drag coefficient of a sphere using the mikhailov-freire correlation.
 * @customfunction MIKHAILOV_FREIRE_DRAG_COEFFICIENT
 * @param re Particle Reynolds number (dimensionless), finite, 0 < re <= 118300.
 * @returns Drag coefficient (dimensionless).
 */
export function mikhailov_freire_drag_coefficient(re: number): number {
  return call(() => engine().f64.mikhailovFreireDragCoefficient(re));
}

/** Wen-Yu inertial-limit minimum-fluidization voidage.
 * @customfunction WEN_YU_VOIDAGE_INERTIAL
 * @param sphericity Particle sphericity (dimensionless), finite, 0 < sphericity <= 1.
 * @returns Voidage (dimensionless).
 */
export function wen_yu_voidage_inertial(sphericity: number): number {
  return call(() => engine().f64.wenYuVoidageInertial(sphericity));
}

/** Wen-Yu viscous-limit minimum-fluidization voidage.
 * @customfunction WEN_YU_VOIDAGE_VISCOUS
 * @param sphericity Particle sphericity (dimensionless), finite, 0 < sphericity <= 1.
 * @returns Voidage (dimensionless).
 */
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
 * @returns Pressure drop (Pa).
 */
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
 * @returns Bed height (m).
 */
export function bed_height_at_voidage(height0: number, voidage0: number, voidage: number): number {
  return call(() => engine().f64.bedHeightAtVoidage(height0, voidage0, voidage));
}

/** Minimum-fluidization Reynolds number using the ergun fit.
 * @customfunction ERGUN_MINIMUM_FLUIDIZATION_REYNOLDS
 * @param ar Archimedes number (dimensionless), finite, ar >= 0.
 * @param voidage Fluid volume fraction (dimensionless), finite, 0 < voidage < 1.
 * @param sphericity Particle sphericity (dimensionless), finite, 0 < sphericity <= 1.
 * @returns Reynolds number (dimensionless).
 */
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
 * @returns Reynolds number (dimensionless).
 */
export function wen_yu_minimum_fluidization_reynolds(ar: number): number {
  return call(() => engine().f64.wenYuMinimumFluidizationReynolds(ar));
}

/** Minimum-fluidization Reynolds number using the chitester fit.
 * @customfunction CHITESTER_MINIMUM_FLUIDIZATION_REYNOLDS
 * @param ar Archimedes number (dimensionless), finite, ar >= 0.
 * @returns Reynolds number (dimensionless).
 */
export function chitester_minimum_fluidization_reynolds(ar: number): number {
  return call(() => engine().f64.chitesterMinimumFluidizationReynolds(ar));
}

/** Minimum-fluidization Reynolds number using the grace fit.
 * @customfunction GRACE_MINIMUM_FLUIDIZATION_REYNOLDS
 * @param ar Archimedes number (dimensionless), finite, ar >= 0.
 * @returns Reynolds number (dimensionless).
 */
export function grace_minimum_fluidization_reynolds(ar: number): number {
  return call(() => engine().f64.graceMinimumFluidizationReynolds(ar));
}

/** Minimum-fluidization Reynolds number using the richardson fit.
 * @customfunction RICHARDSON_MINIMUM_FLUIDIZATION_REYNOLDS
 * @param ar Archimedes number (dimensionless), finite, ar >= 0.
 * @returns Reynolds number (dimensionless).
 */
export function richardson_minimum_fluidization_reynolds(ar: number): number {
  return call(() => engine().f64.richardsonMinimumFluidizationReynolds(ar));
}

/** Minimum-fluidization Reynolds number using the saxena-vogel fit.
 * @customfunction SAXENA_VOGEL_MINIMUM_FLUIDIZATION_REYNOLDS
 * @param ar Archimedes number (dimensionless), finite, ar >= 0.
 * @returns Reynolds number (dimensionless).
 */
export function saxena_vogel_minimum_fluidization_reynolds(ar: number): number {
  return call(() => engine().f64.saxenaVogelMinimumFluidizationReynolds(ar));
}

/** Minimum-fluidization Reynolds number using the babu fit.
 * @customfunction BABU_MINIMUM_FLUIDIZATION_REYNOLDS
 * @param ar Archimedes number (dimensionless), finite, ar >= 0.
 * @returns Reynolds number (dimensionless).
 */
export function babu_minimum_fluidization_reynolds(ar: number): number {
  return call(() => engine().f64.babuMinimumFluidizationReynolds(ar));
}

/** Minimum-fluidization Reynolds number using the thonglimp fit.
 * @customfunction THONGLIMP_MINIMUM_FLUIDIZATION_REYNOLDS
 * @param ar Archimedes number (dimensionless), finite, ar >= 0.
 * @returns Reynolds number (dimensionless).
 */
export function thonglimp_minimum_fluidization_reynolds(ar: number): number {
  return call(() => engine().f64.thonglimpMinimumFluidizationReynolds(ar));
}

/** Richardson-Zaki hindered-settling exponent.
 * @customfunction RICHARDSON_ZAKI_EXPONENT
 * @param re Terminal Reynolds number (dimensionless), finite, re >= 0.
 * @param wall_ratio Particle/vessel diameter ratio (dimensionless), finite, 0 <= wall_ratio < 1.
 * @returns Exponent (dimensionless).
 */
export function richardson_zaki_exponent(re: number, wall_ratio: number): number {
  return call(() => engine().f64.richardsonZakiExponent(re, wall_ratio));
}

/** Garside-al-dibouni hindered-settling exponent.
 * @customfunction GARSIDE_AL_DIBOUNI_EXPONENT
 * @param re Terminal Reynolds number (dimensionless), finite, re >= 0.
 * @returns Exponent (dimensionless).
 */
export function garside_al_dibouni_exponent(re: number): number {
  return call(() => engine().f64.garsideAlDibouniExponent(re));
}

/** Rowe hindered-settling exponent.
 * @customfunction ROWE_EXPONENT
 * @param re Terminal Reynolds number (dimensionless), finite, re >= 0.
 * @returns Exponent (dimensionless).
 */
export function rowe_exponent(re: number): number {
  return call(() => engine().f64.roweExponent(re));
}

/** Hindered settling velocity retaining the terminal velocity sign.
 * @customfunction HINDERED_SETTLING_VELOCITY
 * @param v_terminal Signed terminal velocity (m/s), finite.
 * @param voidage Fluid volume fraction (dimensionless), finite, 0 < voidage <= 1.
 * @param n Exponent (dimensionless), finite, n >= 0.
 * @returns Velocity (m/s).
 */
export function hindered_settling_velocity(v_terminal: number, voidage: number, n: number): number {
  return call(() => engine().f64.hinderedSettlingVelocity(v_terminal, voidage, n));
}

/** Expanded bed voidage from the hindered-settling relation.
 * @customfunction EXPANDED_BED_VOIDAGE
 * @param velocity Superficial velocity (m/s), finite, 0 <= velocity <= v_terminal.
 * @param v_terminal Terminal velocity (m/s), finite, v_terminal > 0.
 * @param n Exponent (dimensionless), finite, n > 0.
 * @returns Voidage (dimensionless).
 */
export function expanded_bed_voidage(velocity: number, v_terminal: number, n: number): number {
  return call(() => engine().f64.expandedBedVoidage(velocity, v_terminal, n));
}
