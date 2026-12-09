// node --test wasm/tests/package.mjs, after wasm/build-npm.sh.
// Packs wasm/js with npm pack, installs the tarball offline into a temporary folder under target/,
// imports @ricemath/fluid-particles from there and checks load() and load(bytes) against the
// recorded fixture results (FLUID_PARTICLES_RESULTS, else target/wasm/fixture_results.tsv or
// target/fixture_results.tsv, else generated with the fixture_results example).
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { existsSync } from 'node:fs';
import { mkdir, mkdtemp, readFile, rm, writeFile } from 'node:fs/promises';
import { createRequire } from 'node:module';
import { join } from 'node:path';
import { after, before, test } from 'node:test';
import { fileURLToPath, pathToFileURL } from 'node:url';

const root = fileURLToPath(new URL('../../', import.meta.url));
const jsDir = join(root, 'wasm', 'js');
const manifest = JSON.parse(await readFile(join(jsDir, 'package.json'), 'utf8'));
const cargoToml = await readFile(join(root, 'Cargo.toml'), 'utf8');
const cargoVersion = cargoToml.match(/^version\s*=\s*"([^"]+)"/m)[1];
const cargoRepository = cargoToml.match(/^repository\s*=\s*"([^"]+)"/m)[1];
const scratch = new DataView(new ArrayBuffer(8));
/** @param {string} hex */
function number(hex) { scratch.setBigUint64(0, BigInt(`0x${hex}`), true); return scratch.getFloat64(0, true); }
/** @param {number} value */
function bits(value) { scratch.setFloat64(0, value, true); return scratch.getBigUint64(0, true).toString(16).padStart(16, '0'); }

let tmp = '';
let packed = /** @type {{ filename: string, files: { path: string }[] }} */ ({});
let installedDir = '';

before(async () => {
  await mkdir(join(root, 'target'), { recursive: true });
  tmp = await mkdtemp(join(root, 'target', 'npm-package-test-'));
});
after(async () => { if (tmp) await rm(tmp, { recursive: true }); });

test('build-npm.sh output is in wasm/js', () => {
  for (const f of ['fluid-particles.wasm', 'LICENSE-MIT', 'LICENSE-APACHE', 'NOTICE']) {
    assert.ok(existsSync(join(jsDir, f)), `wasm/js/${f} missing: run wasm/build-npm.sh`);
  }
});

test('package.json is publishable and matches Cargo.toml', () => {
  assert.equal(Object.hasOwn(manifest, 'private'), false);
  assert.equal(manifest.name, '@ricemath/fluid-particles');
  assert.equal(manifest.version, cargoVersion);
  for (const f of ['fluid-particles.js', 'fluid-particles.d.ts', 'fluid-particles.wasm', 'README.md', 'LICENSE-MIT', 'LICENSE-APACHE', 'NOTICE']) {
    assert.ok(manifest.files.includes(f), `files lists ${f}`);
  }
  assert.deepEqual(manifest.publishConfig, { access: 'public' });
  assert.equal(manifest.repository.directory, 'wasm/js');
});

test('package.json repository, homepage and bugs name the Cargo.toml repository', () => {
  const repo = cargoRepository;
  assert.equal(manifest.repository.url, `git+${repo}.git`, `field repository.url must be "git+" + Cargo.toml repository + ".git"`);
  assert.ok(manifest.homepage.startsWith(repo), `field homepage must start with Cargo.toml repository ${repo}`);
  assert.ok(manifest.bugs.url.startsWith(repo), `field bugs.url must start with Cargo.toml repository ${repo}`);
  assert.equal(manifest.version, cargoVersion, 'field version must equal the Cargo.toml version');
});

test('npm pack lists the .wasm file and nothing outside "files"', () => {
  const out = execFileSync('npm', ['pack', '--json', '--pack-destination', tmp], { cwd: jsDir, encoding: 'utf8' });
  [packed] = JSON.parse(out);
  const paths = packed.files.map(f => f.path).sort();
  assert.ok(paths.includes('fluid-particles.wasm'), 'tarball holds fluid-particles.wasm');
  const allowed = new Set([...manifest.files, 'package.json']);
  for (const p of paths) assert.ok(allowed.has(p), `unexpected file in tarball: ${p}`);
  assert.deepEqual(paths, [...allowed].sort());
  console.log(`npm pack ${packed.filename}: ${paths.join(', ')}`);
});

test('no file of the packed tarball names ricemath-fluid-particles-rust', () => {
  assert.ok(packed.filename, 'npm pack ran');
  const tarball = join(tmp, packed.filename);
  for (const f of packed.files) {
    const text = execFileSync('tar', ['-xzOf', tarball, `package/${f.path}`], { encoding: 'utf8', maxBuffer: 1 << 26 });
    assert.ok(!text.includes('ricemath-fluid-particles-rust'), `file ${f.path} of the tarball names ricemath-fluid-particles-rust`);
  }
});

test('installed package: load() with no argument and load(bytes) agree with the fixture results', async () => {
  assert.ok(packed.filename, 'npm pack ran');
  const app = join(tmp, 'app');
  await mkdir(app);
  await writeFile(join(app, 'package.json'), '{"name":"probe","private":true}\n');
  execFileSync('npm', ['install', '--offline', '--no-audit', '--no-fund', '--no-package-lock', join(tmp, packed.filename)],
    { cwd: app, stdio: 'pipe' });
  const entry = createRequire(join(app, 'probe.js')).resolve('@ricemath/fluid-particles');
  installedDir = join(app, 'node_modules', '@ricemath', 'fluid-particles');
  assert.ok(entry.startsWith(installedDir), `resolved from the install: ${entry}`);
  const pkg = await import(pathToFileURL(entry).href);

  let results = [process.env.FLUID_PARTICLES_RESULTS, join(root, 'target', 'wasm', 'fixture_results.tsv'),
    join(root, 'target', 'fixture_results.tsv')].find(p => p && existsSync(p));
  if (!results) {
    results = join(tmp, 'fixture_results.tsv');
    const tsv = execFileSync('cargo', ['run', '--offline', '--locked', '--quiet', '-p', 'ricemath-fluid-particles-wasm', '--example', 'fixture_results'],
      { cwd: root, encoding: 'utf8', maxBuffer: 1 << 28 });
    await writeFile(results, tsv);
  }
  const row = (await readFile(results, 'utf8')).split('\n')
    .map(line => line.split('\t'))
    .find(c => c[0] === 'R' && c[1] === 'f64' && c[5] === '0');
  assert.ok(row, 'a successful f64 fixture row');
  const [, , name, , encoded, , result] = row;
  const args = encoded.split(',').map(number);

  const m = await pkg.load();
  assert.equal(m.version, cargoVersion);
  assert.equal(bits(m.f64.call(name, args)), result, `load() ${name}`);

  const viaBytes = await pkg.load(await readFile(join(installedDir, 'fluid-particles.wasm')));
  assert.equal(bits(viaBytes.f64.call(name, args)), result, `load(bytes) ${name}`);
  assert.equal(m.f64.stokesDragCoefficient(0.5), viaBytes.f64.stokesDragCoefficient(0.5));
});
