import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { load, FluidParticlesError } from '../js/fluid-particles.js';

// The 13 functions that the module lacked: each reference row of tests/data/, read in place,
// in both precisions, with the bound |y-o| <= k eps |o| of the Rust tests, and one invalid input.
const ARITY = {
  di_felice_wall_factor: 2, francis_wall_factor: 1, haberman_sayre_wall_factor: 1, munroe_wall_factor: 1,
  dimensionless_diameter: 5, dimensionless_velocity: 5, ferguson_church_dimensionless_velocity: 3,
  stokes_number: 5, holzer_sommerfeld_drag_coefficient: 3, tran_cong_drag_coefficient: 3,
  hadamard_rybczynski_drag_coefficient: 2, hadamard_rybczynski_factor: 1, hadamard_rybczynski_terminal_velocity: 6,
};
const EPS = { '': 2 ** -52, _f32: 2 ** -23 };
const KINDS = { InvalidInput: 1, OutOfRange: 2, NoValue: 3 };
const camel = name => name.replace(/_([a-z0-9])/g, (_, c) => c.toUpperCase());
const lines = async file => (await readFile(new URL(`../../tests/data/${file}`, import.meta.url), 'utf8'))
  .split('\n').filter(l => l && !l.startsWith('#')).map(l => l.split('\t'));
const okOf = (cells, err) => (cells[err] !== '-' && cells[err] !== 'O') ? [0, 0] : [Number(cells[err + 1]), Number(cells[err + 2])];

async function rows(suffix) {
  const out = [];
  for (const [stem, err] of [['wall_factor', 3], ['settling_numbers', 6], ['drag_more_shape', 4]]) {
    for (const cells of await lines(`${stem}${suffix}.tsv`)) {
      const name = cells[0];
      if (!(name in ARITY)) continue;
      const n = ARITY[name];
      const args = stem === 'wall_factor' ? cells.slice(1, 3).slice(-n) : cells.slice(1, 1 + n);
      out.push([name, args.map(Number), cells[err], ...okOf(cells, err)]);
    }
  }
  for (const cells of await lines(`fluid_sphere${suffix}.tsv`)) {
    const name = cells[0];
    const n = ARITY[name];
    const args = cells.slice(1, 1 + n).map(Number);
    if (name === 'hadamard_rybczynski_terminal_velocity') {
      const spread = (Math.abs(args[1]) + Math.abs(args[2])) / Math.abs(args[1] - args[2]);
      out.push([name, args, '-', Number(cells[7]), Number(cells[8]) * (1 + spread)]);
    } else if (cells[3] !== 'X') {
      out.push([name, args, cells[4], ...okOf(cells, 4)]);
    }
  }
  return out;
}

try {
  const m = await load(await readFile(process.argv[2]));
  let checked = 0;
  let errors = 0;
  for (const [suffix, type] of [['', 'f64'], ['_f32', 'f32']]) {
    const seen = new Set();
    for (const [name, args, error, want, k] of await rows(suffix)) {
      seen.add(name);
      const member = camel(name);
      assert.equal(typeof m[type][member], 'function', `${type} ${member} exists`);
      if (error !== '-') {
        const [kind, field] = error.split(':'); // a bare word is a field name or a kind with no field
        assert.throws(() => m[type][member](...args), e => e instanceof FluidParticlesError
          && (!(kind in KINDS) || (e.status & 255) === KINDS[kind]) && (!field || e.field === field), `${type} ${name} ${args}`);
        errors++;
      } else {
        const got = m[type][member](...args);
        assert.ok(Math.abs(got - want) <= k * EPS[suffix] * Math.abs(want), `${type} ${name} ${args}: ${got} vs ${want}`);
      }
      checked++;
    }
    assert.deepEqual([...seen].sort(), Object.keys(ARITY).sort(), `${type} every function has rows`);
  }
  assert.ok(errors >= 13, 'error rows');
  // Given an invalid input, when called, then it throws FluidParticlesError that names the argument.
  assert.throws(() => m.f64.francisWallFactor(Number.NaN), FluidParticlesError);
  assert.throws(() => m.f64.hadamardRybczynskiDragCoefficient(-1, 0.5), FluidParticlesError);
  assert.throws(() => m.f32.stokesNumber(1, -1e-3, 2650, 1e-3, 0.01), FluidParticlesError);
  // Given measured inputs, when called, then the result has a value, a deviation and a gradient.
  const u = m.f64.stokesNumber({ value: 1, stdDev: 0.01 }, 1e-3, 2650, 1e-3, 0.01);
  assert.equal(u.gradient.length, 5);
  assert.ok(u.stdDev > 0);
  console.log(`wasm missing functions: ${checked} reference rows (${errors} errors), 13 functions, both precisions`);
} catch (error) {
  console.error(`wasm missing functions: ${error.message}`);
  process.exitCode = 1;
}
