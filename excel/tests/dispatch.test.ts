import assert from "node:assert/strict";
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
