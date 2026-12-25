import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load } from "../../wasm/js/fluid-particles.js";
import { setEngine, setErrorFactory } from "../src/engine.ts";
import * as functions from "../src/functions.ts";
import { ARITY, rows } from "./lib/missing.ts";

// Given each reference row of the 13 added functions, when the Excel function runs,
// then the value is within k eps of o, or the call gives an Excel error.
await test("the 13 added functions agree with tests/data/ and report errors", async (): Promise<void> => {
  const wasm = process.env.RICEMATH_FLUID_PARTICLES_WASM;
  assert.ok(wasm, "RICEMATH_FLUID_PARTICLES_WASM must name the module");
  setEngine(await load(await readFile(wasm)));
  setErrorFactory((code, message): Error => new Error(`${code}: ${message}`));
  const bound: Record<string, (...args: number[]) => number> = functions;
  const seen = new Set<string>();
  let errors = 0;
  for (const { name, args, error, want, k } of rows()) {
    const fn = bound[name] ?? assert.fail(`no function ${name}`);
    if (error !== "-") {
      assert.throws(() => fn(...args), /^Error: #(NUM|VALUE)!/, `${name} ${args.join(",")}`);
      errors++;
    } else {
      const got = fn(...args);
      assert.ok(
        Math.abs(got - want) <= k * Number.EPSILON * Math.abs(want),
        `${name} ${args.join(",")}`,
      );
    }
    seen.add(name);
  }
  assert.deepEqual([...seen].sort(), Object.keys(ARITY).sort());
  assert.ok(errors >= 13);
  // Given an invalid input, when called, then the result is a number error that names the argument.
  assert.throws(() => functions.francis_wall_factor(1), /#NUM!.*wall_ratio/);
  assert.throws(() => functions.stokes_number(1, -1e-3, 2650, 1e-3, 0.01), /#NUM!.*diameter/);
});
