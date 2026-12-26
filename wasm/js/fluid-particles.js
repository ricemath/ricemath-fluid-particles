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

  /** @param {number} status @param {string} code @param {string} [field] @param {string} [reason] @param {number} [position] */
  constructor(status, code, field = '', reason = '', position = undefined) {
    const detail = [field, reason].filter(Boolean).join(': ');
    super(`${code} (status ${status})${detail ? `: ${detail}` : ''}`);
    this.status = status;
    this.kind = status & 255;
    this.code = code;
    this.position = position ?? (status === STATUS.BAD_CALL ? -1 : (status >> 8) - 1);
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
  /** @param {string} name @returns {number} */
  function identify(name) {
    const id = functionNames.indexOf(name);
    if (id < 0) {
      throw new FluidParticlesError(STATUS.BAD_CALL,
        text(exports.rm_fluidparticles_wasm_status_name(STATUS.BAD_CALL)), '', 'unknown function name');
    }
    return id;
  }
  /** @param {number} status @returns {never} */
  function fail(status) {
    const detail = exports.rm_fluidparticles_wasm_detail_ptr();
    const detailStatus = new DataView(exports.memory.buffer, detail, 208).getInt32(0, true);
    const field = text(detail + 48, 32);
    const reason = text(detail + 80, 128);
    const code = /** @type {Record<number, string>} */ (UNCERTAIN_CODES)[detailStatus & 255]
      ?? text(exports.rm_fluidparticles_wasm_status_name(detailStatus));
    throw new FluidParticlesError(status, code, field, reason);
  }
  /** @param {string} name @returns {string[]} the input names in plain order */
  function inputNames(name) {
    return text(exports.rm_fluidparticles_wasm_argument_names(identify(name))).split(',').map(s => s.trim());
  }
  /** @param {string} reason @param {number} [position] @param {string} [field] @returns {FluidParticlesError} */
  function inputError(reason, position = -1, field = '') {
    return new FluidParticlesError(STATUS.BAD_CALL, 'bad_call', field, reason, position);
  }
  /**
   * Split plain numbers and { value, stdDev } records into values and standard deviations.
   * @param {string} name @param {unknown[]} args
   * @returns {{ values: number[], stdDevs: number[] }}
   */
  function measuredInputs(name, args) {
    const names = inputNames(name);
    if (args.length !== names.length) throw inputError('wrong argument count');
    /** @type {number[]} */
    const values = [];
    /** @type {number[]} */
    const stdDevs = [];
    args.forEach((arg, position) => {
      /** @type {unknown} */
      let value = arg;
      /** @type {unknown} */
      let stdDev = 0;
      if (typeof arg === 'object' && arg !== null) {
        const keys = Object.keys(arg).sort().join();
        if (keys !== 'stdDev,value') {
          const uncertain = keys.includes('std_dev') || keys.includes('gradient')
            || /uncertain/i.test(arg.constructor?.name ?? '');
          throw inputError(uncertain
            ? 'a RiceMath Uncertain object is not accepted; pass a number or { value, stdDev }'
            : 'a measured input is { value, stdDev } with no other key', position, names[position]);
        }
        ({ value, stdDev } = /** @type {{ value: unknown, stdDev: unknown }} */ (arg));
        if (typeof stdDev !== 'number' || !(stdDev >= 0) || stdDev === Infinity) {
          throw new FluidParticlesError(STATUS.BAD_STD_DEV + 256 * (position + 1), UNCERTAIN_CODES[8],
            'std_dev', 'must be finite and not negative', position);
        }
      }
      if (typeof value !== 'number') throw inputError('a value must be a number', position, names[position]);
      values.push(value);
      stdDevs.push(/** @type {number} */ (stdDev));
    });
    return { values, stdDevs };
  }
  /**
   * @param {(id: number) => number} invoke @param {string} name
   * @param {number[]} values @param {number[]} stdDevs
   * @param {number[][] | null | undefined} correlation
   * @returns {import('./fluid-particles.d.ts').Uncertain}
   */
  function propagateWith(invoke, name, values, stdDevs, correlation) {
    const id = identify(name);
    const names = inputNames(name);
    const count = values.length;
    if (count !== names.length || stdDevs.length !== count) throw inputError('wrong argument count');
    const matrix = correlation ?? [];
    if (correlation && (correlation.length !== count || correlation.some(row => row.length !== count))) {
      throw new FluidParticlesError(STATUS.BAD_CORRELATION, UNCERTAIN_CODES[9], 'correlation',
        'must be a square matrix with one row per input');
    }
    const args = [...values, ...stdDevs, ...matrix.flat()];
    const address = exports.rm_fluidparticles_wasm_args(args.length);
    new Float64Array(exports.memory.buffer, address, args.length).set(args);
    const status = invoke(id);
    if (status !== STATUS.OK) fail(status);
    const length = exports.rm_fluidparticles_wasm_result_len();
    const result = Array.from(new Float64Array(
      exports.memory.buffer, exports.rm_fluidparticles_wasm_result_ptr(), length));
    const note = result[2];
    /** @type {import('./fluid-particles.d.ts').UncertainWarning[]} */
    const warnings = [];
    if ((note & 255) === 1) {
      const position = (note >> 8) - 1;
      const input = names[position] ?? '';
      warnings.push({ kind: 'near_limit', input, position,
        message: `near_limit: ${input} is within two standard deviations of a limit or a corner` });
    }
    for (const warning of warnings) console.warn(`${name}: ${warning.message}`);
    return { value: result[0], stdDev: result[1], gradient: result.slice(3), warnings, unavailable: [] };
  }
  /**
   * @param {(id: number) => number} invoke
   * @param {(id: number) => number} invokeUncertain
   * @returns {import('./fluid-particles.d.ts').Functions}
   */
  function functions(invoke, invokeUncertain) {
    /** @param {string} name @param {number[]} args @returns {number} */
    function call(name, args) {
      const id = identify(name);
      const address = exports.rm_fluidparticles_wasm_args(args.length);
      new Float64Array(exports.memory.buffer, address, args.length).set(args);
      const status = invoke(id);
      if (status !== STATUS.OK) fail(status);
      const result = exports.rm_fluidparticles_wasm_result_ptr();
      return new Float64Array(exports.memory.buffer, result, 1)[0];
    }
    /**
     * Propagate independent or correlated input uncertainty through one function.
     * @param {string} name @param {number[]} values @param {number[]} stdDevs
     * @param {number[][] | null} [correlation]
     */
    function propagate(name, values, stdDevs, correlation) {
      return propagateWith(invokeUncertain, name, values, stdDevs, correlation);
    }
    /** @type {Record<string, (...args: unknown[]) => unknown>} */
    const named = {};
    for (const [member, name] of members) {
      named[member] = (...args) => {
        for (let i = 0; i < args.length; i++) {
          const arg = args[i];
          if (typeof arg === 'object' && arg !== null) {
            const { values, stdDevs } = measuredInputs(name, args);
            return propagateWith(invokeUncertain, name, values, stdDevs, null);
          }
        }
        return call(name, /** @type {number[]} */ (args));
      };
    }
    const table = { call, ...named };
    // Not enumerable: the function list of a precision object stays the numbered functions.
    Object.defineProperty(table, 'propagate', { value: propagate, enumerable: false });
    return /** @type {import('./fluid-particles.d.ts').Functions} */ (/** @type {unknown} */ (table));
  }
  return { version, exports, functionNames,
    f64: functions(exports.rm_fluidparticles_wasm_call, exports.rm_fluidparticles_wasm_propagate),
    f32: functions(exports.rm_fluidparticles_wasm_call_f32, exports.rm_fluidparticles_wasm_propagate_f32) };
}
