import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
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
    const fn = bound[name];
    assert.ok(fn);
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
  for (const fn of Object.values(bound)) {
    for (const value of [NaN, Infinity, -Infinity]) {
      assert.throws(() => fn(...Array<number>(fn.length).fill(value)), /#NUM!/, fn.name);
    }
  }
  assert.deepEqual([...seen].sort(), Object.keys(functions).sort());
  assert.equal(rows.length, 2332, "every native f64 row is present");
  assert.equal(replayed, 798, "every bound f64 row is replayed");
  const original = await fixtures(new URL("../../tests/fixtures/values.tsv", import.meta.url));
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
// Given no results path, when the reader runs, then it fails instead of skipping replay.
await test("missing native results fails replay", (): void => {
  const env = { ...process.env };
  delete env.RICEMATH_FLUID_PARTICLES_RESULTS;
  const helper = new URL("./lib/fixtures.ts", import.meta.url).href;
  const child = spawnSync(
    process.execPath,
    [
      "--experimental-strip-types",
      "--input-type=module",
      "--eval",
      `
      import { results } from ${JSON.stringify(helper)};
      await results();
    `,
    ],
    { env, encoding: "utf8", timeout: 5000 },
  );
  assert.ifError(child.error);
  assert.equal(child.status, 1);
  assert.match(child.stderr, /RICEMATH_FLUID_PARTICLES_RESULTS must name native results/);
});
// Given IEEE-754 edge values, when encoded and decoded, then their identities survive.
await test("bit conversion preserves signed zero and nonfinite values", (): void => {
  for (const value of [0, -0, Number.MIN_VALUE, Number.MAX_VALUE, Infinity, -Infinity, NaN]) {
    assert.ok(Object.is(number(bits(value)), value));
  }
});
