import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import {
  chmodSync,
  mkdirSync,
  mkdtempSync,
  readFileSync,
  rmSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { after, test } from "node:test";

const temporaryRoots = [];
after(() => {
  for (const root of temporaryRoots)
    rmSync(root, { recursive: true, force: true });
});

const gate = readFileSync(
  new URL("../../tools/gate.sh", import.meta.url),
  "utf8",
);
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
  "qemu-aarch64",
  "aarch64-linux-gnu-gcc",
];
const targets = [
  "thumbv7em-none-eabihf",
  "wasm32-unknown-unknown",
  "x86_64-pc-windows-gnu",
  "aarch64-unknown-linux-gnu",
];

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

function runReleaseCheck({ citation, zenodo } = {}) {
  const marker = 'step "release files: CITATION.cff and .zenodo.json"';
  assert.ok(gate.includes(marker), "gate must validate release files");
  const start = gate.indexOf(marker);
  const end = gate.indexOf('\nstep "', start + marker.length);
  const root = mkdtempSync(join(tmpdir(), "gate-release-"));
  temporaryRoots.push(root);
  writeFileSync(
    join(root, "CITATION.cff"),
    citation ??
      readFileSync(new URL("../../CITATION.cff", import.meta.url), "utf8"),
  );
  writeFileSync(
    join(root, ".zenodo.json"),
    zenodo ??
      readFileSync(new URL("../../.zenodo.json", import.meta.url), "utf8"),
  );
  return spawnSync(
    "/bin/bash",
    ["-eu", "-c", `step() { :; }\n${gate.slice(start, end)}`],
    {
      cwd: root,
      encoding: "utf8",
      timeout: 5000,
    },
  );
}

test("release files: real metadata passes with empty owner fields", () => {
  const result = runReleaseCheck();
  assert.equal(result.error, undefined);
  assert.equal(result.status, 0, result.stderr);
});

for (const field of ["doi", "date-released", "orcid"]) {
  test(`release files: filled CFF ${field} fails`, () => {
    const citation = readFileSync(
      new URL("../../CITATION.cff", import.meta.url),
      "utf8",
    );
    const result = runReleaseCheck({
      citation: `${citation}${field}: "filled"\n`,
    });
    assert.equal(result.status, 1, result.stderr);
    assert.match(result.stderr, /release files:/);
  });
}

for (const field of ["doi", "publication_date", "orcid", "title", "license"]) {
  test(`release files: invalid Zenodo ${field} fails`, () => {
    const metadata = JSON.parse(
      readFileSync(new URL("../../.zenodo.json", import.meta.url), "utf8"),
    );
    if (field === "orcid")
      metadata.creators.push({ name: "Rice, Kevin J.", orcid: "filled" });
    else metadata[field] = "filled";
    const result = runReleaseCheck({ zenodo: JSON.stringify(metadata) });
    assert.equal(result.status, 1, result.stderr);
    assert.match(result.stderr, /release files:/);
  });
}

test("release files: malformed JSON fails", () => {
  const result = runReleaseCheck({ zenodo: "{" });
  assert.equal(result.status, 1, result.stderr);
});

test("release files: explicitly empty CFF owner fields pass", () => {
  const citation = readFileSync(
    new URL("../../CITATION.cff", import.meta.url),
    "utf8",
  );
  const result = runReleaseCheck({
    citation: `${citation}doi: ""\ndate-released: ""\n    orcid: ""\n`,
  });
  assert.equal(result.status, 0, result.stderr);
});

const repositoryRoot = new URL("../..", import.meta.url).pathname;

function runPackageCheck(transform = (list) => list, exitCode = 0) {
  const marker = 'step "crates.io package: file list and size"';
  assert.ok(gate.includes(marker), "gate must check the crates.io package");
  const start = gate.indexOf(marker);
  const end = gate.indexOf('\nstep "', start + marker.length);
  const real = spawnSync(
    "cargo",
    ["package", "--list", "--allow-dirty", "--offline"],
    { cwd: repositoryRoot, encoding: "utf8", timeout: 50000 },
  );
  assert.equal(real.status, 0, real.stderr);
  const root = mkdtempSync(join(tmpdir(), "gate-package-"));
  temporaryRoots.push(root);
  const bin = join(root, "bin");
  mkdirSync(bin);
  const list = join(root, "list.txt");
  writeFileSync(list, transform(real.stdout.split("\n")).join("\n"));
  writeFileSync(
    join(bin, "cargo"),
    `#!/bin/sh\ncat '${list}'\nexit ${exitCode}\n`,
  );
  chmodSync(join(bin, "cargo"), 0o755);
  return spawnSync(
    "/bin/bash",
    ["-eu", "-c", `step() { :; }\n${gate.slice(start, end)}`],
    {
      cwd: repositoryRoot,
      encoding: "utf8",
      env: { ...process.env, PATH: `${bin}:${process.env.PATH}` },
      timeout: 50000,
    },
  );
}

