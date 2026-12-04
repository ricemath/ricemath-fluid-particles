# C library

`capi/` is a thin C layer over the Rust crate. It has no formulas of its own:
each successful result has the bits of the corresponding Rust result in the same
precision. Calls keep no state. The library is not published.

## Build and link

Build the static and shared libraries from the repository root:

```sh
cargo build --release -p ricemath-fluid-particles-capi
```

The gate builds the no_std static library with this command, if the target is installed:

```sh
cargo rustc --offline --locked -j 2 --release -p ricemath-fluid-particles-capi --lib --crate-type staticlib --no-default-features --target thumbv7em-none-eabihf -- -D warnings
```

That archive is `target/thumbv7em-none-eabihf/release/libricemath_fluid_particles_capi.a`.
It has a panic handler that loops; use it with a compatible embedded linker setup.
For Linux, compile `prog.c` with either library:

```sh
cc -std=c99 -I capi/include prog.c target/release/libricemath_fluid_particles_capi.a -ldl -lpthread -lm -o prog
./prog
cc -std=c99 -I capi/include prog.c -L target/release -lricemath_fluid_particles_capi -lm -o prog-shared
LD_LIBRARY_PATH=target/release ./prog-shared
```

The header `capi/include/ricemath_fluidparticles.h` is generated from the C layer;
do not edit it by hand. Regenerate it with the following command. The gate checks
that it matches the generator output.

```sh
python3 -I tools/gen_capi.py
```

## Names, arguments and units

`rm_fluidparticles_<function>` takes `double`; the same name with `_f32` takes
`float`. Scalar inputs follow the Rust function order, followed by `out`, then
an optional `rm_fluidparticles_error_detail *detail`. All 62 functions below
return an `int32_t` status and write the result through `out` on success.
The three helpers `rm_fluidparticles_error_kind`,
`rm_fluidparticles_error_kind_name` and `rm_fluidparticles_version` have no detail argument.

`drag_coefficient` and `settling_velocity` replace the Rust enum with two inputs,
`int32_t law` and a floating point `sphericity`. Callback functions replace the
Rust closure with `drag, ctx`. The generated header is the exact declaration of
every call.

Use one consistent unit system per call. In the table, `1` means dimensionless;
SI inputs are diameter in m, density (`rho_particle`, `rho_fluid`) in kg/m³,
dynamic viscosity `mu` in Pa s, gravity `g` in m/s², velocities in m/s, time and
`tau` in s, and pressure `gradient` in Pa/m. `re`, `ar`, `voidage`, `sphericity`,
`wall_ratio`, `n` and `re_max` are dimensionless. `v0` is the initial velocity.
See the Rust module docs and `spec/` for each input domain and correlation range;
an out-of-range input returns an error rather than an extrapolation.

The table omits the common C prefix, precision suffix, `out` and `detail`.

