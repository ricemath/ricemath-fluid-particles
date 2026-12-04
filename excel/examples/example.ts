import { readFile } from "node:fs/promises";
import { load } from "../../wasm/js/fluid-particles.js";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";

const modulePath = process.argv[2];
if (!modulePath) throw new Error("Usage: example.ts <module.wasm>");
setEngine(await load(await readFile(modulePath)));

const rows: [string, () => number][] = [
  ["STOKES_DRAG_COEFFICIENT(0.5)", (): number => functions.stokes_drag_coefficient(0.5)],
  [
    "ARCHIMEDES_NUMBER(0.0001,2650,1000,0.001,9.81)",
    (): number => functions.archimedes_number(0.0001, 2650, 1000, 0.001, 9.81),
  ],
  ["ROWE_EXPONENT(10)", (): number => functions.rowe_exponent(10)],
  [
    "ERGUN_PRESSURE_GRADIENT(0.001,0.4,0.01,1000,0.001)",
    (): number => functions.ergun_pressure_gradient(0.001, 0.4, 0.01, 1000, 0.001),
  ],
  [
    "WEN_YU_MINIMUM_FLUIDIZATION_REYNOLDS(1000)",
    (): number => functions.wen_yu_minimum_fluidization_reynolds(1000),
  ],
  ["STOKES_DRAG_COEFFICIENT(0)", (): number => functions.stokes_drag_coefficient(0)],
  ["STOKES_DRAG_COEFFICIENT(2)", (): number => functions.stokes_drag_coefficient(2)],
];
console.log("Formula | Value or error (hover message)");
for (const [formula, evaluate] of rows) {
  let value: string;
  try {
    value = evaluate().toPrecision(12);
  } catch (error: unknown) {
    if (!(error instanceof Error)) throw error;
    value = error.message;
  }
  console.log(`=FLUIDPARTICLES.${formula} | ${value}`);
}
