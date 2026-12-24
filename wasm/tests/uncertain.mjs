// Uncertain JavaScript calls: usage `node wasm/tests/uncertain.mjs <module.wasm>`.
// Each block states its Given / When / Then; the data comes from tests/data/uncertain_reference.tsv.
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import * as wrapper from '../js/fluid-particles.js';

const bytes = await readFile(process.argv[2] ?? new URL('../../target/wasm/ricemath_fluid_particles_wasm.wasm', import.meta.url));
const module = await wrapper.load(bytes);
const camel = name => name.replace(/_([a-z])/g, (_, letter) => letter.toUpperCase());
const bits = x => new BigUint64Array(new Float64Array([x]).buffer)[0];
const close = (actual, expected, context) => {
  const scale = Math.max(Math.abs(expected), 1e-300);
  assert.ok(Math.abs(actual - expected) <= 1e-9 * scale + 1e-300, `${context}: ${actual} versus ${expected}`);
};
const warnings = [];
const originalWarn = console.warn;
console.warn = message => { warnings.push(String(message)); };
let checks = 0;
const section = (title, body) => { body(); checks += 1; originalWarn(`ok ${checks} ${title}`); };

const rows = (await readFile(new URL('../../tests/data/uncertain_reference.tsv', import.meta.url), 'utf8'))
  .split('\n').filter(line => line && !line.startsWith('#')).map(line => line.split('\t'));
const list = text => text.split(',').map(Number);

section('Plain JavaScript compatibility: numbers keep their bits, signature and errors', () => {
  for (const precision of ['f64', 'f32']) {
    const f = module[precision];
    assert.equal(bits(f.stokesDragCoefficient(0.5)), bits(f.call('stokes_drag_coefficient', [0.5])));
    assert.equal(typeof f.richardsonZakiExponent(0.5, 0.1), 'number');
    assert.throws(() => f.stokesDragCoefficient(2), wrapper.FluidParticlesError);
    // A string is not a record: the plain coercion is kept.
    assert.equal(bits(f.stokesDragCoefficient('0.5')), bits(f.stokesDragCoefficient(0.5)));
  }
  const plainError = (() => { try { module.f64.stokesDragCoefficient(2); } catch (e) { return e; } })();
  const mixedError = (() => { try { module.f64.stokesDragCoefficient({ value: 2, stdDev: 0 }); } catch (e) { return e; } })();
  assert.equal(mixedError.code, plainError.code);
  assert.equal(mixedError.field, plainError.field);
  const start = performance.now();
  for (let i = 0; i < 20000; i++) module.f64.stokesDragCoefficient(0.5);
  assert.ok(performance.now() - start < 5000, 'plain calls stay fast');
});

section('JavaScript reference agreement: value, stdDev and gradient match the reference table', () => {
  let count = 0;
  for (const [name, values, stdDevs, value, gradient, outputStdDev] of rows) {
    const base = name.replace(/_(propagate|u)$/, '');
    const member = camel(base);
    if (!(member in module.f64)) continue;
    const v = list(values);
    const s = list(stdDevs);
    const inputs = v.map((x, i) => (i % 2 === 0 || true ? { value: x, stdDev: s[i] } : x));
    const result = module.f64[member](...inputs);
    close(result.value, Number(value), `${name} value`);
    close(result.stdDev, Number(outputStdDev), `${name} stdDev`);
    list(gradient).forEach((g, i) => close(result.gradient[i], g, `${name} gradient ${i}`));
    assert.equal(bits(result.value), bits(module.f64[member](...v)), `${name} nominal bits`);
    // Mixed numbers and records: an exact input has zero standard deviation.
    const mixed = module.f64[member](...v.map((x, i) => (i === 0 ? inputs[0] : x)));
    assert.equal(bits(mixed.value), bits(result.value));
    const exact = module.f64[member](...v.map(x => ({ value: x, stdDev: 0 })));
    assert.equal(exact.stdDev, 0, `${name} exact inputs`);
    count += 1;
  }
  assert.ok(count > 50, `reference rows checked: ${count}`);
});

section('Shared variance propagation: sum of g[i] g[j] u[i] u[j] r[i][j]', () => {
  const values = [0.5, 0.1];
  const u = [0.0005, 0.0001];
  const independent = module.f64.propagate('richardson_zaki_exponent', values, u);
  const identity = module.f64.propagate('richardson_zaki_exponent', values, u, [[1, 0], [0, 1]]);
  assert.equal(independent.stdDev, identity.stdDev);
  for (const r of [-0.5, 0.25, 0.9]) {
    const result = module.f64.propagate('richardson_zaki_exponent', values, u, [[1, r], [r, 1]]);
    const g = result.gradient;
    const variance = g[0] ** 2 * u[0] ** 2 + g[1] ** 2 * u[1] ** 2 + 2 * g[0] * g[1] * u[0] * u[1] * r;
    close(result.stdDev ** 2, variance, `correlation ${r}`);
  }
  assert.throws(() => module.f64.propagate('richardson_zaki_exponent', values, u, [[1, 2], [2, 1]]), e => e.code === 'bad_correlation');
  assert.throws(() => module.f64.propagate('richardson_zaki_exponent', values, u, [[1]]), e => e.code === 'bad_correlation');
});

