import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { mkdtempSync, readFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { after, test } from "node:test";

const temporaryRoots = [];
after(() => {
  for (const root of temporaryRoots)
    rmSync(root, { recursive: true, force: true });
});

// Given the Maven release workflow, when inspected, then only v tags can publish.
test("Maven workflow: pinned actions, native matrix, replay and protected publication", () => {
  const text = readFileSync(
    new URL("../.github/workflows/maven.yml", import.meta.url),
    "utf8",
  );
  const cRelease = readFileSync(
    new URL("../.github/workflows/c-release.yml", import.meta.url),
    "utf8",
  );
  const targets = (source) =>
    [...source.matchAll(/- target: (\S+)\n\s+os: (\S+)/g)].map((m) =>
      m.slice(1),
    );
  const native = text.slice(
    text.indexOf("\n  native:"),
    text.indexOf("\n  package:"),
  );
  const replay = text.slice(
    text.indexOf("\n  replay:"),
    text.indexOf("\n  publish:"),
  );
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
  assert.match(
    publish,
    /if: github.event_name == 'push' && github.ref_type == 'tag' && startsWith\(github.ref, 'refs\/tags\/v'\)/,
  );
  assert.match(publish, /environment: maven-central/);
  assert.match(publish, /already on Maven Central; nothing to publish/);
  assert.match(publish, /if error.code != 404:/);
  assert.match(
    publish,
    /ERROR: maven-central environment secret \$key is not set/,
  );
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
    const text = readFileSync(
      new URL("../.github/workflows/maven.yml", import.meta.url),
      "utf8",
    );
    const body = text
      .match(/python3 - <<'PYVERSION'\n([\s\S]*?)^          PYVERSION/m)[1]
      .split("\n")
      .map((line) => line.slice(10))
      .join("\n");
    const root = mkdtempSync(join(tmpdir(), "maven-probe-"));
    temporaryRoots.push(root);
    const output = join(root, "output");
    const version = readFileSync(
      new URL("../Cargo.toml", import.meta.url),
      "utf8",
    ).match(/^version = "([^"]+)"/m)[1];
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
      cwd: new URL("../", import.meta.url),
      encoding: "utf8",
      timeout: 5000,
      env: {
        ...process.env,
        GITHUB_REF_NAME: tag ? `v${version}` : "vwrong",
        GITHUB_OUTPUT: output,
      },
    });
    assert.equal(result.status, expected, result.stderr);
    if (exists !== null)
      assert.equal(readFileSync(output, "utf8"), `exists=${exists}\n`);
    if (status === 200) assert.match(result.stdout, /already on Maven Central/);
  });
}

// Given missing publish secrets, when validation runs, then it stops and names only the missing key.
test("Maven workflow: missing secrets fail clearly before publishing", () => {
  const text = readFileSync(
    new URL("../.github/workflows/maven.yml", import.meta.url),
    "utf8",
  );
  const body = text
    .match(/          for key in CENTRAL_USERNAME[\s\S]*?^          done/m)[0]
    .split("\n")
    .map((line) => line.slice(10))
    .join("\n");
  const keys = [
    "CENTRAL_USERNAME",
    "CENTRAL_PASSWORD",
    "MAVEN_GPG_KEY",
    "MAVEN_GPG_PASSPHRASE",
  ];
  for (const missing of [...keys, null]) {
    const env = { PATH: process.env.PATH };
    for (const key of keys) if (key !== missing) env[key] = "test-value";
    const result = spawnSync("bash", ["-euc", body], {
      env,
      encoding: "utf8",
      timeout: 1000,
    });
    assert.equal(result.status, missing ? 1 : 0, result.stderr);
    if (missing)
      assert.ok(result.stderr.includes(`secret ${missing} is not set`));
    assert.doesNotMatch(result.stdout + result.stderr, /test-value/);
  }
});
