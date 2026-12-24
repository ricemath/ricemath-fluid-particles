/** Error kinds; a positioned status is kind + 256 * (position + 1). */
export const STATUS = Object.freeze({
  OK: 0, INVALID_INPUT: 1, OUT_OF_RANGE: 2, NO_VALUE: 3, NO_CONVERGENCE: 4,
  NULL_POINTER: 5, PANIC: 6, UNKNOWN_ERROR: 7, BAD_STD_DEV: 8, BAD_CORRELATION: 9,
  UNAVAILABLE: 10, BAD_CALL: 100,
});

/** Names of the error kinds that the C status names do not know. */
const UNCERTAIN_CODES = Object.freeze({ 8: 'bad_std_dev', 9: 'bad_correlation', 10: 'unavailable' });

/** Drag law codes accepted by the module. */
export const LAW = Object.freeze({
  STOKES: 0, OSEEN: 1, SCHILLER_NAUMANN: 2, CLIFT_GAUVIN: 3,
  HAIDER_LEVENSPIEL: 4, MORRISON: 5, CHENG: 6, KHAN_RICHARDSON: 7,
  SWAMEE_OJHA: 8, ROUSE: 9, HAIDER_LEVENSPIEL_SHAPE: 10, GANSER: 11,
});

/** A module error with the C argument position and core detail texts. */
export class FluidParticlesError extends Error {
  /** @override */
  name = 'FluidParticlesError';

  /** @param {number} status @param {string} code @param {string} [field] @param {string} [reason] */
  constructor(status, code, field = '', reason = '') {
    const detail = [field, reason].filter(Boolean).join(': ');
    super(`${code} (status ${status})${detail ? `: ${detail}` : ''}`);
    this.status = status;
    this.kind = status & 255;
    this.code = code;
    this.position = status === STATUS.BAD_CALL ? -1 : (status >> 8) - 1;
    this.field = field;
    this.reason = reason;
  }
}

/**
 * @typedef {WebAssembly.Exports & {
 * memory: WebAssembly.Memory,
 * rm_fluidparticles_wasm_args: (count: number) => number,
 * rm_fluidparticles_wasm_call: (id: number) => number,
 * rm_fluidparticles_wasm_call_f32: (id: number) => number,
 * rm_fluidparticles_wasm_propagate: (id: number) => number,
 * rm_fluidparticles_wasm_propagate_f32: (id: number) => number,
 * rm_fluidparticles_wasm_argument_names: (id: number) => number,
 * rm_fluidparticles_wasm_result_len: () => number,
 * rm_fluidparticles_wasm_result_ptr: () => number,
 * rm_fluidparticles_wasm_detail_ptr: () => number,
 * rm_fluidparticles_wasm_function_count: () => number,
 * rm_fluidparticles_wasm_function_name: (id: number) => number,
 * rm_fluidparticles_wasm_status_name: (status: number) => number,
 * rm_fluidparticles_wasm_version: () => number
 * }} ModuleExports
 */

/** File name of the module that the npm package holds next to this file. */
export const WASM_FILE = 'fluid-particles.wasm';

/**
 * Read the packaged module: from disk under Node (file: URL), else with fetch.
 * @returns {Promise<BufferSource>}
 */
async function packagedBytes() {
  const url = new URL(WASM_FILE, import.meta.url);
  if (url.protocol === 'file:') {
    /** @type {string} */
    const fsName = 'node:fs/promises';
    /** @type {string} */
    const urlName = 'node:url';
    const { readFile } = await import(fsName);
    const { fileURLToPath } = await import(urlName);
    return /** @type {BufferSource} */ (await readFile(fileURLToPath(url)));
  }
  const response = await fetch(url);
  if (!response.ok) throw new Error(`cannot fetch ${url.href}: HTTP ${response.status}`);
  return response.arrayBuffer();
}

/**
 * Instantiate caller-supplied bytes or a compiled module, without imports. With no argument,
 * instantiate the packaged fluid-particles.wasm next to this file.
 * @param {BufferSource | WebAssembly.Module} [source]
 * @returns {Promise<import('./fluid-particles.d.ts').FluidParticles>}
 */
export async function load(source) {
  if (source === undefined) source = await packagedBytes();
  const instance = source instanceof WebAssembly.Module
    ? await WebAssembly.instantiate(source, {})
    : (await WebAssembly.instantiate(source, {})).instance;
  const exports = /** @type {ModuleExports} */ (instance.exports);
  const decoder = new TextDecoder();
  /** @param {number} address @param {number} [length] @returns {string} */
  function text(address, length) {
    const bytes = length === undefined
      ? new Uint8Array(exports.memory.buffer, address)
      : new Uint8Array(exports.memory.buffer, address, length);
    const end = bytes.indexOf(0);
    return decoder.decode(end < 0 ? bytes : bytes.subarray(0, end));
  }
  const version = text(exports.rm_fluidparticles_wasm_version());
  const functionNames = Object.freeze(Array.from(
    { length: exports.rm_fluidparticles_wasm_function_count() },
    (_, id) => text(exports.rm_fluidparticles_wasm_function_name(id)),
  ));
  const members = functionNames.map(name => [
    name.replace(/_([a-z])/g, (_, letter) => letter.toUpperCase()), name,
  ]);
  /** @param {(id: number) => number} invoke @returns {import('./fluid-particles.d.ts').Functions} */
  function functions(invoke) {
    /** @param {string} name @param {number[]} args @returns {number} */
    function call(name, args) {
      const id = functionNames.indexOf(name);
      if (id < 0) {
        throw new FluidParticlesError(STATUS.BAD_CALL,
          text(exports.rm_fluidparticles_wasm_status_name(STATUS.BAD_CALL)), '', 'unknown function name');
      }
      const address = exports.rm_fluidparticles_wasm_args(args.length);
      new Float64Array(exports.memory.buffer, address, args.length).set(args);
      const status = invoke(id);
      if (status !== STATUS.OK) {
        const detail = exports.rm_fluidparticles_wasm_detail_ptr();
        const detailStatus = new DataView(exports.memory.buffer, detail, 208).getInt32(0, true);
        const field = text(detail + 48, 32);
        const reason = text(detail + 80, 128);
        const code = text(exports.rm_fluidparticles_wasm_status_name(detailStatus));
        throw new FluidParticlesError(status, code, field, reason);
      }
      const result = exports.rm_fluidparticles_wasm_result_ptr();
      return new Float64Array(exports.memory.buffer, result, 1)[0];
    }
    /** @type {Record<string, (...args: number[]) => number>} */
    const named = {};
    for (const [member, name] of members) {
      named[member] = (...args) => call(name, args);
    }
    return /** @type {import('./fluid-particles.d.ts').Functions} */ (
      /** @type {unknown} */ ({ call, ...named })
    );
  }
  return { version, exports, functionNames,
    f64: functions(exports.rm_fluidparticles_wasm_call),
    f32: functions(exports.rm_fluidparticles_wasm_call_f32) };
}
