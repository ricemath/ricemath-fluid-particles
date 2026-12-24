import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load } from "../../wasm/js/fluid-particles.js";
import { setEngine } from "../src/engine.ts";
import * as plain from "../src/functions.ts";
import * as uncertain from "../src/functions_u.ts";

const wasmPath = process.env.RICEMATH_FLUID_PARTICLES_WASM;
assert.ok(wasmPath, "RICEMATH_FLUID_PARTICLES_WASM must name the wasm module");
setEngine(await load(await readFile(wasmPath)));

type Fn = (...args: number[]) => (number | string)[][];
const u = uncertain as unknown as Record<string, Fn>;
const p = plain as unknown as Record<string, (...args: number[]) => number>;
const rows = readFileSync("tests/data/uncertain_reference.tsv", "utf8")
  .split("\n")
  .filter((line) => line && !line.startsWith("#"))
  .map((line) => line.split("\t"))
  .filter((cells) => cells[0]?.endsWith("_u") && u[cells[0]] !== undefined);
const list = (text: string): number[] => text.split(",").map(Number);
const close = (actual: number, expected: number): boolean =>
  Math.abs(actual - expected) <= 1e-9 * Math.abs(expected) + 1e-300;

await test("Given the reference table, when each _U function runs, then value and std_dev agree", (): void => {
  assert.ok(rows.length >= 150, "every in-scope function has reference rows");
  for (const [name, values, deviations, value, , deviation] of rows) {
    const row = u[name ?? ""]?.(...list(values ?? ""), ...list(deviations ?? ""));
    assert.ok(row?.[0] !== undefined, `${name ?? ""}: no result`);
    const [cells] = row;
    assert.equal(row.length, 1);
    assert.equal(typeof cells[2], "string");
    assert.ok(close(Number(cells[0]), Number(value)), `${name ?? ""} value`);
    assert.ok(close(Number(cells[1]), Number(deviation)), `${name ?? ""} std_dev`);
  }
});
await test("Given a _U call, when the value is compared with the plain call, then the bits are equal", (): void => {
  for (const [name, values, deviations] of rows) {
    const plainName = (name ?? "").slice(0, -2);
    const nominal = list(values ?? "");
    const cells = u[name ?? ""]?.(...nominal, ...list(deviations ?? ""))[0] ?? [];
    const expected = new Float64Array([p[plainName]?.(...nominal) ?? NaN]);
    const actual = new Float64Array([Number(cells[0])]);
    assert.deepEqual(new Uint8Array(actual.buffer), new Uint8Array(expected.buffer));
  }
});
await test("Given empty or zero std_dev cells, when called, then std_dev is 0 and the note is empty", (): void => {
  const fn = u.stokes_drag_coefficient_u;
  assert.ok(fn);
  assert.deepEqual(fn(0.5, 0), [[48, 0, ""]]);
  assert.deepEqual(fn(0.5, undefined as unknown as number), [[48, 0, ""]]);
});
await test("Given a nominal point near a limit, when called, then the note names the input", (): void => {
  const cells = u.stokes_drag_coefficient_u?.(0.99, 0.01)[0];
  assert.ok(cells);
  assert.match(String(cells[2]), /near_limit: re/);
  assert.equal(typeof cells[0], "number");
});
await test("Given a bad std_dev or an out-of-range nominal value, when called, then it is #NUM! and names the input", (): void => {
  const fn = u.stokes_drag_coefficient_u;
  assert.ok(fn);
  for (const bad of [-1, Infinity, NaN]) assert.throws(() => fn(0.5, bad), /#NUM!.*std_dev/);
  assert.throws(() => fn(0, 0.1), /#NUM!.*re/);
});
await test("Given the plain functions, when listed, then each keeps its name and arity", (): void => {
  assert.equal(plain.stokes_drag_coefficient.length, 1);
  assert.equal(plain.fluidized_bed_pressure_drop.length, 5);
  assert.equal(uncertain.stokes_drag_coefficient_u.length, 2);
  assert.equal(uncertain.fluidized_bed_pressure_drop_u.length, 10);
});
