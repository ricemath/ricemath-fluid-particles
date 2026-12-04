import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import type { SpawnSyncReturns } from "node:child_process";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { FluidParticlesError, load, STATUS } from "../../wasm/js/fluid-particles.js";
import { call, engine, setEngine, setErrorFactory } from "../src/engine.ts";
import {
  stokes_drag_coefficient,
  oseen_drag_coefficient,
  schiller_naumann_drag_coefficient,
  clift_gauvin_drag_coefficient,
} from "../src/functions.ts";

await test("engine rejects access before initialization", (): void => {
  assert.throws(() => engine(), /engine.*initialized/i);
});

const wasmPath = process.env.RICEMATH_FLUID_PARTICLES_WASM;
assert.ok(wasmPath, "RICEMATH_FLUID_PARTICLES_WASM must name the wasm module");
const wrapper = await load(await readFile(wasmPath));
setEngine(wrapper);

const cases = [
  [stokes_drag_coefficient, wrapper.f64.stokesDragCoefficient.bind(wrapper.f64), 1],
  [oseen_drag_coefficient, wrapper.f64.oseenDragCoefficient.bind(wrapper.f64), 5],
  [
    schiller_naumann_drag_coefficient,
    wrapper.f64.schillerNaumannDragCoefficient.bind(wrapper.f64),
    1000,
  ],
  [clift_gauvin_drag_coefficient, wrapper.f64.cliftGauvinDragCoefficient.bind(wrapper.f64), 3e5],
] as const;

for (const [excel, reference, upper] of cases) {
  await test(`${excel.name} preserves f64 bits and errors`, (): void => {
    for (const re of [1e-38, 1e-12, 0.5, upper]) {
      const actual = new Float64Array([excel(re)]);
      const expected = new Float64Array([reference(re)]);
      assert.deepEqual(new Uint8Array(actual.buffer), new Uint8Array(expected.buffer));
    }
    for (const re of [0, -1, NaN, Infinity]) {
      assert.throws(() => excel(re), /#NUM!.*re/);
    }
    assert.throws(() => excel(Number.MIN_VALUE), /#NUM!/);
    assert.throws(() => excel(upper * (1 + Number.EPSILON)), /#VALUE!.*re/);
  });
}

await test("call maps wrapper kinds and preserves other exceptions", (): void => {
  for (const kind of Object.values(STATUS).filter(
    (value: number): boolean => value !== STATUS.OK,
  )) {
    const code = kind === STATUS.INVALID_INPUT || kind === STATUS.NO_VALUE ? "#NUM!" : "#VALUE!";
    const failure = new FluidParticlesError(kind, "failure", "re", "detail");
    assert.throws(
      () =>
        call((): never => {
          throw failure;
        }),
      new RegExp(`${code}.*re.*detail`),
    );
  }
  const positioned = new FluidParticlesError(STATUS.INVALID_INPUT + 256, "invalid", "re");
  assert.throws(
    () =>
      call((): never => {
        throw positioned;
      }),
    /#NUM!.*re.*invalid/,
  );
  const failure = new Error("unrelated");
  assert.throws(
    () =>
      call((): never => {
        throw failure;
      }),
    (error: unknown): boolean => error === failure,
  );
  assert.equal(
    call((): number => 42),
    42,
  );
});

await test("error factory receives Excel code and input detail", (): void => {
  const marker = new Error("custom factory");
  setErrorFactory((code, message): Error => {
    assert.equal(code, "#NUM!");
    assert.match(message, /re/);
    return marker;
  });
  assert.throws(
    () => stokes_drag_coefficient(0),
    (error: unknown): boolean => error === marker,
  );
});

const gate = await readFile(new URL("../../tools/gate.sh", import.meta.url), "utf8");
const excelGate = gate.slice(gate.indexOf('JS_TOOLS="${RICEMATH_JS_TOOLS:'));

await test("Excel gate skips missing tools and preserves package files", async (): Promise<void> => {
  const files = [
    "package.json",
    "tsconfig.json",
    "eslint.config.mjs",
    "src/engine.ts",
    "src/functions.ts",
    "tests/dispatch.test.ts",
  ];
  const contents = async (): Promise<string[]> =>
    Promise.all(
      files.map((file: string): Promise<string> =>
        readFile(new URL(`../${file}`, import.meta.url), "utf8"),
      ),
    );
  const before = await contents();
  const result = spawnSync(
    "bash",
    [
      "-c",
      `set -eu
step() { printf '\n== %s\n' "$*"; }
have() { echo "SKIPPED: $1 is not installed"; return 1; }
rustup() { return 1; }
${excelGate}`,
    ],
    { encoding: "utf8" },
  );
  assert.equal(result.status, 0, result.stderr);
  assert.match(result.stdout, /SKIPPED: tsc/);
  assert.match(result.stdout, /SKIPPED: (?:eslint|typescript-eslint)/);
  assert.match(result.stdout, /SKIPPED: prettier/);
  assert.match(result.stdout, /GATE GREEN\n$/);
  assert.deepEqual(await contents(), before);
});

await test("Excel gate rejects lint suppressions without a rule or reason", (): void => {
  const checker = gate.split("<<'PYEXCEL'\n")[1]?.split("\nPYEXCEL")[0];
  assert.ok(checker);
  const prefix = `import pathlib, sys
from unittest.mock import patch
paths = patch.object(pathlib.Path, "rglob", return_value=[pathlib.Path("excel/src/functions.ts")])
texts = patch.object(pathlib.Path, "read_text", return_value=sys.argv[1])
paths.start()
texts.start()
`;
  const directive = "// eslint" + "-disable-next-line";
  for (const [comment, status] of [
    [directive, 1],
    [directive + " no-console", 1],
    [directive + " no-console -- justified", 0],
  ] as const) {
    const result: SpawnSyncReturns<string> = spawnSync(
      "python3",
      ["-I", "-c", prefix + checker, comment],
      {
        encoding: "utf8",
      },
    );
    assert.equal(result.status, status, result.stderr);
    if (status === 1) assert.match(result.stdout, /excel\/src\/functions.ts:1:/);
  }
});