| Module | Function | Inputs in C order | Result unit (SI) |
|---|---|---|---|
| numbers | particle_reynolds_number | velocity, diameter, rho_fluid, mu | 1 |
| numbers | packed_bed_reynolds_number | velocity, diameter, rho_fluid, mu, voidage | 1 |
| numbers | archimedes_number | diameter, rho_particle, rho_fluid, mu, g | 1 |
| drag_basic | stokes_drag_coefficient | re | 1 |
| drag_basic | oseen_drag_coefficient | re | 1 |
| drag_basic | schiller_naumann_drag_coefficient | re | 1 |
| drag_curve | clift_gauvin_drag_coefficient | re | 1 |
| drag_curve | haider_levenspiel_drag_coefficient | re | 1 |
| drag_curve | morrison_drag_coefficient | re | 1 |
| drag_curve | almedeij_drag_coefficient | re | 1 |
| drag_curve | ceylan_drag_coefficient | re | 1 |
| drag_simple | cheng_drag_coefficient | re | 1 |
| drag_simple | khan_richardson_drag_coefficient | re | 1 |
| drag_simple | swamee_ojha_drag_coefficient | re | 1 |
| drag_simple | rouse_drag_coefficient | re | 1 |
| drag_simple | engelund_hansen_drag_coefficient | re | 1 |
| drag_simple | graf_drag_coefficient | re | 1 |
| drag_simple | mikhailov_freire_drag_coefficient | re | 1 |
| drag_shape | haider_levenspiel_shape_drag_coefficient | re, sphericity | 1 |
| drag_shape | ganser_drag_coefficient | re, sphericity | 1 |
| terminal | terminal_reynolds_number | drag, ctx, ar, re_max | 1 |
| terminal | terminal_velocity | drag, ctx, diameter, rho_particle, rho_fluid, mu, g, re_max | m/s |
| terminal | stokes_terminal_velocity | diameter, rho_particle, rho_fluid, mu, g | m/s |
| transient | stokes_relaxation_time | diameter, rho_particle, mu | s |
| transient | stokes_transient_velocity | time, tau, v0, v_terminal | m/s |
| transient | stokes_transient_distance | time, tau, v0, v_terminal | m |
| hindered | richardson_zaki_exponent | re, wall_ratio | 1 |
| hindered | garside_al_dibouni_exponent | re | 1 |
| hindered | rowe_exponent | re | 1 |
| hindered | hindered_settling_velocity | v_terminal, voidage, n | m/s |
| hindered | expanded_bed_voidage | velocity, v_terminal, n | 1 |
| packed_bed | ergun_pressure_gradient | diameter, voidage, velocity, rho_fluid, mu | Pa/m |
| packed_bed | kta_pressure_gradient | diameter, voidage, velocity, rho_fluid, mu | Pa/m |
| packed_bed | kozeny_carman_pressure_gradient | diameter, voidage, velocity, rho_fluid, mu | Pa/m |
| packed_bed | ergun_superficial_velocity | diameter, voidage, gradient, rho_fluid, mu | m/s |
| fluidization | ergun_minimum_fluidization_reynolds | ar, voidage, sphericity | 1 |
| fluidization | wen_yu_minimum_fluidization_reynolds | ar | 1 |
| fluidization | chitester_minimum_fluidization_reynolds | ar | 1 |
| fluidization | grace_minimum_fluidization_reynolds | ar | 1 |
| fluidization | wen_yu_voidage_inertial | sphericity | 1 |
| fluidization | wen_yu_voidage_viscous | sphericity | 1 |
| fluidization | fluidized_bed_pressure_drop | height, voidage, rho_particle, rho_fluid, g | Pa |
| fluidization | bed_height_at_voidage | height0, voidage0, voidage | m |
| fluidization | richardson_minimum_fluidization_reynolds | ar | 1 |
| fluidization | saxena_vogel_minimum_fluidization_reynolds | ar | 1 |
| fluidization | babu_minimum_fluidization_reynolds | ar | 1 |
| fluidization | thonglimp_minimum_fluidization_reynolds | ar | 1 |
| law | drag_coefficient | law, sphericity, re | 1 |
| law | settling_velocity | law, sphericity, diameter, rho_particle, rho_fluid, mu, g | m/s |
| hindered | francis_wall_factor | wall_ratio | 1 |
| hindered | haberman_sayre_wall_factor | wall_ratio | 1 |
| hindered | munroe_wall_factor | wall_ratio | 1 |
| hindered | di_felice_wall_factor | re, wall_ratio | 1 |
| numbers | dimensionless_diameter | diameter, rho_particle, rho_fluid, mu, g | 1 |
| numbers | dimensionless_velocity | velocity, rho_particle, rho_fluid, mu, g | 1 |
| numbers | stokes_number | velocity, diameter, rho_particle, mu, length | 1 |
| numbers | ferguson_church_dimensionless_velocity | d_star, c1, c2 | 1 |
| drag_shape | hadamard_rybczynski_factor | viscosity_ratio | 1 |
| drag_shape | hadamard_rybczynski_drag_coefficient | re, viscosity_ratio | 1 |
| drag_shape | hadamard_rybczynski_terminal_velocity | diameter, rho_particle, rho_fluid, mu, mu_particle, g | m/s |
| drag_shape | holzer_sommerfeld_drag_coefficient | re, sphericity, crosswise_sphericity | 1 |
| drag_shape | tran_cong_drag_coefficient | re, diameter_ratio, circularity | 1 |

## Drag laws and callbacks

Use the header constants `RM_FLUIDPARTICLES_LAW_` with these suffixes:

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

