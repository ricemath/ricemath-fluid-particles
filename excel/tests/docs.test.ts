import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { test } from "node:test";

const marker = "<!-- expected output of excel/examples/example.ts -->";
function outputBlock(document: string): string {
  const block = document.split(marker)[1]?.match(/```text\n([\s\S]*?)```/);
  assert.ok(block?.[1], "docs/excel.md: missing expected output block");
  return block[1];
}
function compareOutput(expected: string, actual: string): void {
  const lines = expected.split("\n");
  const results = actual.split("\n");
  for (let index = 0; index < Math.max(lines.length, results.length); index++) {
    assert.equal(results[index], lines[index], `docs/excel.md: output line ${String(index + 1)}`);
  }
}

await test("Given the head, when the example runs, then its output and source equal the document", (): void => {
  const document = readFileSync("docs/excel.md", "utf8");
  const wasm = process.env.RICEMATH_FLUID_PARTICLES_WASM;
  assert.ok(wasm, "RICEMATH_FLUID_PARTICLES_WASM must name the module");
  const result = spawnSync(
    process.execPath,
    ["--experimental-strip-types", "excel/examples/example.ts", wasm],
    { encoding: "utf8", timeout: 10000 },
  );
  assert.equal(result.status, 0, result.stderr);
  compareOutput(outputBlock(document), result.stdout);
  const source = /```ts\n([\s\S]*?)```/.exec(document);
  assert.ok(source?.[1], "docs/excel.md: missing TypeScript source block");
  assert.equal(source[1], readFileSync("excel/examples/example.ts", "utf8"));
});

await test("Given a changed output line, when compared, then the failure names that line", (): void => {
  const document = readFileSync("docs/excel.md", "utf8");
  const expected = outputBlock(document);
  const lines = expected.trimEnd().split("\n");
  for (let index = 0; index < lines.length; index++) {
    const changed = [...lines];
    changed[index] = "changed output";
    const altered = document.replace(expected, changed.join("\n") + "\n");
    assert.throws(
      (): void => {
        compareOutput(outputBlock(altered), expected);
      },
      {
        message: new RegExp(`output line ${String(index + 1)}\\b`),
      },
    );
  }
  assert.throws((): void => {
    outputBlock("");
  }, /missing expected output block/);
  assert.throws((): void => {
    compareOutput(expected, expected + "extra\n");
  }, /output line/);
});

await test("Given the document, when checked, then every function id and required section is present", (): void => {
  const document = readFileSync("docs/excel.md", "utf8");
  const metadata = JSON.parse(readFileSync("excel/generated/functions.json", "utf8")) as {
    functions: { id: string }[];
  };
  for (const { id } of metadata.functions) {
    // A _U function has a row in the Uncertainty section, not a section of its own.
    if (!id.endsWith("_U"))
      assert.ok(document.includes(`### \`${id}\`\n`), `missing section of Excel function ${id}`);
    assert.ok(
      document.includes(`\`=FLUIDPARTICLES.${id}(`),
      `missing call of Excel function ${id}`,
    );
  }
  for (const section of [
    "Install",
    "Quick start",
    "Functions",
    "Errors",
    "Number types",
    "Accuracy",
    "Release notes",
    "Help",
    "Technical notes",
  ])
    assert.ok(document.includes(`## ${section}\n`), `missing section ${section}`);
  assert.match(document, /## Uncertainty\n/);
  assert.match(document, /existing formula gives the same value/);
  assert.match(document, /cannot also return an uncertainty/);
  assert.match(document, /not in Excel today/);
  assert.match(document, /by hand on your computer/i);
  assert.match(document, /office-addin-manifest validate/);
  assert.doesNotMatch(document, /TODO/);
});

await test("Given the page examples, when they run, then each Example block equals the output", (): void => {
  const document = readFileSync("docs/excel.md", "utf8");
  const wasm = process.env.RICEMATH_FLUID_PARTICLES_WASM;
  assert.ok(wasm, "RICEMATH_FLUID_PARTICLES_WASM must name the module");
  const result = spawnSync(
    process.execPath,
    ["--experimental-strip-types", "excel/examples/page_examples.ts", wasm],
    { encoding: "utf8", timeout: 20000 },
  );
  assert.equal(result.status, 0, result.stderr);
  const metadata = JSON.parse(readFileSync("excel/generated/functions.json", "utf8")) as {
    functions: { id: string }[];
  };
  const actual = result.stdout.trimEnd().split("\n");
  const plainIds = metadata.functions.filter(({ id }) => !id.endsWith("_U"));
  assert.equal(actual.length, plainIds.length, "one example line for each function");
  for (const { id } of plainIds) {
    const section = document.split(`### \`${id}\`\n`)[1]?.split("\n### ")[0];
    assert.ok(section, `missing section ${id}`);
    const block = /\*\*Example:\*\*\n\n {2}```text\n {2}(.*)\n {2}```/.exec(section);
    assert.ok(block?.[1], `${id}: missing Example block`);
    assert.ok(actual.includes(block[1]), `${id}: Example block differs from the program output`);
  }
});
