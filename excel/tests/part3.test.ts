import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load } from "../../wasm/js/fluid-particles.js";
import { setEngine, setErrorFactory } from "../src/engine.ts";
import * as functions from "../src/functions.ts";

const wasm = process.env.RICEMATH_FLUID_PARTICLES_WASM;
assert.ok(wasm, "RICEMATH_FLUID_PARTICLES_WASM must name the module");
const wrapper = await load(await readFile(wasm));
setEngine(wrapper);
setErrorFactory((code, message): Error => new Error(`${code}: ${message}`));
const f64: Record<string, (...args: number[]) => number> = {};
for (const [key, fn] of Object.entries(wrapper.f64)) {
  if (key !== "call")
    f64[key] = (...args: number[]): number =>
      (fn as (...a: number[]) => number).apply(wrapper.f64, args);
}
const bound: Record<string, (...args: number[]) => number> = functions;
const part = [2500, 1000, 1e-3, 9.81];
// Each row: function, two valid argument lists.
const cases: Record<string, number[][]> = {
  particle_reynolds_number: [
    [0.1, 1e-3, 1000, 1e-3],
    [2, 5e-4, 900, 2e-3],
  ],
  packed_bed_reynolds_number: [
    [0.1, 1e-3, 1000, 1e-3, 0.4],
    [2, 5e-4, 900, 2e-3, 0.5],
  ],
  archimedes_number: [
    [1e-3, ...part],
    [2e-4, 3000, 900, 2e-3, 9.81],
  ],
  ergun_pressure_gradient: [
    [1e-3, 0.4, 0.1, 1000, 1e-3],
    [5e-4, 0.45, 0.02, 900, 2e-3],
  ],
  kta_pressure_gradient: [
    [1e-3, 0.4, 0.1, 1000, 1e-3],
    [5e-4, 0.38, 0.02, 900, 2e-3],
  ],
  kozeny_carman_pressure_gradient: [
    [1e-3, 0.4, 0.001, 1000, 1e-3],
    [5e-4, 0.45, 0.0005, 900, 2e-3],
  ],
  ergun_superficial_velocity: [
    [1e-3, 0.4, 5000, 1000, 1e-3],
    [5e-4, 0.45, 800, 900, 2e-3],
  ],
  stokes_terminal_velocity: [
    [1e-4, ...part],
    [5e-5, 3000, 900, 2e-3, 9.81],
  ],
  haider_levenspiel_shape_drag_coefficient: [
    [10, 0.8],
    [0.5, 0.6],
  ],
  ganser_drag_coefficient: [
    [10, 0.8],
    [0.5, 0.6],
  ],
  drag_coefficient: [
    [2, 1, 10],
    [3, 1, 100],
  ],
  settling_velocity: [
    [2, 1, 1e-3, ...part],
    [3, 1, 2e-3, 3000, 900, 2e-3, 9.81],
  ],
  terminal_reynolds_number: [
    [2, 1, 100, 1e5],
    [3, 1, 1e4, 1e5],
  ],
  terminal_velocity: [
    [2, 1, 1e-3, ...part, 1e5],
    [3, 1, 2e-3, 3000, 900, 2e-3, 9.81, 1e5],
  ],
  stokes_relaxation_time: [
    [1e-4, 2500, 1e-3],
    [5e-5, 3000, 2e-3],
  ],
  stokes_transient_velocity: [
    [0.01, 0.005, 0, 0.3],
    [0.1, 0.02, 0.1, 0.3],
  ],
  stokes_transient_distance: [
    [0.01, 0.005, 0, 0.3],
    [0.1, 0.02, 0.1, 0.3],
  ],
};
const camel = (name: string): string =>
  name.replace(/_([a-z])/g, (_, c: string) => c.toUpperCase());
// Given two valid inputs, when a part 3 function runs, then it equals the wrapper member bit for bit.
await test("part 3 functions equal the wrapper members", (): void => {
  for (const [name, inputs] of Object.entries(cases)) {
    const fn = bound[name] ?? assert.fail(`no custom function ${name}`);
    const member = f64[camel(name)] ?? assert.fail(`no wrapper member for ${name}`);
    for (const args of inputs) {
      const actual = new Float64Array([fn(...args)]);
      const expected = new Float64Array([member(...args)]);
      assert.deepEqual(new Uint8Array(actual.buffer), new Uint8Array(expected.buffer), name);
    }
  }
});
// Given a non-finite input, when a part 3 function runs, then it throws an Excel error.
await test("part 3 functions map errors", (): void => {
  for (const [name, inputs] of Object.entries(cases)) {
    const fn = bound[name] ?? assert.fail(`no custom function ${name}`);
    const args = [...(inputs[0] ?? [])];
    args[args.length - 1] = NaN;
    assert.throws(() => fn(...args), /#NUM!/, name);
  }
});
