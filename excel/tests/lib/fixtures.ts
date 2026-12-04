import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";

export function bits(value: number): string {
  const view = new DataView(new ArrayBuffer(8));
  view.setFloat64(0, value, true);
  return view.getBigUint64(0, true).toString(16).padStart(16, "0");
}

export function number(hex: string): number | undefined {
  if (hex === "-") return undefined;
  assert.match(hex, /^[0-9a-f]{16}$/);
  const view = new DataView(new ArrayBuffer(8));
  view.setBigUint64(0, BigInt(`0x${hex}`), true);
  return view.getFloat64(0, true);
}

export async function fixtures(path: URL): Promise<string[][]> {
  return (await readFile(path, "utf8"))
    .split(/\r?\n/)
    .filter((line) => line && !line.startsWith("#"))
    .map((line) => line.split("\t"));
}

export async function results(): Promise<string[][]> {
  const path = process.env.RICEMATH_FLUID_PARTICLES_RESULTS;
  assert.ok(path, "RICEMATH_FLUID_PARTICLES_RESULTS must name native results");
  const lines = (await readFile(path, "utf8")).trim().split(/\r?\n/);
  const end = lines.pop();
  assert.equal(end, `END ${String(lines.length)}`);
  return lines
    .map((line) => {
      const cells = line.split("\t");
      assert.equal(cells.length, 8);
      assert.equal(cells[0], "R");
      assert.ok(cells[1] === "f64" || cells[1] === "f32");
      return cells;
    })
    .filter((cells) => cells[1] === "f64");
}
