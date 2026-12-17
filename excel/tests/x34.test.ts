import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load } from "../../wasm/js/fluid-particles.js";
import { setEngine, setErrorFactory } from "../src/engine.ts";
import * as functions from "../src/functions.ts";
import { bits } from "./lib/fixtures.ts";

// Short row names of tests/data/x34.tsv for the X34 functions that wasm exports.
const exported: Record<string, string> = {
  re_pl: "power_law_particle_reynolds_number",
  cd_amu: "power_law_drag_coefficient_amu",
  cd_kmy: "power_law_drag_coefficient_kmy",
  vt_amu: "power_law_terminal_velocity_amu",
  vt_kmy: "power_law_terminal_velocity_kmy",
  yield: "gravity_yield_number",
  eotvos: "eotvos_number",
  morton: "morton_number",
  mendelson: "mendelson_bubble_velocity",
  davies_taylor: "davies_taylor_bubble_velocity",
  tom_clean: "bubble_drag_coefficient_tomiyama_clean",
  tom_dirty: "bubble_drag_coefficient_tomiyama_contaminated",
  ishii_zuber: "distorted_drag_coefficient_ishii_zuber",
  grace: "grace_terminal_velocity",
  jeschar: "random_bed_voidage_jeschar",
  dixon: "random_bed_voidage_dixon",
};

// Given the X34 wasm exports, when each Excel function runs, then it is registered and equals wasm bit for bit.
await test("Every x34 wasm export has an Excel custom function", async (): Promise<void> => {
  const wasm = process.env.RICEMATH_FLUID_PARTICLES_WASM;
  assert.ok(wasm, "RICEMATH_FLUID_PARTICLES_WASM must name the module");
  const wrapper = await load(await readFile(wasm));
  setEngine(wrapper);
  setErrorFactory((code, message): Error => new Error(`${code}: ${message}`));
  const register = await readFile("excel/src/register.ts", "utf8");
  const bound: Record<string, (...args: number[]) => number> = functions;
  const data = await readFile("tests/data/x34.tsv", "utf8");
  const seen = new Set<string>();
  for (const line of data.split("\n")) {
    const [short = "", list = ""] = line.split("\t");
    const name = exported[short];
    if (!name) continue;
    const fn = bound[name] ?? assert.fail(`no custom function ${name}`);
    const id = name.toUpperCase();
    assert.match(
      register,
      new RegExp(`\\b${id}:\\s+functions\\.${name},`),
      `${id} is not registered`,
    );
    const args = list.split(",").map(Number);
    assert.equal(bits(fn(...args)), bits(wrapper.f64.call(name, args)), line);
    seen.add(name);
  }
  assert.deepEqual([...seen].sort(), Object.values(exported).sort());
});
