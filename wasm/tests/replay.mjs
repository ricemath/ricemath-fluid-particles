import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { createInterface } from 'node:readline';
import { load, LAW, STATUS, FluidParticlesError } from '../js/fluid-particles.js';

// Given native fixture results, when replayed through wasm, then statuses and bits agree.
try {
  const module = await WebAssembly.compile(await readFile(process.argv[2]));
  assert.deepEqual(WebAssembly.Module.imports(module), [], 'module must have no imports');
  const m = await load(module);
  const e = m.exports;
  const scratch = new DataView(new ArrayBuffer(8));
  function number(hex) {
    assert.match(hex, /^[0-9a-f]{16}$/, 'f64 bits');
    scratch.setBigUint64(0, BigInt(`0x${hex}`), true);
    return scratch.getFloat64(0, true);
  }
  function bits(value) {
    scratch.setFloat64(0, value, true);
    return scratch.getBigUint64(0, true).toString(16).padStart(16, '0');
  }
  function raw(type, name, args) {
    const address = e.rm_fluidparticles_wasm_args(args.length);
    new Float64Array(e.memory.buffer, address, args.length).set(args);
    const id = m.functionNames.indexOf(name);
    assert.ok(id >= 0, `unknown function ${name}`);
    const status = (type === 'f64' ? e.rm_fluidparticles_wasm_call : e.rm_fluidparticles_wasm_call_f32)(id);
    const detail = e.rm_fluidparticles_wasm_detail_ptr();
    assert.equal(new DataView(e.memory.buffer).getInt32(detail, true), status, 'detail status');
    const bytes = new Uint8Array(e.memory.buffer, detail + 48, 32);
    const field = new TextDecoder().decode(bytes.subarray(0, bytes.indexOf(0)));
    const count = e.rm_fluidparticles_wasm_result_len();
    const result = count === 1 ? new DataView(e.memory.buffer).getBigUint64(e.rm_fluidparticles_wasm_result_ptr(), true).toString(16).padStart(16, '0') : '-';
    return { status, field, count, result };
  }
  const counts = { f64: 0, f32: 0 };
  const seen = new Set();
  const differences = [];
  let end;
  for await (const line of createInterface({ input: process.stdin, crlfDelay: Infinity })) {
    if (line.startsWith('END ')) {
      assert.equal(end, undefined, 'duplicate END');
      end = Number(line.slice(4));
      continue;
    }
    const [tag, type, name, row, encoded, status, result, field, extra] = line.split('\t');
    assert.equal(end, undefined, 'R line after END');
    assert.equal(tag, 'R', 'row tag');
    assert.ok(Object.hasOwn(counts, type), `unknown precision ${type}`);
    assert.equal(extra, undefined, 'row column count');
    counts[type]++;
    seen.add(name);
    try {
      const actual = raw(type, name, encoded.split(',').map(number));
      assert.equal(actual.status, Number(status), 'status');
      assert.equal(actual.count, actual.status === 0 ? 1 : 0, 'result count');
      if (actual.status === 0) assert.equal(actual.result, result, 'result bits');
      else assert.equal(actual.field || '-', field, 'detail field');
    } catch (error) {
      differences.push(`${type} ${name} ${row}: ${error.message}`);
    }
  }
  const total = counts.f64 + counts.f32;
  assert.equal(total, end, 'END count');
  assert.equal(total, 4822, 'fixture count');
  assert.deepEqual(counts, { f64: 2412, f32: 2410 }, 'precision counts');
  assert.equal(m.functionNames.length, 78, 'function count');
  // These 13 are replayed against tests/data/ in place by wasm/tests/missing.mjs, not through fixture_results.
  const inPlace = new Set(['di_felice_wall_factor', 'dimensionless_diameter', 'dimensionless_velocity', 'ferguson_church_dimensionless_velocity', 'francis_wall_factor', 'haberman_sayre_wall_factor', 'hadamard_rybczynski_drag_coefficient', 'hadamard_rybczynski_factor', 'hadamard_rybczynski_terminal_velocity', 'holzer_sommerfeld_drag_coefficient', 'munroe_wall_factor', 'stokes_number', 'tran_cong_drag_coefficient']);
  for (const name of m.functionNames) assert.ok(seen.has(name) || inPlace.has(name), `no fixture for ${name}`);
  if (differences.length) {
    console.error(differences.slice(0, 20).join('\n'));
    throw new Error(`${differences.length} fixture differences`);
  }
  // Given named members in both precisions, when called, then they equal both lower layers.
  let checks = 0;
  const cases = [
    ['stokesDragCoefficient', 'stokes_drag_coefficient', [0.5]],
    ['archimedesNumber', 'archimedes_number', [1e-4, 2650, 1000, 1e-3, 9.81]],
    ['ergunPressureGradient', 'ergun_pressure_gradient', [1e-3, 0.4, 0.01, 1000, 1e-3]],
    ['dragCoefficient', 'drag_coefficient', [LAW.GANSER, 0.7, 10]],
    ['settlingVelocity', 'settling_velocity', [LAW.SCHILLER_NAUMANN, NaN, 1e-4, 2650, 1000, 1e-3, 9.81]],
    ['terminalVelocity', 'terminal_velocity', [LAW.SCHILLER_NAUMANN, NaN, 1e-4, 2650, 1000, 1e-3, 9.81, 1000]],
  ];
  for (const type of ['f64', 'f32']) {
    for (const [member, name, args] of cases) {
      const value = m[type][member](...args);
      assert.equal(bits(value), bits(m[type].call(name, args)), `${type} ${member} versus call`);
      const actual = raw(type, name, args);
      assert.equal(actual.status, 0);
      assert.equal(actual.count, 1);
      assert.equal(bits(value), actual.result, `${type} ${member} versus exports`);
      checks += 2;
    }
  }
  assert.equal(m.f64.stokesDragCoefficient(0.5), 48);
  assert.throws(() => m.f64.stokesDragCoefficient(2), error => error instanceof FluidParticlesError && error.status === 258 && error.field === 're');
  // Given reachable native failures, when followed by success, then category and full details survive.
  for (const type of ['f64', 'f32']) {
    for (const [input, kind, field, reason] of [
      [-1, STATUS.INVALID_INPUT, 're', 'must be at least 0'],
      [2, STATUS.OUT_OF_RANGE, 're', 'above the upper end of the stated range of the correlation'],
      [type === 'f32' ? 1e-40 : 1e-310, STATUS.NO_VALUE, '', 'the result is not a finite value of the type'],
    ]) {
      assert.throws(() => m[type].stokesDragCoefficient(input), error => {
        assert.ok(error instanceof FluidParticlesError);
        assert.deepEqual([error.kind, error.field, error.reason], [kind, field, reason]);
        assert.equal(error.status, kind === STATUS.NO_VALUE ? kind : kind + 256);
        return true;
      });
      assert.equal(m[type].stokesDragCoefficient(0.5), 48);
      assert.equal(raw(type, 'stokes_drag_coefficient', [0.5]).status, STATUS.OK);
    }
  }
  // Non-convergence, null-pointer and panic are not reachable from the JS law-only calls.
  // Their public exception representation is still checked separately from live core calls.
  for (const [code, kind] of Object.entries(STATUS)) {
    const error = new FluidParticlesError(kind, code.toLowerCase(), 'probe', 'detail');
    assert.deepEqual([error.status, error.kind, error.field, error.reason], [kind, kind & 255, 'probe', 'detail']);
  }
  await assert.rejects(load(new Uint8Array([0])), WebAssembly.CompileError);
  const cargo = await readFile(new URL('../../Cargo.toml', import.meta.url), 'utf8');
  assert.equal(m.version, cargo.match(/^version\s*=\s*"([^"]+)"/m)[1]);
  checks += 3;
  // Given fresh independent O points, when each present wasm function runs, then the result is within scale*k*eps.
  const fresh = (await readFile(new URL('../../tests/sverif/generated/fresh_points.tsv', import.meta.url), 'utf8')).split('\n').slice(2).filter(Boolean);
  const eps = { f64: Number.EPSILON, f32: 2 ** -23 };
  const lawFirst = new Set(['drag_coefficient', 'settling_velocity', 'terminal_velocity', 'terminal_reynolds_number']);
  const independent = { f64: new Set(), f32: new Set() };
  let freshRows = 0;
  for (const line of fresh) {
    const c = line.split('\t');
    const [type, name] = c;
    assert.ok(Object.hasOwn(eps, type), `fresh precision ${type}`);
    if (!m.functionNames.includes(name)) continue;
    let args = c.slice(2, 8).filter(v => v !== '-').map(Number);
    if (lawFirst.has(name)) args = [LAW.STOKES, NaN, ...args];
    if (name === 'terminal_velocity' || name === 'terminal_reynolds_number') args.push(1);
    let value; try { value = m[type].call(name, args); } catch (e) { throw new Error(`${name} ${args.length}: ${e.message}`); }
    const bound = Number(c[9]) * Number(c[10]) * eps[type];
    assert.ok(Math.abs(value - Number(c[8])) <= bound, `independent ${type} ${name}: ${value} vs ${c[8]} bound ${bound}`);
    independent[type].add(name);
    freshRows++;
  }
  // Given the X34 mpmath oracle rows, when each scalar wasm function runs, then it is within the Rust test tolerance.
  const x34 = {
    re_pl: 'power_law_particle_reynolds_number', cd_amu: 'power_law_drag_coefficient_amu',
    cd_kmy: 'power_law_drag_coefficient_kmy', vt_amu: 'power_law_terminal_velocity_amu',
    vt_kmy: 'power_law_terminal_velocity_kmy', yield: 'gravity_yield_number', eotvos: 'eotvos_number',
    morton: 'morton_number', mendelson: 'mendelson_bubble_velocity', davies_taylor: 'davies_taylor_bubble_velocity',
    tom_clean: 'bubble_drag_coefficient_tomiyama_clean', tom_dirty: 'bubble_drag_coefficient_tomiyama_contaminated',
    ishii_zuber: 'distorted_drag_coefficient_ishii_zuber', grace: 'grace_terminal_velocity',
    jeschar: 'random_bed_voidage_jeschar', dixon: 'random_bed_voidage_dixon',
  };
  const tolerance = { f64: 1e-13, f32: 3e-5 };
  const oracle = (await readFile(new URL('../../tests/data/x34.tsv', import.meta.url), 'utf8')).split('\n').filter(l => l && !l.startsWith('#'));
  for (const line of oracle) {
    const [short, list, want] = line.split('\t');
    const name = x34[short];
    if (!name) continue;
    for (const type of ['f64', 'f32']) {
      const value = m[type].call(name, list.split(',').map(Number));
      const expected = Number(want);
      assert.ok(Math.abs(value - expected) <= tolerance[type] * Math.max(Math.abs(expected), 1e-300) + 1e-300, `x34 ${type} ${name}: ${value} vs ${want}`);
      independent[type].add(name);
      freshRows++;
    }
  }
  for (const type of ['f64', 'f32']) {
    for (const name of m.functionNames) assert.ok(independent[type].has(name), `no independent ${type} point for ${name}`);
  }
  console.log(`wasm replay: ${total} fixture rows with equal bits (f64 ${counts.f64}, f32 ${counts.f32}), ${checks} wrapper checks, ${freshRows} independent oracle rows`);
} catch (error) {
  console.error(`wasm replay: ${error.message}`);
  process.exitCode = 1;
}
