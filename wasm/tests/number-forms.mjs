import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { test } from 'node:test';
import { load } from '../js/fluid-particles.js';

const module = await load(await readFile(process.env.FLUID_PARTICLES_WASM
  ?? 'target/wasm/ricemath_fluid_particles_wasm.wasm'));
const camel = name => name.replace(/_([a-z])/g, (_, c) => c.toUpperCase());
const table = (await readFile('docs/number-forms.tsv', 'utf8')).trim().split('\n').slice(1)
  .map(line => Object.fromEntries(line.split('\t').map((value, i) =>
    [['module', 'function', 'f64', 'f32', 'uncertain', 'ratio', 'integer', 'formula', 'example', 'reason'][i], value])));

test('Given listed forms, when coverage runs, then each exists or has a documented technical exception', async () => {
  const page = await readFile('wasm/js/README.md', 'utf8');
  for (const row of table) {
    const name = row.function;
    for (const [column, suffix] of [['f32', 'F32'], ['ratio', 'Ratio'], ['integer', 'I64']]) {
      if (row[column] === '-') continue;
      if (!module.functionNames.includes(name) || (suffix !== 'F32' && ['drag_coefficient', 'settling_velocity'].includes(name))) {
        assert.ok(page.includes(`\`${name}\``), `${name}: undocumented ${column} exception`);
      } else {
        for (const precision of [module.f64, module.f32]) {
          assert.equal(typeof precision[camel(name) + suffix], 'function', `${name}${suffix}`);
        }
      }
    }
  }
});

test('Given unsafe integers and invalid ratios, when rounded forms run, then they fail before rounding', () => {
  assert.throws(() => module.f64.schillerNaumannDragCoefficientRatio(2n ** 53n + 1n));
  assert.throws(() => module.f64.schillerNaumannDragCoefficientI64(2n ** 53n + 1n));
  assert.throws(() => module.f64.stokesDragCoefficientRatio({ num: 1n, den: 0n }));
  assert.throws(() => module.f64.stokesDragCoefficientRatio(2n ** 63n));
  assert.throws(() => module.f64.stokesDragCoefficientF32(2 ** 128));
  assert.deepEqual(module.f64.stokesDragCoefficientRatio({ num: 1n, den: 2n }), { num: 48n, den: 1n });
});
