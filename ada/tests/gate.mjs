import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { spawnSync } from "node:child_process";
import test from "node:test";

const gate = readFileSync("tools/gate.sh", "utf8");
const helper = gate.slice(
  gate.indexOf("ada_checks() {"),
  gate.indexOf("require_target() {"),
);

test("Given no gprbuild, when Ada runs, then all steps skip and finish green", () => {
  const run = spawnSync(
    "bash",
    [
      "-c",
      `set -euo pipefail
step() { :; }
fail() { exit 1; }
command() {
  if [ "$*" = '-v gprbuild' ]; then return 1; fi
  builtin command "$@"
}
${helper}
ada_checks
printf 'GATE GREEN\\n'
`,
    ],
    { encoding: "utf8", timeout: 5000 },
  );
  assert.equal(run.status, 0, run.stderr);
  assert.deepEqual(run.stdout.trim().split("\n"), [
    "SKIPPED: gprbuild",
    "SKIPPED: gnatformat",
    "SKIPPED: gnatcheck",
    "SKIPPED: gnatprove",
    "SKIPPED: AUnit",
    "GATE GREEN",
  ]);
});

test("Given the Ada gate, when invoked, then it follows Go and isolates outputs", () => {
  assert.ok(gate.indexOf("\nada_checks\n") > gate.indexOf('step "Go:'));
  assert.match(helper, /ADA_BUILD_ROOT="\$PWD\/target\/ada"/);
  assert.match(helper, /\[ "\$before" = "\$after" \]/);
  assert.match(helper, /--level=2 --mode=silver --checks-as-errors=on/);
  assert.match(helper, /timeout 50s/);
});

test("Given Cargo and Rust constants, when Ada is read, then metadata and constants match", async () => {
  const { readdirSync } = await import("node:fs");
  const cargo = readFileSync("Cargo.toml", "utf8");
  const version = cargo.match(/^version = "([^"]+)"/m)[1];
  assert.match(
    readFileSync("ada/alire.toml", "utf8"),
    new RegExp(`^version = "${version.replaceAll(".", "\\.")}"$`, "m"),
  );
  const ada = readFileSync(
    "ada/src/ricemath_fluid_particles-numerics.ads",
    "utf8",
  );
  const actual = new Map(
    [...ada.matchAll(/C64_(\w+)\s*: constant Long_Float :=\s*([^;]+);/g)].map(
      ([, name, value]) => [
        name.toUpperCase(),
        Number(value.replaceAll("_", "")),
      ],
    ),
  );
  const expected = new Map();
  for (const file of readdirSync("src").filter((name) =>
    name.endsWith(".rs"),
  )) {
    for (const [, name, value] of readFileSync(`src/${file}`, "utf8").matchAll(
      /^pub const (\w+): f64 = ([^;]+);/gm,
    )) {
      expected.set(name, Number(value.replaceAll("_", "")));
    }
  }
  assert.deepEqual(actual, expected);
});
