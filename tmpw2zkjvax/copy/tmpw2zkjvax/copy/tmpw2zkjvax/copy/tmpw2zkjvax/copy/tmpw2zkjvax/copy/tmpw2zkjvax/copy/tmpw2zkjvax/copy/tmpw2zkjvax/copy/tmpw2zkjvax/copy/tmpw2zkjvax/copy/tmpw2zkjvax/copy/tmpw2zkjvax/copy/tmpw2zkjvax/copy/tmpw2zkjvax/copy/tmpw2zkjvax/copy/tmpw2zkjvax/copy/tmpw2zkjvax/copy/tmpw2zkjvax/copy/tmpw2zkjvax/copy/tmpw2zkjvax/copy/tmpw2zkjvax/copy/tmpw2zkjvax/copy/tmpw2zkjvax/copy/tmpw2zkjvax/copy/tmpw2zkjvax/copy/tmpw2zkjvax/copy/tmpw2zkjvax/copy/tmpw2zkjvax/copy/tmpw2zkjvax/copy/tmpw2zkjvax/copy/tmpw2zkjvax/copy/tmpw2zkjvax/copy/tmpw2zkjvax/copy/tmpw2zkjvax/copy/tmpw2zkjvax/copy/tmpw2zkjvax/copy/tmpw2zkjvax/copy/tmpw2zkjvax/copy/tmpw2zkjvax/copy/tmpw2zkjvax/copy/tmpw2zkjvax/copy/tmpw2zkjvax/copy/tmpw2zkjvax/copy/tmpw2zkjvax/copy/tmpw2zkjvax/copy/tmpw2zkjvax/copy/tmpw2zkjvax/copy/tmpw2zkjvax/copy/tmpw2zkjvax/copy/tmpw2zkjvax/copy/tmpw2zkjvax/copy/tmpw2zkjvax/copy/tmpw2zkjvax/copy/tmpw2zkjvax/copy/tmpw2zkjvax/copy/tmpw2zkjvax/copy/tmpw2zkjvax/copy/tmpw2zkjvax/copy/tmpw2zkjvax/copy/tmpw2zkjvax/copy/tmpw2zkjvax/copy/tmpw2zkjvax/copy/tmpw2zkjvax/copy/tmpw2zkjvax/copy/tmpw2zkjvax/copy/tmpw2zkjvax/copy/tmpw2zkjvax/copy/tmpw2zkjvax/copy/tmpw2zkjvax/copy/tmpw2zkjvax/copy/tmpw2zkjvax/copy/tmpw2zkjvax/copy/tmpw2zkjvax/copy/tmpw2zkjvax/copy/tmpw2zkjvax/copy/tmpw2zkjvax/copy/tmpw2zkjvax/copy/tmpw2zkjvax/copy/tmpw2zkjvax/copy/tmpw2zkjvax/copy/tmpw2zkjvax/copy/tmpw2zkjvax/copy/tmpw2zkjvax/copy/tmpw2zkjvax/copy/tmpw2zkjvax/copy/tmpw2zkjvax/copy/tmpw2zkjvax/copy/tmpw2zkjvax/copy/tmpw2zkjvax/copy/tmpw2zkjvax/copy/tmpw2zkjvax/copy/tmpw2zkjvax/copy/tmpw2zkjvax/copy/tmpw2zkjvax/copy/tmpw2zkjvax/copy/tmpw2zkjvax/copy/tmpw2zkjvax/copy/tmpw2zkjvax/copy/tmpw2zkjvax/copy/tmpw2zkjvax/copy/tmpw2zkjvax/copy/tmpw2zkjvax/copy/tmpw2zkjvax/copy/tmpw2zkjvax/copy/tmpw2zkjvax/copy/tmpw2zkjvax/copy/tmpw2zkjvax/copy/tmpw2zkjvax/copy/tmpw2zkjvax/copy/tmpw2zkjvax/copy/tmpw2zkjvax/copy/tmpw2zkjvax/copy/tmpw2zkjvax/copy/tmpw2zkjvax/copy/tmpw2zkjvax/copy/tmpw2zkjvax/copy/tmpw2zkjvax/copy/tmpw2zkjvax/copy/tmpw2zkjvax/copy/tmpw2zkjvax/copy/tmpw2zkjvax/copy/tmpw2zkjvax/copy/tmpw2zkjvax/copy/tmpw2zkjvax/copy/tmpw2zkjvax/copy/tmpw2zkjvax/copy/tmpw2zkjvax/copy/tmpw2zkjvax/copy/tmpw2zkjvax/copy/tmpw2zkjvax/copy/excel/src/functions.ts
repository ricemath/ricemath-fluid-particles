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