Codes 10 and 11 require finite `0 < sphericity <= 1`. Codes 0 to 9 ignore
`sphericity` (even NaN). Other law codes return kind 1 at position 0.

`rm_fluidparticles_drag_fn` is `double (*)(double re, void *ctx)`;
`rm_fluidparticles_drag_fn_f32` uses `float` for both floating point types.
The callback returns Cd; the library passes `ctx` unchanged and calls it on the
calling thread. Choose `re_max` within the callback's valid range. A non-finite
callback value gives kind 3 and reason `the drag callback gave a value that is not finite`.
The callback must not unwind across the C boundary (including a C++ exception or
Rust panic). A null callback gives kind 5.

## Status and caller-owned details

Zero means success. An error status is `kind + 256 * (position + 1)` when a C
argument position is known; positions start at zero and include `out`. With no
position the code is just `kind`. For an error, `(status >> 8) - 1` gives the
position or -1. `rm_fluidparticles_error_kind(status)` returns `status & 255`;
`rm_fluidparticles_error_kind_name(status)` returns the name in this table.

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

Other kinds have name `unknown`. These status and law codes are stable for the
.NET, Java, Perl and Ada bindings. `rm_fluidparticles_version()` returns the core
crate version. Returned strings are static and NUL-terminated: never free or
modify them.

`rm_fluidparticles_error_detail` has this layout (208 bytes on every target):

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

`code` equals the returned status. Numeric fields are valid only when their
`set` bits are set: `RM_FLUIDPARTICLES_DETAIL_EXPECTED` (1),
`RM_FLUIDPARTICLES_DETAIL_FOUND` (2), `RM_FLUIDPARTICLES_DETAIL_INDEX` (4),
`RM_FLUIDPARTICLES_DETAIL_EXPECTED_VALUE` (8), and
`RM_FLUIDPARTICLES_DETAIL_FOUND_VALUE` (16). No error in this version carries a
number, so `set` and all numeric payload fields are zero.

`field` gives the core input name; the status position gives the C argument.
For example, an `OutOfRange` on internally computed `ar` has no C position in
`terminal_velocity`, but still has field `ar`. `reason` preserves the core error
reason; a non-finite callback uses the reason stated above. Both arrays contain
NUL-terminated UTF-8 with zero-filled tails; text is truncated at a UTF-8 boundary
if necessary. Errors without a named input have an empty field.

`detail` may be NULL; this is never a null-pointer error. Otherwise it must be
aligned, writable and exclusive, with no overlap with another argument. Provide
one separate struct for each call in progress, including nested callback calls.
The function writes the whole detail once, without reading its prior contents.
After success the whole struct is zero, including its text arrays.

## Output, panic and thread rules

`out` must be non-null, aligned, writable and exclusive for one result of its
precision. On success the library writes it once. On error it leaves it unchanged;
a null output gives kind 5 with field `out`. Invalid non-null pointers and overlap
are caller errors that the library cannot check. Calls check null pointers before
the core operation, write output on success, then write details before returning.

With the default `std` feature, internal Rust panics are caught and return kind 6.
The no_std static library's panic handler loops instead. Callbacks must obey the
no-unwind rule in either build. There is no stored error state. Independent calls
may run concurrently with separate output and detail storage; synchronize any
shared callback context yourself.

## Example

[`capi/examples/example.c`](../capi/examples/example.c) is a C99 program for a sand
grain in water: diameter 1e-4 m, particle density 2650 kg/m³, water density
1000 kg/m³, viscosity 1e-3 Pa s and gravity 9.81 m/s². It shows a law selection,
a callback, both precisions and caller-owned error details. The gate compiles it
with the static and shared libraries and compares both outputs with this block.

<!-- expected output of capi/examples/example.c -->
```text
Stokes Cd: 48
Archimedes number: 16.1865
Settling velocity: 0.00796963582293183 m/s
Stokes terminal velocity: 0.0089925 m/s
Callback terminal velocity: 0.00796963582293183 m/s
Ergun pressure gradient: 10078.125 Pa/m
Settling velocity f32: 0.00796964 m/s
Stokes at Re=2: status=258 kind=2 name=out_of_range position=0 field=re reason=above the upper end of the stated range of the correlation
```
