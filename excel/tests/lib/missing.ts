// The 13 functions that the add-in gained after the fixture replay: their reference rows are
// read in place from tests/data/ (not through the native results file).
import { readFileSync } from "node:fs";

export const ARITY: Record<string, number> = {
  di_felice_wall_factor: 2,
  francis_wall_factor: 1,
  haberman_sayre_wall_factor: 1,
  munroe_wall_factor: 1,
  dimensionless_diameter: 5,
  dimensionless_velocity: 5,
  ferguson_church_dimensionless_velocity: 3,
  stokes_number: 5,
  holzer_sommerfeld_drag_coefficient: 3,
  tran_cong_drag_coefficient: 3,
  hadamard_rybczynski_drag_coefficient: 2,
  hadamard_rybczynski_factor: 1,
  hadamard_rybczynski_terminal_velocity: 6,
};

export interface Row {
  name: string;
  args: number[];
  error: string;
  want: number;
  k: number;
}

function lines(file: string): string[][] {
  return readFileSync(new URL(`../../../tests/data/${file}`, import.meta.url), "utf8")
    .split("\n")
    .filter((l) => l && !l.startsWith("#"))
    .map((l) => l.split("\t"));
}
function okOf(cells: string[], err: number): [number, number] {
  const flag = cells[err];
  return flag !== "-" && flag !== "O" ? [0, 0] : [Number(cells[err + 1]), Number(cells[err + 2])];
}

/** Return the f64 reference rows of the 13 functions. */
export function rows(): Row[] {
  const out: Row[] = [];
  for (const [stem, err] of [
    ["wall_factor", 3],
    ["settling_numbers", 6],
    ["drag_more_shape", 4],
  ] as const) {
    for (const cells of lines(`${stem}.tsv`)) {
      const name = cells[0] ?? "";
      const n = ARITY[name];
      if (n === undefined) continue;
      const args = stem === "wall_factor" ? cells.slice(1, 3).slice(-n) : cells.slice(1, 1 + n);
      const [want, k] = okOf(cells, err);
      out.push({ name, args: args.map(Number), error: cells[err] ?? "", want, k });
    }
  }
  for (const cells of lines("fluid_sphere.tsv")) {
    const name = cells[0] ?? "";
    const n = ARITY[name];
    if (n === undefined) continue;
    const args = cells.slice(1, 1 + n).map(Number);
    if (name === "hadamard_rybczynski_terminal_velocity") {
      const [, rp = 0, rf = 0] = args;
      const spread = (Math.abs(rp) + Math.abs(rf)) / Math.abs(rp - rf);
      out.push({
        name,
        args,
        error: "-",
        want: Number(cells[7]),
        k: Number(cells[8]) * (1 + spread),
      });
    } else if (cells[3] !== "X") {
      const [want, k] = okOf(cells, 4);
      out.push({ name, args, error: cells[4] ?? "", want, k });
    }
  }
  return out;
}
