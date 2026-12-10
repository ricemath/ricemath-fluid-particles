// node --test wasm/tests/readme.mjs, after the WebAssembly build step of tools/gate.sh.
// Runs the first "## Example (Node)" code block of wasm/js/README.md on a copy of wasm/js in a
// folder under target/ (with the built module as fluid-particles.wasm), compares its output with
// the expected output in the comments, checks the section order, the links and the old name.
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { copyFile, mkdir, mkdtemp, readFile, rm, writeFile } from 'node:fs/promises';
import { existsSync } from 'node:fs';
import { join } from 'node:path';
import { after, test } from 'node:test';
import { fileURLToPath } from 'node:url';

const root = fileURLToPath(new URL('../../', import.meta.url));
const jsDir = join(root, 'wasm', 'js');
const readme = await readFile(join(jsDir, 'README.md'), 'utf8');
const OLD_NAME = 'ricemath-fluid-particles-rust';
const SECTIONS = ['# @ricemath/fluid-particles', '## Install', '## Example (Node)', '## Example (browser)',
  '## Functions', '## Errors', '## Numbers and accuracy', '## Documentation', '## Licence'];

/** @param {string} text @returns {string[]} the heading lines outside code blocks */
function headings(text) {
  let fenced = false;
  const out = [];
  for (const line of text.split('\n')) {
    if (line.startsWith('```')) fenced = !fenced;
    else if (!fenced && /^#{1,6} /.test(line)) out.push(line);
  }
  return out;
}

/** @param {string} text @returns {string[]} problems with links and the old name, one per line */
function linkProblems(text) {
  const problems = [];
  text.split('\n').forEach((line, i) => {
    if (line.includes(OLD_NAME)) problems.push(`line ${i + 1} names ${OLD_NAME}: ${line}`);
    for (const m of line.matchAll(/\]\(([^)]*)\)|<(\w+:[^>]*)>|(?<![\w/])(\w+:\/\/\S+)/g)) {
      const url = m[1] ?? m[2] ?? m[3];
      if (!url.startsWith('https://')) problems.push(`line ${i + 1} has a link that does not start with https://: ${url}`);
    }
  });
  return problems;
}

/** @param {string} text @returns {string} the first Node example code block */
function nodeExample(text) {
  const start = text.indexOf('## Example (Node)');
  assert.ok(start >= 0, 'section "## Example (Node)" exists');
  const m = /```js\n([\s\S]*?)\n```/.exec(text.slice(start));
  assert.ok(m, 'the Node example has a js code block');
  return m[1];
}

/** @param {string} code @returns {string[]} the expected output lines, from the comments of console.log lines */
function expectedOutput(code) {
  return code.split('\n').flatMap(line => {
    const m = /console\.log\(.*\);\s*\/\/ (.+)$/.exec(line);
    return m ? [m[1].trim()] : [];
  });
}

let tmp = '';
after(async () => { if (tmp) await rm(tmp, { recursive: true }); });

test('the first Node example runs on the built package and prints the expected output', async () => {
  const wasm = [process.env.FLUID_PARTICLES_WASM, join(root, 'target', 'wasm', 'ricemath_fluid_particles_wasm.wasm')]
    .find(p => p && existsSync(p));
  assert.ok(wasm, 'built module: run the WebAssembly build step of tools/gate.sh');
  await mkdir(join(root, 'target'), { recursive: true });
  tmp = await mkdtemp(join(root, 'target', 'readme-test-'));
  await copyFile(join(jsDir, 'fluid-particles.js'), join(tmp, 'fluid-particles.js'));
  await copyFile(wasm, join(tmp, 'fluid-particles.wasm'));
  await writeFile(join(tmp, 'package.json'), '{"type":"module"}\n');
  const code = nodeExample(readme);
  assert.ok(code.includes("from '@ricemath/fluid-particles'"), 'the example imports the package by name');
  await writeFile(join(tmp, 'example.mjs'), code.replace("'@ricemath/fluid-particles'", "'./fluid-particles.js'"));
  const actual = execFileSync('node', [join(tmp, 'example.mjs')], { encoding: 'utf8' }).trim().split('\n');
  const expected = expectedOutput(code);
  assert.ok(expected.length >= 2, 'the example gives expected output in comments');
  assert.deepEqual(actual, expected);
});

test('the sections are in the order of the row', () => {
  const found = headings(readme);
  assert.deepEqual(found, SECTIONS);
});

test('every link starts with https:// and no line names the old repository', () => {
  assert.deepEqual(linkProblems(readme), []);
  assert.ok(readme.includes('https://github.com/ricemath/ricemath-fluid-particles/blob/HEAD/docs/wasm.md'));
});

test('a line that names the old repository is found and named', () => {
  const problems = linkProblems(`${readme}\nSee https://example.com/${OLD_NAME}\n`);
  assert.equal(problems.length, 1);
  assert.match(problems[0], new RegExp(`^line ${readme.split('\n').length + 1} names ${OLD_NAME}`));
});

test('a link without https:// is found', () => {
  assert.equal(linkProblems('[x](docs/wasm.md)').length, 1);
  assert.equal(linkProblems('[x](http://example.com)').length, 1);
  assert.equal(linkProblems('[x](https://example.com)').length, 0);
});
