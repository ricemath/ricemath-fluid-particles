import { readFile } from "node:fs/promises";
import { load } from "../../wasm/js/fluid-particles.js";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";

const modulePath = process.argv[2];
if (!modulePath) throw new Error("Usage: page_examples.ts <module.wasm>");
setEngine(await load(await readFile(modulePath)));

// One call for each function of docs/excel.md: the formula name and the argument text.
const calls: [string, number[]][] = [
  ["STOKES_DRAG_COEFFICIENT", [0.5]],
  ["OSEEN_DRAG_COEFFICIENT", [0.5]],
  ["SCHILLER_NAUMANN_DRAG_COEFFICIENT", [0.5]],
  ["CLIFT_GAUVIN_DRAG_COEFFICIENT", [0.5]],
  ["HAIDER_LEVENSPIEL_DRAG_COEFFICIENT", [0.5]],
  ["MORRISON_DRAG_COEFFICIENT", [0.5]],
  ["ALMEDEIJ_DRAG_COEFFICIENT", [0.5]],
  ["CEYLAN_DRAG_COEFFICIENT", [0.5]],
  ["CHENG_DRAG_COEFFICIENT", [0.5]],
  ["KHAN_RICHARDSON_DRAG_COEFFICIENT", [0.5]],
  ["SWAMEE_OJHA_DRAG_COEFFICIENT", [0.5]],
  ["ROUSE_DRAG_COEFFICIENT", [0.5]],
  ["ENGELUND_HANSEN_DRAG_COEFFICIENT", [0.5]],
  ["GRAF_DRAG_COEFFICIENT", [0.5]],
  ["MIKHAILOV_FREIRE_DRAG_COEFFICIENT", [0.5]],
  ["WEN_YU_VOIDAGE_INERTIAL", [0.8]],
  ["WEN_YU_VOIDAGE_VISCOUS", [0.8]],
  ["FLUIDIZED_BED_PRESSURE_DROP", [0.5, 0.4, 2650, 1000, 9.81]],
  ["BED_HEIGHT_AT_VOIDAGE", [1, 0.4, 0.5]],
  ["ERGUN_MINIMUM_FLUIDIZATION_REYNOLDS", [1000, 0.4, 0.8]],
  ["WEN_YU_MINIMUM_FLUIDIZATION_REYNOLDS", [1000]],
  ["CHITESTER_MINIMUM_FLUIDIZATION_REYNOLDS", [1000]],
  ["GRACE_MINIMUM_FLUIDIZATION_REYNOLDS", [1000]],
  ["RICHARDSON_MINIMUM_FLUIDIZATION_REYNOLDS", [1000]],
  ["SAXENA_VOGEL_MINIMUM_FLUIDIZATION_REYNOLDS", [1000]],
  ["BABU_MINIMUM_FLUIDIZATION_REYNOLDS", [1000]],
  ["THONGLIMP_MINIMUM_FLUIDIZATION_REYNOLDS", [1000]],
  ["RICHARDSON_ZAKI_EXPONENT", [10, 0.01]],
  ["GARSIDE_AL_DIBOUNI_EXPONENT", [10]],
  ["ROWE_EXPONENT", [10]],
  ["HINDERED_SETTLING_VELOCITY", [0.01, 0.6, 2.4]],
  ["EXPANDED_BED_VOIDAGE", [0.005, 0.01, 2.4]],
  ["PARTICLE_REYNOLDS_NUMBER", [0.1, 0.0001, 1000, 0.001]],
  ["PACKED_BED_REYNOLDS_NUMBER", [0.01, 0.0001, 1000, 0.001, 0.4]],
  ["ARCHIMEDES_NUMBER", [0.0001, 2650, 1000, 0.001, 9.81]],
  ["ERGUN_PRESSURE_GRADIENT", [0.0001, 0.4, 0.01, 1000, 0.001]],
  ["KTA_PRESSURE_GRADIENT", [0.0001, 0.4, 0.01, 1000, 0.001]],
  ["KOZENY_CARMAN_PRESSURE_GRADIENT", [0.0001, 0.4, 0.001, 1000, 0.001]],
  ["ERGUN_SUPERFICIAL_VELOCITY", [0.0001, 0.4, 5000, 1000, 0.001]],
  ["STOKES_TERMINAL_VELOCITY", [0.0001, 2650, 1000, 0.001, 9.81]],
  ["HAIDER_LEVENSPIEL_SHAPE_DRAG_COEFFICIENT", [100, 0.8]],
  ["GANSER_DRAG_COEFFICIENT", [100, 0.8]],
  ["DRAG_COEFFICIENT", [2, 1, 100]],
  ["SETTLING_VELOCITY", [2, 1, 0.0001, 2650, 1000, 0.001, 9.81]],
  ["TERMINAL_REYNOLDS_NUMBER", [2, 1, 1000, 1000]],
  ["TERMINAL_VELOCITY", [2, 1, 0.0001, 2650, 1000, 0.001, 9.81, 100000]],
  ["STOKES_RELAXATION_TIME", [0.0001, 2650, 0.001]],
  ["STOKES_TRANSIENT_VELOCITY", [0.01, 0.0056, 0, 0.01]],
  ["STOKES_TRANSIENT_DISTANCE", [0.01, 0.0056, 0, 0.01]],
  ["POWER_LAW_PARTICLE_REYNOLDS_NUMBER", [0.01, 0.002, 1000, 0.5, 0.6]],
  ["POWER_LAW_DRAG_COEFFICIENT_AMU", [0.5, 0.5]],
  ["POWER_LAW_DRAG_COEFFICIENT_KMY", [0.5, 0.5]],
  ["POWER_LAW_TERMINAL_VELOCITY_AMU", [0.001, 2500, 1000, 1, 0.5, 9.81]],
  ["POWER_LAW_TERMINAL_VELOCITY_KMY", [0.001, 2500, 1000, 1, 0.5, 9.81]],
  ["GRAVITY_YIELD_NUMBER", [5, 0.01, 2500, 1000, 9.81]],
  ["EOTVOS_NUMBER", [0.004, 1.2, 998, 0.072, 9.81]],
  ["MORTON_NUMBER", [1.2, 998, 0.001, 0.072, 9.81]],
  ["MENDELSON_BUBBLE_VELOCITY", [0.002, 998, 0.072, 9.81]],
  ["DAVIES_TAYLOR_BUBBLE_VELOCITY", [0.002, 9.81]],
  ["BUBBLE_DRAG_COEFFICIENT_TOMIYAMA_CLEAN", [100, 1]],
  ["BUBBLE_DRAG_COEFFICIENT_TOMIYAMA_CONTAMINATED", [100, 1]],
  ["DISTORTED_DRAG_COEFFICIENT_ISHII_ZUBER", [0.5]],
  ["GRACE_TERMINAL_VELOCITY", [0.002, 1.2, 998, 0.001, 0.072, 9.81]],
  ["RANDOM_BED_VOIDAGE_JESCHAR", [0.1]],
  ["RANDOM_BED_VOIDAGE_DIXON", [0.1]],
];
const table = functions as unknown as Record<string, (...args: number[]) => number>;
for (const [id, args] of calls) {
  const evaluate = table[id.toLowerCase()];
  if (!evaluate) throw new Error(`no function ${id}`);
  let value: string;
  try {
    value = evaluate(...args).toPrecision(12);
  } catch (error: unknown) {
    if (!(error instanceof Error)) throw error;
    value = error.message;
  }
  console.log(`=FLUIDPARTICLES.${id}(${args.join(",")}) | ${value}`);
}