test("crates.io package: the list of this repository passes", () => {
  const result = runPackageCheck();
  assert.equal(result.status, 0, result.stderr);
  assert.match(result.stdout, /^crates\.io package: \d+ files, archive \d+ bytes$/m);
});

test("crates.io package: an extra path fails and is named", () => {
  const result = runPackageCheck((list) => [...list, "tools/gate.sh"]);
  assert.equal(result.status, 1, result.stderr);
  assert.match(result.stderr, /not allowed in the package: tools\/gate\.sh/);
});

test("crates.io package: a list without LICENSE-MIT fails", () => {
  const result = runPackageCheck((list) =>
    list.filter((line) => line !== "LICENSE-MIT"),
  );
  assert.equal(result.status, 1, result.stderr);
  assert.match(result.stderr, /missing from the package: LICENSE-MIT/);
});

test("crates.io package: a failing cargo fails", () => {
  const result = runPackageCheck((list) => list, 1);
  assert.equal(result.status, 1, result.stderr);
  assert.match(result.stderr, /cargo package --list failed/);
});

function checkReleaseWorkflow(workflow) {
  assert.match(workflow, /^name: release$/m);
  assert.match(workflow, /^on:\n  push:\n    tags: \["v\*"\]\n\n/m);
  assert.doesNotMatch(workflow, /pull_request|workflow_dispatch|branches:/);
  assert.match(workflow, /^permissions:\n  contents: read\n/m);
  assert.doesNotMatch(workflow, /id-token|crates-io-auth-action/);
  assert.equal((workflow.match(/secrets\./g) ?? []).length, 1);
  const publish = workflow
    .split(/^  (?=[a-z][a-z-]*:\s*$)/m)
    .find((job) => job.startsWith("publish-crate:"));
  assert.ok(publish, "publish-crate job is required");
  const check = workflow.slice(
    workflow.indexOf("\n  check:"),
    workflow.indexOf("\n  publish-crate:"),
  );
  assert.match(publish, /needs: check/);
  assert.match(publish, /environment: crates-io/);
  assert.match(publish, /^        id: exists$/m);
  assert.match(publish, /https:\/\/index\.crates\.io\/ri\/ce\/ricemath-fluid-particles/);
  assert.match(publish, /echo "found=true" >> "\$GITHUB_OUTPUT"/);
  assert.match(publish, /echo "found=false" >> "\$GITHUB_OUTPUT"/);
  const steps = publish.split(/^      - /m).slice(1);
  const publishSteps = steps.filter((step) =>
    /^        run: cargo publish --locked$/m.test(step),
  );
  assert.equal(publishSteps.length, 1);
  assert.match(
    publishSteps[0],
    /^if: steps\.exists\.outputs\.found == 'false'\n        run: cargo publish --locked\n        env:\n          CARGO_REGISTRY_TOKEN: \$\{\{ secrets\.CARGO_REGISTRY_TOKEN \}\}\n$/,
  );
  assert.match(check, /nice -n 10 tools\/gate\.sh/);
  assert.match(check, /test "\$\{GITHUB_REF_NAME\}" = "v\$\{v\}"/);
  assert.match(check, /cargo publish --dry-run --locked/);
  const uses = workflow.split("\n").filter((line) => line.includes("uses:"));
  assert.ok(uses.length >= 4);
  for (const line of uses)
    assert.match(line, /uses: [\w-]+\/[\w-]+@[a-f0-9]{40} # v\d/);
}

const releaseWorkflow = readFileSync(
  new URL("./release.yml", import.meta.url),
  "utf8",
);

test("release workflow: tag trigger, organization token, pinned actions", () => {
  checkReleaseWorkflow(releaseWorkflow);
});

for (const placement of ["job", "second step"]) {
  test(`release workflow: token at ${placement} level fails`, () => {
    // Given a valid workflow, when its secret moves out of publish, then reject it.
    checkReleaseWorkflow(releaseWorkflow);
    const tokenEnv =
      "        env:\n          CARGO_REGISTRY_TOKEN: ${{ secrets.CARGO_REGISTRY_TOKEN }}\n";
    assert.ok(releaseWorkflow.includes(tokenEnv));
    const withoutToken = releaseWorkflow.replace(tokenEnv, "");
    const misplaced =
      placement === "job"
        ? withoutToken.replace(
            "  publish-crate:\n",
            "  publish-crate:\n    env:\n      CARGO_REGISTRY_TOKEN: ${{ secrets.CARGO_REGISTRY_TOKEN }}\n",
          )
        : `${withoutToken}      - run: echo misplaced\n${tokenEnv}`;
    assert.throws(() => checkReleaseWorkflow(misplaced), assert.AssertionError);
  });
}

test("CI runs setup, prerequisite tests and gate on push and pull request", () => {
  const workflow = readFileSync(new URL("./ci.yml", import.meta.url), "utf8");
  assert.match(workflow, /^name: gate$/m);
  assert.match(workflow, /^on: \[push, pull_request\]$/m);
  assert.match(workflow, /permissions:\n  contents: read\n/);
  assert.match(workflow, /runs-on: ubuntu-24\.04/);
  assert.match(workflow, /run: bash \.github\/workflows\/gate-setup\.sh/);
  assert.match(
    workflow,
    /run: node --test \.github\/workflows\/gate-prerequisites\.mjs/,
  );
  assert.match(workflow, /run: nice -n 10 tools\/gate\.sh/);
  assert.doesNotMatch(workflow, /dtolnay\/rust-toolchain/);
  for (const line of workflow
    .split("\n")
    .filter((line) => line.includes("uses:"))) {
    assert.match(line, /uses: actions\/[\w-]+@[a-f0-9]{40} # v\d/);
  }
});

function rejects(result, message, beforeCargo = true) {
  assert.equal(result.error, undefined);
  assert.equal(result.status, 1, result.stderr);
  assert.ok(result.stderr.includes(`gate: ERROR: ${message}`), result.stderr);
  assert.doesNotMatch(result.stdout + result.stderr, /SKIPPED|GATE GREEN/);
  if (beforeCargo)
    assert.doesNotMatch(
      result.stdout + result.stderr,
      /unexpected cargo invocation/,
    );
}

for (const tool of tools) {
  test(`missing tool ${tool} fails before cargo`, () => {
    rejects(
      runGate({ missingTool: tool }),
      `required tool ${tool} is not installed`,
    );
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
  [
    "perl",
    "-MFFI::Platypus -e1",
    "required Perl module FFI::Platypus is missing",
  ],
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
    rejects(
      runGate({ component: command }),
      `required Rust component ${component} is missing`,
    );
  });
}

for (const name of ["@types/node", "typescript-eslint"]) {
  test(`missing JavaScript module ${name} fails before cargo`, () => {
    rejects(
      runGate({ missingJsModule: name }),
      `required JavaScript module ${name} is missing`,
    );
  });
}
test("available prerequisites reach the build checks", () => {
  const result = runGate({ validPrerequisites: true });
  assert.equal(result.status, 73, result.stderr);
  assert.match(result.stderr, /unexpected cargo invocation/);
  assert.doesNotMatch(
    result.stdout + result.stderr,
    /gate: ERROR:|SKIPPED|GATE GREEN/,
  );
});

test("build steps have no missing-tool or missing-target skip paths", () => {
  assert.doesNotMatch(
    gate,
    /^(?:if |elif |\s*)have(?:_go)?[ (]|\bxll_ready\b/m,
  );
  const builds = gate.slice(gate.indexOf('step "fixtures match'));
  assert.doesNotMatch(builds, /command -v|rustup target list/);
  for (const line of builds
    .split("\n")
    .filter((line) => line.includes("SKIPPED:"))) {
    assert.match(
      line,
      /SKIPPED: (?:no C files|excel\/(?:manifest\.xml|tools\/addin\.mjs))/,
    );
  }
});

for (const [name, content, status] of [
  ["unpinned action", "    - uses: actions/checkout@v4\n", 1],
  [
    "pinned action",
    `    - uses: actions/checkout@${"a".repeat(40)} # v4\n`,
    73,
  ],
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
    assert.match(
      result.stdout,
      /== workflow actions are pinned by full commit hash/,
    );
    if (status === 1) {
      rejects(result, "workflow action is not pinned by full commit hash");
    } else {
      assert.match(result.stderr, /unexpected cargo invocation/);
      assert.doesNotMatch(
        result.stdout + result.stderr,
        /gate: ERROR:|SKIPPED|GATE GREEN/,
      );
    }
  });
}

test("gate fails when a workflow names a retired macOS runner", () => {
  const body = gate.match(/^check_workflow_runners\(\) \{[\s\S]*?^\}$/m)?.[0];
  assert.ok(body, "gate.sh must define check_workflow_runners");
  const bad = mkdtempSync(join(tmpdir(), "runner-bad-"));
  const good = mkdtempSync(join(tmpdir(), "runner-good-"));
  temporaryRoots.push(bad, good);
  mkdirSync(join(bad, "wf"));
  mkdirSync(join(good, "wf"));
  writeFileSync(join(bad, "wf", "a.yml"), "runs-on: macos-14\n");
  writeFileSync(join(good, "wf", "a.yml"), "runs-on: macos-15\nx: macos-latest\n");
  const script = [
    'fail() { echo "gate: ERROR: $*" >&2; exit 1; }',
    body,
    'check_workflow_runners "$1"',
  ].join("\n");
  const run = (dir) =>
    spawnSync("bash", ["-c", script, "x", join(dir, "wf")], { encoding: "utf8" });
  assert.notEqual(run(bad).status, 0);
  assert.equal(run(good).status, 0);
});

const setup = readFileSync(
  new URL("./gate-setup.sh", import.meta.url),
  "utf8",
);
const setupLines = setup
  .split("\n")
  .filter((line) => !line.trimStart().startsWith("#"));
// Programs that the runner image ubuntu-24.04 or the workflow steps already give.
const imageTools = new Set([
  "c++",
  "cargo",
  "cc",
  "g++",
  "gcc",
  "go",
  "node",
  "perl",
  "prove",
  "python3",
  "rustup",
]);

// The name in the setup, when it differs from the name of the program.
const provider = {
  mh_lint: "miss_hit",
  mh_metric: "miss_hit",
  mh_style: "miss_hit",
  mkoctfile: "octave-dev",
  perlcritic: "libperl-critic-perl",
  tsc: "typescript",
  "x86_64-w64-mingw32-gcc": "gcc-mingw-w64-x86-64",
  "qemu-aarch64": "qemu-user",
  "aarch64-linux-gnu-gcc": "gcc-aarch64-linux-gnu",
};

for (const tool of [...tools, "maturin"].filter((n) => !imageTools.has(n))) {
  test(`setup installs ${tool}`, () => {
    const name = provider[tool] ?? tool;
    assert.ok(
      setupLines.some((line) => line.includes(name)),
      `gate-setup.sh does not install the tool ${tool}`,
    );
  });
}

test("setup pins the version of maturin, used by tools/python_wheel.sh", () => {
  const wheel = readFileSync(
    new URL("../../tools/python_wheel.sh", import.meta.url),
    "utf8",
  );
  assert.ok(wheel.includes("maturin build"));
  assert.match(setup, /maturin==\d+\.\d+\.\d+/);
});

test("setup fetches every Cargo.lock of the repository", () => {
  const listed = spawnSync(
    "git",
    ["ls-files", "--", "Cargo.lock", "*/Cargo.lock"],
    { cwd: new URL("../../", import.meta.url), encoding: "utf8" },
  );
  assert.equal(listed.status, 0, listed.stderr);
  const locks = listed.stdout.split("\n").filter(Boolean);
  assert.ok(locks.includes("python/pyo3/Cargo.lock"), "lock list incomplete");
  for (const lock of locks) {
    const manifest = lock.replace(/Cargo\.lock$/, "Cargo.toml");
    const want =
      manifest === "Cargo.toml"
        ? "nice -n 10 cargo fetch --locked"
        : `nice -n 10 cargo fetch --locked --manifest-path ${manifest}`;
    assert.ok(setupLines.includes(want), `gate-setup.sh does not fetch ${lock}`);
  }
});

// Given the Maven release workflow, when inspected, then only v tags can publish.
test("Maven workflow: pinned actions, native matrix, replay and protected publication", () => {
  const text = readFileSync(new URL("./maven.yml", import.meta.url), "utf8");
  const cRelease = readFileSync(new URL("./c-release.yml", import.meta.url), "utf8");
  const targets = (source) => [...source.matchAll(/- target: (\S+)\n\s+os: (\S+)/g)].map((m) => m.slice(1));
  const native = text.slice(text.indexOf("\n  native:"), text.indexOf("\n  package:"));
  const replay = text.slice(text.indexOf("\n  replay:"), text.indexOf("\n  publish:"));
  assert.deepEqual(targets(native), targets(cRelease));
  assert.deepEqual(targets(replay), targets(cRelease));
  assert.match(text, /^    tags: \["v\*"\]$/m);
  assert.match(text, /^  workflow_dispatch:$/m);
  for (const line of text.split("\n").filter((line) => /\buses:/.test(line))) {
    assert.match(line, /uses: [\w-]+\/[\w-]+@[a-f0-9]{40} # /);
    assert.doesNotMatch(line, /uses: ricemath\/|\.github\/workflows\//);
  }
  const publish = text.slice(text.indexOf("\n  publish:"));
  assert.match(publish, /needs: replay/);
  assert.match(publish, /if: github.event_name == 'push' && github.ref_type == 'tag' && startsWith\(github.ref, 'refs\/tags\/v'\)/);
  assert.match(publish, /environment: maven-central/);
  assert.match(publish, /already on Maven Central; nothing to publish/);
  assert.match(publish, /if error.code != 404:/);
  assert.match(publish, /ERROR: maven-central environment secret \$key is not set/);
  assert.match(publish, /-Pcentral/);
  assert.match(replay, /-u RICEMATH_FLUID_PARTICLES_LIB/);
  assert.match(replay, /com.ricemath.fluidparticles.ReplayTest/);
  assert.match(text, /mvn .* package/);
});

// Given Central responses, when the version probe runs, then only HTTP 404 permits publication.
for (const [status, tag, expected, exists] of [
  [200, true, 0, "true"],
  [404, true, 0, "false"],
  [401, true, 1, null],
  [500, true, 1, null],
  [404, false, 1, null],
]) {
  test(`Maven Central probe: status ${status}, matching tag ${tag}`, () => {
    const text = readFileSync(new URL("./maven.yml", import.meta.url), "utf8");
    const body = text.match(/python3 - <<'PYVERSION'\n([\s\S]*?)^          PYVERSION/m)[1]
      .split("\n").map((line) => line.slice(10)).join("\n");
    const root = mkdtempSync(join(tmpdir(), "maven-probe-"));
    temporaryRoots.push(root);
    const output = join(root, "output");
    const version = readFileSync(new URL("../../Cargo.toml", import.meta.url), "utf8")
      .match(/^version = "([^"]+)"/m)[1];
    const mock = `
import urllib.request
from urllib.error import HTTPError
class Response:
    status = 200
    def __enter__(self): return self
    def __exit__(self, *args): pass
def probe(url, timeout):
    assert timeout == 30
    assert url.endswith('/ricemath-fluid-particles-${version}.pom')
    if ${status} != 200:
        raise HTTPError(url, ${status}, 'test response', None, None)
    return Response()
urllib.request.urlopen = probe
`;
    const result = spawnSync("python3", ["-I", "-c", mock + body], {
      cwd: new URL("../../", import.meta.url),
      encoding: "utf8",
      timeout: 5000,
      env: { ...process.env, GITHUB_REF_NAME: tag ? `v${version}` : "vwrong", GITHUB_OUTPUT: output },
    });
    assert.equal(result.status, expected, result.stderr);
    if (exists !== null) assert.equal(readFileSync(output, "utf8"), `exists=${exists}\n`);
    if (status === 200) assert.match(result.stdout, /already on Maven Central/);
  });
}

// Given missing publish secrets, when validation runs, then it stops and names only the missing key.
test("Maven workflow: missing secrets fail clearly before publishing", () => {
  const text = readFileSync(new URL("./maven.yml", import.meta.url), "utf8");
  const body = text.match(/          for key in CENTRAL_USERNAME[\s\S]*?^          done/m)[0]
    .split("\n").map((line) => line.slice(10)).join("\n");
  const keys = ["CENTRAL_USERNAME", "CENTRAL_PASSWORD", "MAVEN_GPG_KEY", "MAVEN_GPG_PASSPHRASE"];
  for (const missing of [...keys, null]) {
    const env = { PATH: process.env.PATH };
    for (const key of keys) if (key !== missing) env[key] = "test-value";
    const result = spawnSync("bash", ["-euc", body], { env, encoding: "utf8", timeout: 1000 });
    assert.equal(result.status, missing ? 1 : 0, result.stderr);
    if (missing) assert.ok(result.stderr.includes(`secret ${missing} is not set`));
    assert.doesNotMatch(result.stdout + result.stderr, /test-value/);
  }
});
