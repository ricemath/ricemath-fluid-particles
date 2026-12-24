import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import {
  copyFileSync,
  existsSync,
  mkdirSync,
  mkdtempSync,
  readFileSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { test } from "node:test";

const root = resolve("excel");
function run(directory: string, ...args: string[]): ReturnType<typeof spawnSync> {
  return spawnSync(process.execPath, [join(directory, "tools/addin.mjs"), ...args], {
    encoding: "utf8",
    timeout: 10000,
  });
}
function sandbox(): string {
  const directory = mkdtempSync(join(tmpdir(), "excel-addin-"));
  for (const folder of ["src", "tools", "generated"]) mkdirSync(join(directory, folder));
  for (const file of [
    "tools/addin.mjs",
    "src/functions.ts",
    "src/register.ts",
    "src/functions.html",
    "manifest.xml",
    "package.json",
  ]) {
    copyFileSync(join(root, file), join(directory, file));
  }
  assert.equal(run(directory, "functions-json").status, 0);
  return directory;
}
await test("Given the JSDoc, when checked, then metadata and registration match every custom function", (): void => {
  assert.equal(run(root, "functions-json", "--check").status, 0);
  const metadata = JSON.parse(readFileSync(join(root, "generated/functions.json"), "utf8")) as {
    functions: { id: string }[];
  };
  const registration =
    readFileSync(join(root, "src/register.ts"), "utf8") +
    readFileSync(join(root, "src/functions_u.ts"), "utf8");
  const ids = [...registration.matchAll(/^\s+([A-Z][A-Z_0-9]*):\s+(?:functions\.)?\w+,?$/gm)].map(
    (m) => m[1],
  );
  assert.deepEqual(ids.sort(), metadata.functions.map((fn) => fn.id).sort());
  const source =
    readFileSync(join(root, "src/functions.ts"), "utf8") +
    readFileSync(join(root, "src/functions_u.ts"), "utf8");
  const declared = [...source.matchAll(/@customfunction\s+(\w+)/g)].map((m) => m[1]);
  assert.deepEqual(metadata.functions.map((fn) => fn.id).sort(), declared.sort());
});
await test("Given changed parameter text, when checked, then it names the function and differing line", (): void => {
  const directory = sandbox();
  const path = join(directory, "src/functions.ts");
  const source = readFileSync(path, "utf8");
  writeFileSync(path, source.replace("@param re Particle", "@param re Changed particle"));
  const result = run(directory, "functions-json", "--check");
  assert.equal(result.status, 1);
  assert.match(String(result.stderr), /STOKES_DRAG_COEFFICIENT.*line/);
  assert.equal(run(directory, "functions-json").status, 0);
  writeFileSync(path, source.replace(/@param re[^\n]+/, "@param re"));
  assert.match(String(run(directory, "functions-json").stderr), /stokes_drag_coefficient/);
  writeFileSync(
    path,
    source.replace("Drag coefficient of a sphere in creeping flow using Stokes' law.", ""),
  );
  assert.match(String(run(directory, "functions-json").stderr), /stokes_drag_coefficient/);
});
await test("Given a manifest, when validated, then wrong namespace, missing resources and malformed XML fail", (): void => {
  assert.equal(run(root, "check-manifest").status, 0);
  const directory = sandbox();
  const path = join(directory, "manifest.xml");
  const source = readFileSync(path, "utf8");
  for (const [from, to] of [
    ["FLUIDPARTICLES", "WRONG"],
    ["functions.html", "missing.html"],
    ["</OfficeApp>", "</Broken>"],
    ["0.1.2.0", "0.2.0.0"],
  ] as const) {
    writeFileSync(path, source.replace(from, to));
    assert.equal(run(directory, "check-manifest").status, 1);
  }
});
await test("Given tsc, when built, then the page, metadata, manifest and relative wrapper are present", (): void => {
  const out = mkdtempSync(join(tmpdir(), "excel-dist-"));
  const result = run(root, "build", out);
  assert.equal(result.status, 0, String(result.stderr));
  for (const file of [
    "excel/src/functions.js",
    "excel/src/engine.js",
    "excel/src/register.js",
    "excel/src/functions.html",
    "excel/generated/functions.json",
    "wasm/js/fluid-particles.js",
    "manifest.xml",
  ]) {
    assert.ok(readFileSync(join(out, file)).length, file);
  }
  if (existsSync("target/wasm/ricemath_fluid_particles_wasm.wasm"))
    assert.deepEqual(
      readFileSync(join(out, "excel/src/ricemath_fluid_particles_wasm.wasm")),
      readFileSync("target/wasm/ricemath_fluid_particles_wasm.wasm"),
    );
  else assert.match(String(result.stdout), /SKIPPED: wasm module is not built/);
});
