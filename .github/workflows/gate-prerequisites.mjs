import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { chmodSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { after, test } from "node:test";

const temporaryRoots = [];
after(() => {
  for (const root of temporaryRoots) rmSync(root, { recursive: true, force: true });
});

const gate = readFileSync(new URL("../../tools/gate.sh", import.meta.url), "utf8");
const tools = [
  "c++",
  "cargo",
  "cc",
  "clang-tidy",
  "cppcheck",
  "g++",
  "gcc",
  "go",
  "gofumpt",
  "goimports",
  "golangci-lint",
  "mh_lint",
  "mh_metric",
  "mh_style",
  "mkoctfile",
  "node",
  "octave",
  "perl",
  "perlcritic",
  "perltidy",
  "prove",
  "python3",
  "ruff",
  "rustup",
  "staticcheck",
  "tsc",
  "wine",
  "x86_64-w64-mingw32-gcc",
  "eslint",
  "prettier",
];
const targets = ["thumbv7em-none-eabihf", "wasm32-unknown-unknown", "x86_64-pc-windows-gnu"];

function runGate({
  missingTool,
  missingTarget,
  rustupFails,
  module,
  component,
  missingJsModule,
  validPrerequisites,
  workflow,
} = {}) {
  const root = mkdtempSync(join(tmpdir(), "gate-prerequisites-"));
  temporaryRoots.push(root);
  const bin = join(root, "bin");
  mkdirSync(bin);
  for (const name of ["@types/node", "typescript-eslint"]) {
    if (name !== missingJsModule)
      mkdirSync(join(root, "js-tools/node_modules", name), { recursive: true });
  }
  mkdirSync(join(root, "tools"));
  writeFileSync(join(root, "tools/gate.sh"), gate);
  if (workflow !== undefined) {
    const directory = join(root, ".github/workflows");
    mkdirSync(directory, { recursive: true });
    if (workflow !== null) writeFileSync(join(directory, "ci.yml"), workflow);
  }
  const stub = (name, body) => {
    const path = join(bin, name);
    writeFileSync(path, `#!/bin/bash\n${body}\n`);
    chmodSync(path, 0o755);
  };
  // dirname is shell plumbing, independent of the gate's required build tools.
  stub("dirname", 'printf "%s\\n" "${1%/*}"');
  for (const tool of tools) {
    if (tool !== missingTool) stub(tool, "exit 0");
  }
  if (missingTool !== "rustup") {
    stub(
      "rustup",
      rustupFails
        ? "exit 9"
        : `printf '%s\\n' ${targets.filter((target) => target !== missingTarget).join(" ")}`,
    );
  }
  if (missingTool !== "cargo") {
    stub(
      "cargo",
      component || validPrerequisites
        ? `
if [ "$2" = "--version" ]; then
  [ "$1" != "${component}" ]; exit $?
fi
echo 'unexpected cargo invocation' >&2
exit 73`
        : "echo 'unexpected cargo invocation' >&2\nexit 73",
    );
  }
  if (module) {
    const [tool, argument] = module;
    stub(tool, `[ "$*" != '${argument}' ]`);
  }
  return spawnSync("/bin/bash", [join(root, "tools/gate.sh")], {
    env: { HOME: root, PATH: bin, RICEMATH_JS_TOOLS: join(root, "js-tools") },
    encoding: "utf8",
    timeout: 5000,
  });
}

function rejects(result, message, beforeCargo = true) {
  assert.equal(result.error, undefined);
  assert.equal(result.status, 1, result.stderr);
  assert.ok(result.stderr.includes(`gate: ERROR: ${message}`), result.stderr);
  assert.doesNotMatch(result.stdout + result.stderr, /SKIPPED|GATE GREEN/);
  if (beforeCargo)
    assert.doesNotMatch(result.stdout + result.stderr, /unexpected cargo invocation/);
}

for (const tool of tools) {
  test(`missing tool ${tool} fails before cargo`, () => {
    rejects(runGate({ missingTool: tool }), `required tool ${tool} is not installed`);
  });
}
for (const target of targets) {
  test(`missing target ${target} fails before cargo`, () => {
    rejects(
      runGate({ missingTarget: target }),
      `required Rust target ${target} is not installed (rustup target add ${target})`,
    );
  });
}
test("rustup failure is reported before cargo", () => {
  rejects(runGate({ rustupFails: true }), "cannot list installed Rust targets");
});
for (const [tool, argument, message] of [
  ["perl", "-MFFI::Platypus -e1", "required Perl module FFI::Platypus is missing"],
  ["perl", "-MTest2::V0 -e1", "required Perl module Test2::V0 is missing"],
  ["python3", "-c import pytest", "required Python module pytest is missing"],
]) {
  test(message, () => rejects(runGate({ module: [tool, argument] }), message));
}
for (const [command, component] of [
  ["fmt", "rustfmt"],
  ["clippy", "clippy"],
]) {
  test(`missing ${component} fails`, () => {
    rejects(runGate({ component: command }), `required Rust component ${component} is missing`);
  });
}

for (const name of ["@types/node", "typescript-eslint"]) {
  test(`missing JavaScript module ${name} fails before cargo`, () => {
    rejects(runGate({ missingJsModule: name }), `required JavaScript module ${name} is missing`);
  });
}
test("available prerequisites reach the build checks", () => {
  const result = runGate({ validPrerequisites: true });
  assert.equal(result.status, 73, result.stderr);
  assert.match(result.stderr, /unexpected cargo invocation/);
  assert.doesNotMatch(result.stdout + result.stderr, /gate: ERROR:|SKIPPED|GATE GREEN/);
});

test("build steps have no missing-tool or missing-target skip paths", () => {
  assert.doesNotMatch(gate, /^(?:if |elif |\s*)have(?:_go)?[ (]|\bxll_ready\b/m);
  const builds = gate.slice(gate.indexOf('step "fixtures match'));
  assert.doesNotMatch(builds, /command -v|rustup target list/);
  for (const line of builds.split("\n").filter((line) => line.includes("SKIPPED:"))) {
    assert.match(line, /SKIPPED: (?:no C files|excel\/(?:manifest\.xml|tools\/addin\.mjs))/);
  }
});

for (const [name, content, status] of [
  ["unpinned action", "    - uses: actions/checkout@v4\n", 1],
  ["pinned action", `    - uses: actions/checkout@${"a".repeat(40)} # v4\n`, 73],
  ["nested action", `      uses: owner/repo/path@${"B".repeat(40)} # v1\n`, 73],
  ["missing tag", `    - uses: actions/checkout@${"a".repeat(40)}\n`, 1],
  ["short hash", `    - uses: actions/checkout@${"a".repeat(39)} # v4\n`, 1],
  ["non-hex hash", `    - uses: actions/checkout@${"g".repeat(40)} # v4\n`, 1],
  ["no workflows", null, 73],
  ["no workflow directory", undefined, 73],
]) {
  test(`workflow pins: ${name}`, () => {
    const result = runGate({ validPrerequisites: true, workflow: content });
    assert.equal(result.error, undefined);
    assert.equal(result.status, status, result.stderr);
    assert.match(result.stdout, /== workflow actions are pinned by full commit hash/);
    if (status === 1) {
      rejects(result, "workflow action is not pinned by full commit hash");
    } else {
      assert.match(result.stderr, /unexpected cargo invocation/);
      assert.doesNotMatch(result.stdout + result.stderr, /gate: ERROR:|SKIPPED|GATE GREEN/);
    }
  });
}
