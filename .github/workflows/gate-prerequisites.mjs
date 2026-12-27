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
  "gfortran",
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
  assert.match(
    workflow,
    /^on:\n  push:\n    tags: \["v\*"\]\n  workflow_dispatch:\n\n/m,
  );
  assert.doesNotMatch(workflow, /pull_request|branches:/);
  assert.match(workflow, /^permissions:\n  contents: read\n/m);
  // No stored token: the workflow has no secrets reference at all.
  assert.doesNotMatch(workflow, /secrets\./);
  const publish = workflow
    .split(/^  (?=[a-z][a-z-]*:\s*$)/m)
    .find((job) => job.startsWith("publish-crate:"));
  assert.ok(publish, "publish-crate job is required");
  const check = workflow.slice(
    workflow.indexOf("\n  check:"),
    workflow.indexOf("\n  publish-crate:"),
  );
  // id-token: write only in publish-crate, which needs check and runs for tags only.
  assert.equal((workflow.match(/id-token: write/g) ?? []).length, 1);
  assert.match(publish, /^      id-token: write$/m);
  assert.doesNotMatch(check, /id-token/);
  assert.match(publish, /needs: check/);
  assert.match(publish, /if: startsWith\(github\.ref, 'refs\/tags\/v'\)/);
  assert.match(publish, /environment: crates-io/);
  assert.match(publish, /^        id: exists$/m);
  assert.match(publish, /https:\/\/index\.crates\.io\/\$\{LIB_CRATE_INDEX_PATH\}/);
  assert.match(publish, /echo "found=true" >> "\$GITHUB_OUTPUT"/);
  assert.match(publish, /echo "found=false" >> "\$GITHUB_OUTPUT"/);
  assert.match(publish, /^        id: auth$/m);
  assert.match(
    publish,
    /uses: rust-lang\/crates-io-auth-action@[a-f0-9]{40} # v\d/,
  );
  // The token comes only from the auth step, in the one step that runs cargo publish --locked.
  assert.equal((workflow.match(/CARGO_REGISTRY_TOKEN/g) ?? []).length, 1);
  const steps = publish.split(/^      - /m).slice(1);
  const publishSteps = steps.filter((step) =>
    /^run: cargo publish --locked$/m.test(step),
  );
  assert.equal(publishSteps.length, 1);
  assert.match(
    publishSteps[0],
    /^run: cargo publish --locked\n        if: steps\.exists\.outputs\.found == 'false'\n        env:\n          CARGO_REGISTRY_TOKEN: \$\{\{ steps\.auth\.outputs\.token \}\}\n$/,
  );
  // The check job is a light check: it does not run the full gate.
  assert.doesNotMatch(check, /tools\/gate\.sh/);
  assert.match(check, /cargo test --workspace --locked --release/);
  assert.match(check, /cargo package --locked/);
  assert.match(check, /test "\$\{GITHUB_REF_NAME\}" = "v\$\{v\}"/);
  const uses = workflow.split("\n").filter((line) => line.includes("uses:"));
  assert.ok(uses.length >= 4);
  for (const line of uses)
    assert.match(line, /uses: [\w-]+\/[\w-]+@[a-f0-9]{40}( # \S+)?$/);
}

const releaseWorkflow = readFileSync(
  new URL("./release.yml", import.meta.url),
  "utf8",
);

test("release workflow: tag trigger, trusted publishing, pinned actions", () => {
  checkReleaseWorkflow(releaseWorkflow);
});

// Each mutation changes the workflow the way a regression would, and the check must fail.
const releaseMutations = [
  [
    "a stored token secret",
    (text) =>
      text.replace(
        "CARGO_REGISTRY_TOKEN: ${{ steps.auth.outputs.token }}",
        "CARGO_REGISTRY_TOKEN: ${{ secrets.CARGO_REGISTRY_TOKEN }}",
      ),
  ],
  [
    "id-token moved to the check job",
    (text) =>
      text
        .replace("      contents: read\n      id-token: write\n", "      contents: read\n")
        .replace(
          "  check:\n    runs-on: ubuntu-24.04\n",
          "  check:\n    runs-on: ubuntu-24.04\n    permissions:\n      id-token: write\n",
        ),
  ],
  [
    "environment removed",
    (text) => text.replace("    environment: crates-io\n", ""),
  ],
  [
    "the check job runs the full gate",
    (text) =>
      text.replace(
        "      - run: cargo fetch --locked\n",
        "      - run: cargo fetch --locked\n      - run: nice -n 10 tools/gate.sh\n",
      ),
  ],
];

for (const [name, mutate] of releaseMutations) {
  test(`release workflow: ${name} fails`, () => {
    const mutated = mutate(releaseWorkflow);
    assert.notEqual(mutated, releaseWorkflow);
    assert.throws(() => checkReleaseWorkflow(mutated), assert.AssertionError);
  });
}

test("CI runs setup, prerequisite tests and gate on push and pull request", () => {
  const workflow = readFileSync(new URL("./ci.yml", import.meta.url), "utf8");
  assert.match(workflow, /^name: gate$/m);
  assert.match(
    workflow,
    /^on:\n  push:\n    branches: \[main, 'dev-\*', 'release\/\*\*'\]\n    tags: \['\*\*'\]\n  pull_request:$/m,
  );
  assert.match(workflow, /permissions:\n  contents: read\n/);
  assert.match(workflow, /runs-on: ubuntu-24\.04/);
  assert.match(workflow, /run: bash \.github\/workflows\/gate-setup\.sh/);
  assert.match(
    workflow,
    /run: node --test \.github\/workflows\/gate-prerequisites\.mjs/,
  );
  assert.match(workflow, /run: nice -n 10 tools\/gate\.sh/);
  assert.doesNotMatch(workflow, /dtolnay\/rust-toolchain/);
  assert.doesNotMatch(workflow, /setup-node|setup-go|apt-get|rustup /);
  for (const line of workflow
    .split("\n")
    .filter((line) => line.includes("uses:"))) {
    assert.match(line, /uses: actions\/[\w-]+@[a-f0-9]{40} # v\d/);
  }
});

test("CI job runs in the shared gate image by sha256 digest", () => {
  const workflow = readFileSync(new URL("./ci.yml", import.meta.url), "utf8");
  assert.match(
    workflow,
    /^    container:\n      image: ghcr\.io\/ricemath\/ricemath-gate@sha256:[a-f0-9]{64}$/m,
  );
  assert.match(
    workflow,
    /^      image: ghcr\.io\/ricemath\/ricemath-gate@sha256:a4e8213b5523a5cd964912e30b0a91e267bc463c813272a43bc2542c72945046$/m,
  );
  assert.doesNotMatch(workflow, /ricemath-gate:/);
});

test("CI checkout has fetch-depth 0 and the safe.directory line", () => {
  const workflow = readFileSync(new URL("./ci.yml", import.meta.url), "utf8");
  assert.match(
    workflow,
    /uses: actions\/checkout@[a-f0-9]{40} # v\S+\n        with:\n          fetch-depth: 0\n/,
  );
  assert.match(
    workflow,
    /run: git config --global --add safe\.directory "\$GITHUB_WORKSPACE"/,
  );
});

test("CI job installs no tool outside the image", () => {
  const workflow = readFileSync(new URL("./ci.yml", import.meta.url), "utf8");
  assert.doesNotMatch(workflow, /apt-get|pip |npm install|go install|cargo install|rustup (toolchain|target|component)/);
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
// Each command that installs a tool or a language, in any form.
const installers =
  /\b(apt(-get)?|dnf|yum|brew|pip3?|npm|npx|pnpm|yarn|go|rustup|cargo install|gem|cpanm|curl|wget|sudo|maturin|python3 -m pip)\b/;

test("setup installs no tool: the shared gate image has every tool", () => {
  for (const line of setupLines) {
    if (line.trim() === "") continue;
    assert.doesNotMatch(line, installers, `gate-setup.sh installs: ${line}`);
  }
});

test("setup fetches every Cargo.lock of the repository", () => {
  const listed = spawnSync("git", ["ls-files", "*Cargo.lock"], {
    cwd: new URL("../../", import.meta.url),
    encoding: "utf8",
  });
  assert.equal(listed.status, 0, listed.stderr);
  const locks = listed.stdout.split("\n").filter(Boolean);
  assert.ok(locks.includes("python/pyo3/Cargo.lock"), "lock list incomplete");
  assert.ok(
    setupLines.some((line) => line.includes("git ls-files '*Cargo.lock'")),
    "gate-setup.sh must list every tracked Cargo.lock",
  );
  assert.ok(
    setupLines.some((line) =>
      line.includes('cargo fetch --locked --manifest-path "$folder/Cargo.toml"'),
    ),
    "gate-setup.sh must fetch each lock's crates with --locked",
  );
});
