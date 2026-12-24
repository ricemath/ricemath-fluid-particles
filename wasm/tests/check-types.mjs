import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import * as wrapper from '../js/fluid-particles.js';

// Given the declarations and a module, when compared, then all exported names agree.
try {
  const js = await readFile(new URL('../js/fluid-particles.js', import.meta.url), 'utf8');
  const ts = await readFile(new URL('../js/fluid-particles.d.ts', import.meta.url), 'utf8');
  assert.doesNotMatch(js, /^export\s+(?:\{|default\b)/m, 'unsupported export syntax');
  const values = [...js.matchAll(/^export\s+(?:async\s+)?(?:function|const|let|class)\s+([A-Za-z_$][\w$]*)/gm)].map(x => x[1]);
  const declarations = [...ts.matchAll(/^export\s+(?:declare\s+)?(function|const|let|class|interface|type)\s+([A-Za-z_$][\w$]*)/gm)];
  const equalNames = (a, b, context) => assert.deepEqual([...a].sort(), [...b].sort(), context);
  equalNames(values, Object.keys(wrapper), 'JavaScript value exports');
  equalNames(values, declarations.filter(x => !['interface', 'type'].includes(x[1])).map(x => x[2]), 'declaration value exports');
  const m = await wrapper.load(await readFile(process.argv[2]));
  function members(name) {
    const body = ts.match(new RegExp(`^export interface ${name} \\{([^}]+)\\}`, 'm'));
    assert.ok(body, `missing interface ${name}`);
    return [...new Set([...body[1].matchAll(/^\s+([A-Za-z_$][\w$]*)\s*[:(]/gm)].map(x => x[1]))];
  }
  // propagate is a non-enumerable member, so the numbered function list stays unchanged.
  assert.equal(Object.keys(m.f64).includes('propagate'), false, 'propagate is not enumerable');
  assert.equal(typeof m.f64.propagate, 'function', 'propagate exists');
  const functions = members('Functions').filter(name => name !== 'propagate');
  equalNames(functions, Object.keys(m.f64), 'Functions versus f64');
  equalNames(functions, Object.keys(m.f32), 'Functions versus f32');
  equalNames(members('FluidParticles'), Object.keys(m), 'FluidParticles members');
  const pkg = JSON.parse(await readFile(new URL('../js/package.json', import.meta.url), 'utf8'));
  assert.equal(Object.hasOwn(pkg, 'private'), false, 'package is publishable');
  assert.ok(pkg.files.includes(wrapper.WASM_FILE), 'package files hold the packaged module');
  assert.equal(pkg.name, '@ricemath/fluid-particles', 'package name');
  assert.equal(pkg.type, 'module', 'package type');
  assert.equal(Object.hasOwn(pkg, 'dependencies'), false, 'package has no dependencies');
  console.log(`types check: ${values.length} exports, ${declarations.length} declarations, ${functions.length} members match`);
} catch (error) {
  console.error(`types check: ${error.message}`);
  process.exitCode = 1;
}
