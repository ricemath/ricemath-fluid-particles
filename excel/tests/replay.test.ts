import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load } from "../../wasm/js/fluid-particles.js";
import { setEngine, setErrorFactory } from "../src/engine.ts";
import * as functions from "../src/functions.ts";
import { bits, number, results } from "./lib/fixtures.ts";
import { ARITY } from "./lib/missing.ts";
// Given native results, when bound Excel functions run, then bits and mapped errors agree.
await test("every bound fixture row preserves bits or Excel error", async (): Promise<void> => {
  const rows = await results();
  const wasm = process.env.RICEMATH_FLUID_PARTICLES_WASM;
  assert.ok(wasm, "RICEMATH_FLUID_PARTICLES_WASM must name the module");
  const wrapper = await load(await readFile(wasm));
  const wasm_f64 = wrapper.f64;
  setEngine(wrapper);
  setErrorFactory((code, message): Error => new Error(`${code}: ${message}`));
  const camel = (name: string): string =>
    name.replace(/_([a-z])/g, (_, c: string) => c.toUpperCase());
  const bound_members = new Set(Object.keys(functions).map(camel));
  for (const member of Object.keys(wasm_f64)) {
    // Number forms use bigint or choose precision; Office numeric cells use the plain functions.
    if (/(F32|Ratio|I64)$/.test(member)) {
      assert.ok(bound_members.has(member.replace(/(F32|Ratio|I64)$/, "")), member);
    } else if (member !== "call") {
      assert.ok(bound_members.has(member), `no custom function for ${member}`);
    }
  }
  const bound: Record<string, (...args: number[]) => number> = functions;
  const seen = new Set<string>();
  let replayed = 0;
  const unbound = new Map<string, number>();
  for (const row of rows) {
    const [, , name, id, encoded, status, result, field] = row;
    assert.ok(name && id && encoded && status && result && field);
    if (!Object.hasOwn(functions, name)) {
      unbound.set(name, (unbound.get(name) ?? 0) + 1);
      continue;
    }
    const fn = bound[name] ?? assert.fail("missing binding");
    const args = encoded.split(",").map((hex): number => number(hex) ?? assert.fail("no bits"));
    if (status === "0") assert.equal(bits(fn(...args)), result, id);
    else {
      assert.equal(number(result), undefined, id);
      const kind = Number(status) & 255;
      const code = kind === 1 || kind === 3 ? "#NUM!" : "#VALUE!";
      const message = new RegExp(`^${code}:.*${field === "-" ? "" : field}`);
      assert.throws(() => fn(...args), { message }, id);
    }
    seen.add(name);
    replayed++;
  }
  for (const fn of Object.values(bound)) {
    for (const value of [NaN, Infinity, -Infinity]) {
      // A law code is an enum: a nonfinite code is a wrong value, not a number error.
      const law = /^(drag_coefficient|settling_velocity|terminal_)/.test(fn.name);
      assert.throws(
        () => fn(...Array<number>(fn.length).fill(value)),
        law ? /#(NUM|VALUE)!/ : /#NUM!/,
        fn.name,
      );
    }
  }
  // The 13 added functions are replayed from tests/data/ in place by missing.test.ts.
  const inPlace = new Set(Object.keys(ARITY));
  assert.deepEqual(
    [...seen].sort(),
    Object.keys(functions)
      .filter((name) => !inPlace.has(name))
      .sort(),
  );
  assert.equal(rows.length, 2412, "every native f64 row is present");
  assert.equal(replayed, 2412, "every bound f64 row is replayed");
  console.log(
    `Excel replay: ${String(replayed)} bound f64 rows; ${String(rows.length - replayed)} unbound`,
    Object.fromEntries(unbound),
  );
});
// Given no results path, when the reader runs, then it fails instead of skipping replay.
await test("missing native results fails replay", async (context): Promise<void> => {
  const original = process.env.RICEMATH_FLUID_PARTICLES_RESULTS;
  context.after((): void => {
    if (original === undefined) delete process.env.RICEMATH_FLUID_PARTICLES_RESULTS;
    else process.env.RICEMATH_FLUID_PARTICLES_RESULTS = original;
  });
  delete process.env.RICEMATH_FLUID_PARTICLES_RESULTS;
  await assert.rejects(results, /RICEMATH_FLUID_PARTICLES_RESULTS must name native results/);
});
// Given IEEE-754 edge values, when encoded and decoded, then their identities survive.
await test("bit conversion preserves signed zero and nonfinite values", (): void => {
  assert.equal(number("-"), undefined);
  assert.throws(() => number("not hex"));
  for (const value of [0, -0, Number.MIN_VALUE, Number.MAX_VALUE, Infinity, -Infinity, NaN]) {
    assert.ok(Object.is(number(bits(value)), value));
  }
});
