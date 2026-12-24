import {
  copyFileSync,
  existsSync,
  mkdirSync,
  readFileSync,
  readdirSync,
  writeFileSync,
} from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { spawnSync } from "node:child_process";

const root = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const read = (path) => readFileSync(join(root, path), "utf8");
const fail = (message) => {
  throw new Error(message);
};
const assets = {
  "excel/src/functions.html": "src/functions.html",
  "excel/src/register.js": "src/register.ts",
  "excel/generated/functions.json": "generated/functions.json",
};
function metadata() {
  const functions = [];
  for (const file of readdirSync(join(root, "src"))
    .filter((f) => f.endsWith(".ts"))
    .sort()) {
    const source = read(`src/${file}`);
    for (const match of source.matchAll(
      /\/\*\*([\s\S]*?)\*\/\s*export function (\w+)\(([\s\S]*?)\):\s*([^\{]+)\{/g,
    )) {
      const [, block, name, signature, result] = match;
      const text = block.replace(/^\s*\* ?/gm, "").trim();
      const id = /@customfunction\s+(\w+)/.exec(text)?.[1];
      if (!id) continue;
      const description = text.split("@")[0].trim().replace(/\s+/g, " ");
      if (!description) fail(`${name}: missing description`);
      const type = (value) => {
        if (value.trim() === "Row") return { type: "any", dimensionality: "matrix" };
        const base = value.trim().replace(/\[\]/g, "");
        if (!["number", "string", "boolean"].includes(base))
          fail(`${name}: unsupported type ${value}`);
        return { type: base, dimensionality: value.includes("[][]") ? "matrix" : "scalar" };
      };
      const parameters = signature
        .split(",")
        .filter((p) => p.trim())
        .map((p) => {
          const [parameter, value] = p.trim().split(/:\s*/);
          const description = new RegExp(`@param\\s+${parameter}\\s+([^@]+)`)
            .exec(text)?.[1]
            .trim();
          if (!description) fail(`${name}: missing @param ${parameter} text`);
          return { name: parameter, description: description.replace(/\s+/g, " "), ...type(value) };
        });
      functions.push({ id, name: id, description, parameters, result: type(result) });
    }
  }
  if (new Set(functions.map((f) => f.id)).size !== functions.length)
    fail("Duplicate custom function id");
  return { functions };
}
function functionsJson(check) {
  const data = metadata();
  const expected = JSON.stringify(data, null, 2) + "\n";
  if (!check) {
    mkdirSync(join(root, "generated"), { recursive: true });
    writeFileSync(join(root, "generated/functions.json"), expected);
    return;
  }
  const actual = read("generated/functions.json").split("\n");
  const lines = expected.split("\n");
  const line = lines.findIndex((text, i) => text !== actual[i]);
  if (line < 0 && actual.length === lines.length) return;
  const index = line < 0 ? lines.length : line;
  const id =
    lines
      .slice(0, index + 1)
      .join("\n")
      .match(/"id": "([^"]+)"/g)
      ?.at(-1) ?? "functions.json";
  fail(`${id}: functions.json differs at line ${index + 1}`);
}
function checkManifest() {
  const xml = read("manifest.xml")
    .replace(/<!--[\s\S]*?-->/g, "")
    .replace(/^<\?xml[^?]*\?>\s*/, "");
  const stack = [];
  let roots = 0;
  const tokens = xml.match(/<[^>]*>|[^<]+/g) ?? [];
  if (tokens.join("") !== xml) fail("Malformed XML document");
  for (const token of tokens) {
    if (!token.startsWith("<")) {
      if (
        (!stack.length && token.trim()) ||
        /&(?!amp;|lt;|gt;|quot;|apos;|#\d+;|#x[\da-f]+;)/i.test(token)
      )
        fail("Malformed XML text");
      continue;
    }
    const tag = /^<(\/)?([\w:.-]+)((?:\s+[\w:.-]+\s*=\s*(?:"[^"<]*"|'[^'<]*'))*)\s*(\/?)>$/.exec(
      token,
    );
    if (!tag) fail("Malformed XML tag");
    if (tag[1]) {
      if (tag[3].trim() || tag[4] || stack.pop() !== tag[2]) fail("Mismatched XML tag");
    } else {
      const attributes = [...tag[3].matchAll(/([\w:.-]+)\s*=/g)].map((m) => m[1]);
      if (new Set(attributes).size !== attributes.length) fail("Duplicate XML attribute");
      if (!stack.length) roots++;
      if (!tag[4]) stack.push(tag[2]);
    }
  }
  if (stack.length || roots !== 1 || !xml.trim().endsWith(">")) fail("Malformed XML document");
  if (!/<Id>[\da-f]{8}(?:-[\da-f]{4}){3}-[\da-f]{12}<\/Id>/i.test(xml))
    fail("Manifest Id must be a GUID");
  if (!/<bt:String id="Namespace" DefaultValue="FLUIDPARTICLES"\s*\/>/.test(xml))
    fail("Namespace must be FLUIDPARTICLES");
  const version = JSON.parse(read("package.json")).version + ".0";
  if (!xml.includes(`<Version>${version}</Version>`)) fail(`Manifest Version must be ${version}`);
  const urls = [...xml.matchAll(/(?:DefaultValue|Default|SourceLocation)="(https?:[^\"]+)"/g)].map(
    (m) => m[1],
  );
  for (const url of urls) {
    const path = new URL(url);
    const source = assets[path.pathname.slice(1)];
    if (path.origin !== "https://localhost:3000" || !source || !existsSync(join(root, source)))
      fail(`Missing build resource: ${url}`);
  }
  const ids = new Set([...xml.matchAll(/\bid="([^"]+)"/g)].map((m) => m[1]));
  for (const [, id] of xml.matchAll(/\bresid="([^"]+)"/g))
    if (!ids.has(id)) fail(`Missing manifest resource: ${id}`);
  if (!urls.length) fail("Manifest has no resources");
}
function build(output) {
  if (!output) fail("build requires an output directory");
  functionsJson(true);
  checkManifest();
  const out = resolve(output);
  const result = spawnSync(
    "tsc",
    ["-p", join(root, "tsconfig.json"), "--rootDir", resolve(root, ".."), "--outDir", out],
    { stdio: "inherit" },
  );
  if (result.error || result.status !== 0) fail("TypeScript build failed");
  const copy = (source, destination) => {
    const target = join(out, destination);
    mkdirSync(dirname(target), { recursive: true });
    copyFileSync(source, target);
  };
  for (const [destination, source] of Object.entries(assets)) {
    if (!destination.endsWith(".js")) copy(join(root, source), destination);
    if (!existsSync(join(out, destination))) fail(`Missing build file: ${destination}`);
  }
  copy(join(root, "manifest.xml"), "manifest.xml");
  copy(resolve(root, "../wasm/js/fluid-particles.js"), "wasm/js/fluid-particles.js");
  const wasm = resolve(root, "../target/wasm/ricemath_fluid_particles_wasm.wasm");
  if (existsSync(wasm)) copy(wasm, "excel/src/ricemath_fluid_particles_wasm.wasm");
  else console.log("SKIPPED: wasm module is not built; build the wasm target before sideloading");
}
try {
  const [command, argument, ...extra] = process.argv.slice(2);
  if (extra.length) fail("Unexpected arguments");
  if (command === "functions-json" && (!argument || argument === "--check"))
    functionsJson(argument === "--check");
  else if (command === "check-manifest" && !argument) checkManifest();
  else if (command === "build") build(argument);
  else fail("Usage: addin.mjs functions-json [--check] | check-manifest | build <out>");
} catch (error) {
  console.error(error.message);
  process.exitCode = 1;
}