section('JavaScript invalid inputs: std_dev, Uncertain objects and plain errors', () => {
  for (const bad of [-1, NaN, Infinity, '1', undefined]) {
    assert.throws(() => module.f64.stokesDragCoefficient({ value: 0.5, stdDev: bad }),
      e => e instanceof wrapper.FluidParticlesError && e.field === 'std_dev' && e.code === 'bad_std_dev', String(bad));
  }
  assert.throws(() => module.f64.stokesDragCoefficient({ value: 0.5, std_dev: 0.1 }), /RiceMath Uncertain/);
  assert.throws(() => module.f64.stokesDragCoefficient({ value: 0.5, stdDev: 0.1, gradient: [1], warnings: [] }), /RiceMath Uncertain/);
  assert.throws(() => module.f64.stokesDragCoefficient({ value: 0.5, stdDev: 0.1, extra: 1 }), /no other key/);
  assert.throws(() => module.f64.stokesDragCoefficient({ value: 'x', stdDev: 0.1 }), /value must be a number/);
  assert.throws(() => module.f64.stokesDragCoefficient({ value: 0.5, stdDev: 0.1 }, 1), /wrong argument count/);
  assert.throws(() => module.f64.dragCoefficient({ value: 0, stdDev: 0 }, 0, 1), /argument count|no uncertainty/);
  assert.throws(() => module.f64.stokesDragCoefficient({ value: 5, stdDev: 0.1 }), e => e.code === 'out_of_range' && e.field === 're');
});

section('JavaScript input limit warnings: near_limit names the input in warnings and console.warn', () => {
  warnings.length = 0;
  const near = module.f64.stokesDragCoefficient({ value: 0.99, stdDev: 0.01 });
  assert.equal(near.warnings.length, 1);
  assert.equal(near.warnings[0].kind, 'near_limit');
  assert.equal(near.warnings[0].input, 're');
  assert.equal(warnings.length, 1);
  assert.match(warnings[0], /near_limit.*re/);
  warnings.length = 0;
  const far = module.f64.stokesDragCoefficient({ value: 0.5, stdDev: 0.001 });
  assert.deepEqual(far.warnings, []);
  assert.equal(warnings.length, 0);
});

section('Runtime seam propagation: corners get u + s, jumps are unavailable, zero uncertainty is finite', () => {
  const seam = (re, wall, u) => module.f64.richardsonZakiExponent({ value: re, stdDev: u[0] }, { value: wall, stdDev: u[1] });
  // Jump at re = 1 (step 0.1): no output remains, so the call raises the unavailable error.
  assert.throws(() => seam(1.0, 0.0, [0.00445, 0]), e => e.code === 'unavailable' && e.kind === 10);
  // Corner at re = 200, wall_ratio 0: the standard deviation stays finite and not smaller than the side value.
  const corner = seam(200, 0.0, [0.00261973, 0]);
  assert.ok(Number.isFinite(corner.stdDev) && corner.stdDev >= 0.00261973 * 0.00130987 * 0.99, 'corner stdDev');
  // Zero uncertainty at a seam: no division by zero.
  const exact = seam(200, 0.0, [0, 0]);
  assert.equal(exact.stdDev, 0);
  assert.ok(exact.gradient.every(Number.isFinite));
  // Linked inputs on both sides of a seam use the full correlation.
  const linked = module.f64.propagate('richardson_zaki_exponent', [200, 0.0], [0.00261973, 0.001], [[1, 0.5], [0.5, 1]]);
  assert.ok(Number.isFinite(linked.stdDev));
});

// JavaScript public contract: plain overload first, documents and Fourier names.
{
  const ts = await readFile(new URL('../js/fluid-particles.d.ts', import.meta.url), 'utf8');
  const lines = ts.split('\n');
  const plain = lines.findIndex(l => l.startsWith('  stokesDragCoefficient(re: number): number;'));
  assert.ok(plain >= 0 && lines[plain + 1] === '  stokesDragCoefficient(re: number | Measured): Uncertain;', 'plain overload first');
  const readme = await readFile(new URL('../js/README.md', import.meta.url), 'utf8');
  const docs = await readFile(new URL('../../docs/wasm.md', import.meta.url), 'utf8');
  for (const text of [readme, docs]) {
    assert.match(text, /Plain calls do not change/);
    assert.match(text, /independent/);
    assert.match(text, /correlat/);
    assert.ok(text.indexOf('## Uncertainty') > text.indexOf('```js'), 'uncertainty section after the plain examples');
  }
  assert.doesNotMatch(ts, /_u\(/, 'no wasm sample-array API without the _u suffix');
  checks += 1;
  originalWarn(`ok ${checks} JavaScript public contract`);
}
console.warn = originalWarn;
console.log(`uncertain check: ${checks} blocks passed`);
