import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { test } from 'node:test';
const { load } = await import(process.env.FLUID_PARTICLES_WRAPPER ?? '../js/fluid-particles.js');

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
      if (row[column] === '-') {
        assert.equal(Object.hasOwn(module.f64, camel(name) + suffix), false, `${name}${suffix}: absent in table`);
        continue;
      }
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
  assert.throws(() => module.f64.stokesDragCoefficientRatio(1n << 63n));
  assert.throws(() => module.f64.stokesDragCoefficientRatio({ num: 1n, den: 1n << 63n }));
  assert.throws(() => module.f64.stokesDragCoefficientRatio({ num: 1, den: 2 }));
  assert.throws(() => module.f64.stokesDragCoefficientRatio());
  assert.throws(() => module.f64.stokesDragCoefficientI64(1));
  assert.deepEqual(module.f64.stokesDragCoefficientRatio({ num: 1n, den: 2n }), { num: 48n, den: 1n });
});

// Read numeric expressions from the table, never from hand-entered reference values.
function fraction(expression) {
  const parts = expression.trim().replace(/_f64/g, '').replaceAll('_', '').split('/');
  function decimal(text) {
    const [mantissa, exponent = '0'] = text.trim().toLowerCase().split('e');
    const digits = mantissa.replace('.', '');
    const power = Number(exponent) - (mantissa.split('.')[1]?.length ?? 0);
    return power >= 0 ? [BigInt(digits) * 10n ** BigInt(power), 1n]
      : [BigInt(digits), 10n ** BigInt(-power)];
  }
  const [a, b] = decimal(parts[0]);
  const [c, d] = parts.length === 1 ? [1n, 1n] : decimal(parts[1]);
  return { num: a * d, den: b * c };
}
function compare(call, plain, context) {
  let wanted;
  try { wanted = plain(); }
  catch { assert.throws(call, undefined, context); return; }
  const result = call();
  const value = typeof result === 'number' ? result : Number(result.num) / Number(result.den);
  assert.ok(Math.abs(value - wanted) <= 8 * Number.EPSILON * Math.max(1, Math.abs(wanted)), context);
}
for (const row of table) {
  const name = row.function;
  if (!module.functionNames.includes(name)) continue;
  const member = camel(name);
  const callback = name === 'terminal_reynolds_number' || name === 'terminal_velocity';
  const law = name === 'drag_coefficient' || name === 'settling_velocity';
  let expressions = row.example.split(',').map(s => s.trim());
  if (law) expressions = expressions.slice(1);
  if (callback) expressions = expressions.slice(0, -1);
  const pairs = expressions.map(fraction);
  const values = pairs.map(({ num, den }) => Number(num) / Number(den));
  if (law || callback) values.unshift(0, NaN);
  test(`Given ${name} table example, when F32 runs, then it matches single precision`, () => {
    assert.equal(module.f64[member + 'F32'](...values), module.f32[member](...values.map(Math.fround)));
    assert.equal(module.f32[member + 'F32'](...values), module.f64[member + 'F32'](...values));
  });
  if (row.ratio === '-' || law) continue;
  test(`Given ${name} table example, when Ratio runs, then it matches the plain result`, () => {
    for (const precision of [module.f64, module.f32]) {
      compare(() => precision[member + 'Ratio'](...pairs), () => module.f64[member](...values), name);
      const mixed = pairs.map(p => p.den === 1n ? p.num : p);
      assert.deepEqual(precision[member + 'Ratio'](...mixed), precision[member + 'Ratio'](...pairs));
    }
  });
  test(`Given ${name} integer inputs from the example, when I64 runs, then it matches Ratio`, () => {
    const integers = pairs.map(({ num, den }) => num / den);
    for (const precision of [module.f64, module.f32]) {
      let result;
      try { result = precision[member + 'Ratio'](...integers); }
      catch { assert.throws(() => precision[member + 'I64'](...integers)); continue; }
      assert.deepEqual(precision[member + 'I64'](...integers), result);
    }
  });
}

test('Given exact integers above 2^53, when an exact form runs, then no bits are lost', () => {
  const big = 2n ** 53n + 1n;
  assert.deepEqual(module.f64.bedHeightAtVoidageRatio(big, { num: 1n, den: 2n }, { num: 1n, den: 2n }),
    { num: big, den: 1n });
  assert.deepEqual(module.f64.stokesDragCoefficientRatio({ num: -1n, den: -2n }), { num: 48n, den: 1n });
});
