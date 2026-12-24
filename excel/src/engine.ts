import { FluidParticlesError, STATUS } from "../../wasm/js/fluid-particles.js";
import type { FluidParticles, Uncertain } from "../../wasm/js/fluid-particles.js";

export type ExcelErrorCode = "#NUM!" | "#N/A" | "#VALUE!";
type ErrorFactory = (code: ExcelErrorCode, message: string) => Error;
let currentEngine: FluidParticles | undefined;
let errorFactory: ErrorFactory = (code, message): Error => new Error(`${code}: ${message}`);

/** Install the loaded wasm wrapper for custom function calls. */
export function setEngine(value: FluidParticles): void {
  currentEngine = value;
}

/** Return the installed wrapper, or fail before initialization. */
export function engine(): FluidParticles {
  if (!currentEngine) throw new Error("The fluid particles engine is not initialized");
  return currentEngine;
}

/** Install the Office.js error constructor adapter. */
export function setErrorFactory(factory: ErrorFactory): void {
  errorFactory = factory;
}

/** Translate wrapper failures to Excel errors while preserving other exceptions. */
export function call<T>(fn: () => T): T {
  try {
    return fn();
  } catch (error: unknown) {
    if (!(error instanceof FluidParticlesError)) throw error;
    const bad =
      error.kind === STATUS.INVALID_INPUT ||
      error.kind === STATUS.NO_VALUE ||
      error.kind === STATUS.BAD_STD_DEV;
    const code = bad ? "#NUM!" : error.kind === STATUS.UNAVAILABLE ? "#N/A" : "#VALUE!";
    throw errorFactory(code, [error.field, error.reason || error.code].filter(Boolean).join(": "));
  }
}

/** Run an uncertain call and return one row: value, std_dev, note. */
export function uncertain(fn: () => Uncertain): (number | string)[][] {
  const result = call(fn);
  return [[result.value, result.stdDev, result.warnings.map((w) => w.message).join("; ")]];
}
