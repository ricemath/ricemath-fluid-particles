import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load } from "../../wasm/js/fluid-particles.js";
import { setEngine, setErrorFactory } from "../src/engine.ts";
import * as functions from "../src/functions.ts";
import { bits, fixtures, number, results } from "./lib/fixtures.ts";

// Given native results, when bound Excel functions run, then bits and mapped errors agree.
await test("every bound fixture row preserves bits or Excel error", async (): Promise<void> => {
  const rows = await results();
  const wasm = process.env.RICEMATH_FLUID_PARTICLES_WASM;
  assert.ok(wasm, "RICEMATH_FLUID_PARTICLES_WASM must name the module");
  setEngine(await load(await readFile(wasm)));
  setErrorFactory((code, message): Error => new Error(`${code}: ${message}`));
  assert.equal(Object.keys(functions).length, 32, "all requested custom functions exist");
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
    const fn = functions[name as keyof typeof functions];
    const args = encoded.split(",").map((hex): number => {
      const value = number(hex);
      assert.ok(value !== undefined);
      return value;
    });
    if (status === "0") assert.equal(bits(fn(...args)), result, id);
    else {
      assert.equal(number(result), undefined, id);
      const kind = Number(status) & 255;
      const code = kind === 1 || kind === 3 ? "#NUM!" : "#VALUE!";
      assert.throws(
        () => fn(...args),
        (error: unknown): boolean =>
          error instanceof Error &&
          error.message.startsWith(`${code}:`) &&
          (field === "-" || error.message.includes(field)),
        id,
      );
    }
    seen.add(name);
    replayed++;
  }
  for (const fn of Object.values(functions)) {
    for (const value of [NaN, Infinity, -Infinity]) {
      assert.throws(
        () =>
          fn(...(Array<number>(fn.length).fill(value) as [number, number, number, number, number])),
        /#NUM!/,
        fn.name,
      );
    }
  }
  assert.deepEqual([...seen].sort(), Object.keys(functions).sort());
  const original = await fixtures(new URL("../../../tests/fixtures/values.tsv", import.meta.url));
  assert.equal(original.length - 1, 2162);
  console.log(
    `Excel replay: ${String(replayed)} bound f64 rows; ${String(rows.length - replayed)} unbound`,
    Object.fromEntries(unbound),
  );
});

await test("absent result bits are never parsed as hex", (): void => {
  assert.equal(number("-"), undefined);
  assert.throws(() => number("not hex"));
});
