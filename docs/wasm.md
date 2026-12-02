# WebAssembly module and JavaScript wrapper

The `wasm/` crate exposes the 36 C library functions through numbered calls in f64 and f32 precision. It uses a plain C ABI with no host imports, wasm-bindgen, wasm-pack or npm.

## Status

| Part | Content | Status |
|---|---|---|
| 1 | Crate wasm/: call exports for the 36 functions of the C library | done |
| 2 | JavaScript wrapper wasm/js/ with types | planned |
| 3 | Gate step: build, types check, fixture replay under Node with equal bits | planned |
| 4 | Document, Node example, README | planned |

## Module ABI

All addresses are unsigned 32-bit byte offsets into exported `memory`; numbers use WebAssembly little-endian layout. One instance is for one thread; a Rust panic is a trap. All export names below start with `rm_fluidparticles_wasm_`.

| Export suffix | Arguments | Result |
|---|---|---|
| args | count: u32 | u32 address of count zeroed f64 arguments |
| call | function: u32 | i32 status, computes in f64 |
| call_f32 | function: u32 | i32 status, computes in f32 |
| result_ptr | — | u32 address of f64 results |
| result_len | — | u32 result count, one on success, zero on error |
| detail_ptr | — | u32 address of last call detail, 208 bytes |
| function_count | — | u32, always 36 |
| function_name | function: u32 | u32 address of static NUL-terminated name; zero if unknown |
| status_name | status: i32 | u32 address of static NUL-terminated status name |
| version | — | u32 address of static NUL-terminated core version |

Call `args(count)`, refresh views of `memory.buffer`, and write the arguments as f64 at the returned address. Call `call(number)` or `call_f32(number)`, then refresh views again before reading the status, detail and result. Memory growth can detach old JavaScript views. Arguments remain valid until the next `args`; results remain valid until the next call. Do not free or modify returned names or details. The f32 call rounds floating arguments to f32 and widens its single result exactly to f64; law codes are validated before conversion. Each call clears previous results; success clears the entire detail. A malformed call returns 100 with empty field and its fault text in reason.

The detail layout is identical to the [C ABI](c-api.md):

| Member | C type | Byte offset |
|---|---|---|
| code | int32_t | 0 |
| set | uint32_t | 4 |
| expected | uint64_t | 8 |
| found | uint64_t | 16 |
| index | uint64_t | 24 |
| expected_value | double | 32 |
| found_value | double | 40 |
| field | char[32] | 48 |
| reason | char[128] | 80 |

Numeric payloads are valid only for the `set` bits: expected 1, found 2, index 4, expected_value 8, found_value 16. Currently these payloads are zero. Text arrays are NUL-terminated UTF-8 with zero-filled tails; `code` equals the returned status.

C status codes are `kind + 256 * (position + 1)` when the C argument position is known (zero-based, including out), otherwise just `kind`. Callback positions include drag and ctx as in C; they are not offsets in the wasm argument list. The field always names the core input. The additional wasm status 100 is `bad_call` for an unknown function number, wrong argument count or invalid law code.

| Kind | Name | Meaning |
|---|---|---|
| 0 | ok | Success |
| 1 | invalid_input | Input outside its domain |
| 2 | out_of_range | Outside the correlation range |
| 3 | no_value | No finite result |
| 4 | no_convergence | Solver did not converge |
| 5 | null_pointer | Null output or callback |
| 6 | panic | Caught internal Rust panic |
| 7 | unknown_error | Core error variant unknown to this version |

Other kinds return `unknown`; status_name(258) returns `out_of_range`.

Law codes:

| Code | Suffix | Law |
|---|---|---|
| 0 | STOKES | Stokes |
| 1 | OSEEN | Oseen |
| 2 | SCHILLER_NAUMANN | Schiller-Naumann |
| 3 | CLIFT_GAUVIN | Clift-Gauvin |
| 4 | HAIDER_LEVENSPIEL | Haider-Levenspiel (sphere) |
| 5 | MORRISON | Morrison |
| 6 | CHENG | Cheng |
| 7 | KHAN_RICHARDSON | Khan-Richardson |
| 8 | SWAMEE_OJHA | Swamee-Ojha |
| 9 | ROUSE | Rouse |
| 10 | HAIDER_LEVENSPIEL_SHAPE | Haider-Levenspiel (shape) |
| 11 | GANSER | Ganser |

Laws 0–9 ignore sphericity (including NaN); laws 10–11 require finite `0 < sphericity <= 1`. Law codes must be whole numbers from 0 to 11. For calls 34–35 choose re_max within the selected law’s range.

| Number | Function | Arguments in order |
|---|---|---|
| 0 | particle_reynolds_number | velocity, diameter, rho_fluid, mu |
| 1 | packed_bed_reynolds_number | velocity, diameter, rho_fluid, mu, voidage |
| 2 | archimedes_number | diameter, rho_particle, rho_fluid, mu, g |
| 3 | stokes_drag_coefficient | re |
| 4 | oseen_drag_coefficient | re |
| 5 | schiller_naumann_drag_coefficient | re |
| 6 | clift_gauvin_drag_coefficient | re |
| 7 | haider_levenspiel_drag_coefficient | re |
| 8 | morrison_drag_coefficient | re |
| 9 | cheng_drag_coefficient | re |
| 10 | khan_richardson_drag_coefficient | re |
| 11 | swamee_ojha_drag_coefficient | re |
| 12 | rouse_drag_coefficient | re |
| 13 | haider_levenspiel_shape_drag_coefficient | re, sphericity |
| 14 | ganser_drag_coefficient | re, sphericity |
| 15 | ergun_minimum_fluidization_reynolds | ar, voidage, sphericity |
| 16 | wen_yu_minimum_fluidization_reynolds | ar |
| 17 | chitester_minimum_fluidization_reynolds | ar |
| 18 | grace_minimum_fluidization_reynolds | ar |
| 19 | richardson_zaki_exponent | re, wall_ratio |
| 20 | garside_al_dibouni_exponent | re |
| 21 | rowe_exponent | re |
| 22 | hindered_settling_velocity | v_terminal, voidage, n |
| 23 | expanded_bed_voidage | velocity, v_terminal, n |
| 24 | ergun_pressure_gradient | diameter, voidage, velocity, rho_fluid, mu |
| 25 | kta_pressure_gradient | diameter, voidage, velocity, rho_fluid, mu |
| 26 | kozeny_carman_pressure_gradient | diameter, voidage, velocity, rho_fluid, mu |
| 27 | ergun_superficial_velocity | diameter, voidage, gradient, rho_fluid, mu |
| 28 | stokes_relaxation_time | diameter, rho_particle, mu |
| 29 | stokes_transient_velocity | time, tau, v0, v_terminal |
| 30 | stokes_transient_distance | time, tau, v0, v_terminal |
| 31 | stokes_terminal_velocity | diameter, rho_particle, rho_fluid, mu, g |
| 32 | drag_coefficient | law, sphericity, re |
| 33 | settling_velocity | law, sphericity, diameter, rho_particle, rho_fluid, mu, g |
| 34 | terminal_reynolds_number | law, sphericity, ar, re_max |
| 35 | terminal_velocity | law, sphericity, diameter, rho_particle, rho_fluid, mu, g, re_max |
