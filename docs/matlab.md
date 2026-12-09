# MATLAB and Octave binding

## Status

`ricemath.fluidparticles` calls the Rust core through the C library and one MEX gateway. The binding and package are not published. Licence: MIT OR Apache-2.0. The gate tests Octave; MATLAB build and `checkcode` require the owner's licence (D54).

## Build with Octave

Requires Octave >= 8.0.0, `mkoctfile`, a C compiler, Rust/Cargo and Python 3. From the repository root, use the gate's Linux commands:

```sh
cargo build --offline --locked -j 2 --release -p ricemath-fluid-particles-capi
mkdir -p target/matlab
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_fluid_particles_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_fluidparticles_mex.mex
```

Then in Octave at the repository root:

```octave
root = pwd();
addpath(fullfile(root, 'matlab/src'), fullfile(root, 'matlab/generated'), ...
        fullfile(root, 'target/matlab'));
addpath(fullfile(root, 'matlab/pkg'));
archive = build_pkg(tempname(), fullfile(root, 'target/matlab/ricemath_fluidparticles_mex.mex'));
pkg('install', '-local', archive);
pkg('load', 'ricemath-fluidparticles');
ricemath.fluidparticles.stokes_drag_coefficient(0.5)
```

`build_pkg(out_dir, mex_file)` stages outside the checkout and returns `ricemath-fluidparticles-0.1.1.tar.gz`. It rejects paths and symlinks into the checkout, removes staging, and retains the archive. The package contains helper sources, wrappers, the MEX file, DESCRIPTION, INDEX from `tools/matlab/gen_mex.py --list`, LICENSE-MIT, LICENSE-APACHE and MIT COPYING. Build for the installing host's Octave MEX ABI, OS and architecture; installation does not compile code.
For installed use, start a fresh Octave session and run `pkg load ricemath-fluidparticles`. Unload and uninstall with `pkg('unload', 'ricemath-fluidparticles')` and `pkg('uninstall', '-local', 'ricemath-fluidparticles')`.

## Build with MATLAB

Build the static library and create `target/matlab` as above. In MATLAB at the repository root, use this Linux command; other platforms need native linker flags:

```octave
mex('-R2018a', '-Icapi/include', '-Imatlab/src', '-Imatlab/generated', ...
    'matlab/src/mex_core.c', 'target/release/libricemath_fluid_particles_capi.a', ...
    '-ldl', '-lpthread', '-lm', '-outdir', 'target/matlab', ...
    '-output', 'ricemath_fluidparticles_mex');
addpath(fullfile(pwd, 'matlab/src'), fullfile(pwd, 'matlab/generated'), ...
        fullfile(pwd, 'target/matlab'));
```

MATLAB uses `addpath`; packaging is Octave-only. No MATLAB licence is available to the gate: native MATLAB build and `checkcode` remain untested owner steps (D54).

## API

Prefix MATLAB calls with `ricemath.fluidparticles.`; append `_f32` to C f64 names for single precision. Numerical results are arrays `out`; `version` returns a char row vector. SI units appear below; `1` means dimensionless. Use consistent units; domains and ranges are in [the C API](c-api.md) and `spec/`.
Inputs are real, full numeric or logical arrays. Scalars broadcast; non-scalars must share exactly one shape, preserved by the result. Empty arrays return empty arrays. Any `single` input selects f32 for all floating inputs and a `single` result; otherwise inputs (including integer/logical) and results use double. Complex, sparse and non-numeric inputs are rejected.

| C export (f64) | MATLAB call (prefix omitted) | Arguments in order | Result / fields |
|---|---|---|---|
| `rm_fluidparticles_almedeij_drag_coefficient` | `almedeij_drag_coefficient(re)` | `re` | out: 1; err: see below |
| `rm_fluidparticles_archimedes_number` | `archimedes_number(diameter, rho_particle, rho_fluid, mu, g)` | `diameter, rho_particle, rho_fluid, mu, g` | out: see the C header; err: see below |
| `rm_fluidparticles_babu_minimum_fluidization_reynolds` | `babu_minimum_fluidization_reynolds(ar)` | `ar` | out: 1; err: see below |
| `rm_fluidparticles_bed_height_at_voidage` | `bed_height_at_voidage(height0, voidage0, voidage)` | `height0, voidage0, voidage` | out: m; err: see below |
| `rm_fluidparticles_ceylan_drag_coefficient` | `ceylan_drag_coefficient(re)` | `re` | out: 1; err: see below |
| `rm_fluidparticles_cheng_drag_coefficient` | `cheng_drag_coefficient(re)` | `re` | out: see the C header; err: see below |
| `rm_fluidparticles_chitester_minimum_fluidization_reynolds` | `chitester_minimum_fluidization_reynolds(ar)` | `ar` | out: 1; err: see below |
| `rm_fluidparticles_clift_gauvin_drag_coefficient` | `clift_gauvin_drag_coefficient(re)` | `re` | out: see the C header; err: see below |
| `rm_fluidparticles_di_felice_wall_factor` | `di_felice_wall_factor(re, wall_ratio)` | `re, wall_ratio` | out: 1; err: see below |
| `rm_fluidparticles_dimensionless_diameter` | `dimensionless_diameter(diameter, rho_particle, rho_fluid, mu, g)` | `diameter, rho_particle, rho_fluid, mu, g` | out: 1; err: see below |
| `rm_fluidparticles_dimensionless_velocity` | `dimensionless_velocity(velocity, rho_particle, rho_fluid, mu, g)` | `velocity, rho_particle, rho_fluid, mu, g` | out: 1; err: see below |
| `rm_fluidparticles_drag_coefficient` | `drag_coefficient(law, sphericity, re)` | `law, sphericity, re` | out: 1; err: see below |
| `rm_fluidparticles_engelund_hansen_drag_coefficient` | `engelund_hansen_drag_coefficient(re)` | `re` | out: 1; err: see below |
| `rm_fluidparticles_ergun_minimum_fluidization_reynolds` | `ergun_minimum_fluidization_reynolds(ar, voidage, sphericity)` | `ar, voidage, sphericity` | out: 1; err: see below |
| `rm_fluidparticles_ergun_pressure_gradient` | `ergun_pressure_gradient(diameter, voidage, velocity, rho_fluid, mu)` | `diameter, voidage, velocity, rho_fluid, mu` | out: Pa/m; err: see below |
| `rm_fluidparticles_ergun_superficial_velocity` | `ergun_superficial_velocity(diameter, voidage, gradient, rho_fluid, mu)` | `diameter, voidage, gradient, rho_fluid, mu` | out: m/s; err: see below |
| `rm_fluidparticles_expanded_bed_voidage` | `expanded_bed_voidage(velocity, v_terminal, n)` | `velocity, v_terminal, n` | out: 1; err: see below |
| `rm_fluidparticles_ferguson_church_dimensionless_velocity` | `ferguson_church_dimensionless_velocity(d_star, c1, c2)` | `d_star, c1, c2` | out: 1; err: see below |
| `rm_fluidparticles_fluidized_bed_pressure_drop` | `fluidized_bed_pressure_drop(height, voidage, rho_particle, rho_fluid, g)` | `height, voidage, rho_particle, rho_fluid, g` | out: Pa; err: see below |
| `rm_fluidparticles_francis_wall_factor` | `francis_wall_factor(wall_ratio)` | `wall_ratio` | out: 1; err: see below |
| `rm_fluidparticles_ganser_drag_coefficient` | `ganser_drag_coefficient(re, sphericity)` | `re, sphericity` | out: see the C header; err: see below |
| `rm_fluidparticles_garside_al_dibouni_exponent` | `garside_al_dibouni_exponent(re)` | `re` | out: 1; err: see below |
| `rm_fluidparticles_grace_minimum_fluidization_reynolds` | `grace_minimum_fluidization_reynolds(ar)` | `ar` | out: 1; err: see below |
| `rm_fluidparticles_graf_drag_coefficient` | `graf_drag_coefficient(re)` | `re` | out: 1; err: see below |
| `rm_fluidparticles_haberman_sayre_wall_factor` | `haberman_sayre_wall_factor(wall_ratio)` | `wall_ratio` | out: 1; err: see below |
| `rm_fluidparticles_hadamard_rybczynski_drag_coefficient` | `hadamard_rybczynski_drag_coefficient(re, viscosity_ratio)` | `re, viscosity_ratio` | out: 1; err: see below |
| `rm_fluidparticles_hadamard_rybczynski_factor` | `hadamard_rybczynski_factor(viscosity_ratio)` | `viscosity_ratio` | out: 1; err: see below |
| `rm_fluidparticles_hadamard_rybczynski_terminal_velocity` | `hadamard_rybczynski_terminal_velocity(diameter, rho_particle, rho_fluid, mu, mu_particle, g)` | `diameter, rho_particle, rho_fluid, mu, mu_particle, g` | out: m/s; err: see below |
| `rm_fluidparticles_haider_levenspiel_drag_coefficient` | `haider_levenspiel_drag_coefficient(re)` | `re` | out: see the C header; err: see below |
| `rm_fluidparticles_haider_levenspiel_shape_drag_coefficient` | `haider_levenspiel_shape_drag_coefficient(re, sphericity)` | `re, sphericity` | out: see the C header; err: see below |
| `rm_fluidparticles_hindered_settling_velocity` | `hindered_settling_velocity(v_terminal, voidage, n)` | `v_terminal, voidage, n` | out: m/s; err: see below |
| `rm_fluidparticles_holzer_sommerfeld_drag_coefficient` | `holzer_sommerfeld_drag_coefficient(re, sphericity, crosswise_sphericity)` | `re, sphericity, crosswise_sphericity` | out: 1; err: see below |
| `rm_fluidparticles_khan_richardson_drag_coefficient` | `khan_richardson_drag_coefficient(re)` | `re` | out: see the C header; err: see below |
| `rm_fluidparticles_kozeny_carman_pressure_gradient` | `kozeny_carman_pressure_gradient(diameter, voidage, velocity, rho_fluid, mu)` | `diameter, voidage, velocity, rho_fluid, mu` | out: Pa/m; err: see below |
| `rm_fluidparticles_kta_pressure_gradient` | `kta_pressure_gradient(diameter, voidage, velocity, rho_fluid, mu)` | `diameter, voidage, velocity, rho_fluid, mu` | out: Pa/m; err: see below |
| `rm_fluidparticles_mikhailov_freire_drag_coefficient` | `mikhailov_freire_drag_coefficient(re)` | `re` | out: 1; err: see below |
| `rm_fluidparticles_morrison_drag_coefficient` | `morrison_drag_coefficient(re)` | `re` | out: see the C header; err: see below |
| `rm_fluidparticles_munroe_wall_factor` | `munroe_wall_factor(wall_ratio)` | `wall_ratio` | out: 1; err: see below |
| `rm_fluidparticles_oseen_drag_coefficient` | `oseen_drag_coefficient(re)` | `re` | out: see the C header; err: see below |
| `rm_fluidparticles_packed_bed_reynolds_number` | `packed_bed_reynolds_number(velocity, diameter, rho_fluid, mu, voidage)` | `velocity, diameter, rho_fluid, mu, voidage` | out: see the C header; err: see below |
| `rm_fluidparticles_particle_reynolds_number` | `particle_reynolds_number(velocity, diameter, rho_fluid, mu)` | `velocity, diameter, rho_fluid, mu` | out: see the C header; err: see below |
| `rm_fluidparticles_richardson_minimum_fluidization_reynolds` | `richardson_minimum_fluidization_reynolds(ar)` | `ar` | out: 1; err: see below |
| `rm_fluidparticles_richardson_zaki_exponent` | `richardson_zaki_exponent(re, wall_ratio)` | `re, wall_ratio` | out: 1; err: see below |
| `rm_fluidparticles_rouse_drag_coefficient` | `rouse_drag_coefficient(re)` | `re` | out: see the C header; err: see below |
| `rm_fluidparticles_rowe_exponent` | `rowe_exponent(re)` | `re` | out: 1; err: see below |
| `rm_fluidparticles_saxena_vogel_minimum_fluidization_reynolds` | `saxena_vogel_minimum_fluidization_reynolds(ar)` | `ar` | out: 1; err: see below |
| `rm_fluidparticles_schiller_naumann_drag_coefficient` | `schiller_naumann_drag_coefficient(re)` | `re` | out: see the C header; err: see below |
| `rm_fluidparticles_settling_velocity` | `settling_velocity(law, sphericity, diameter, rho_particle, rho_fluid, mu, g)` | `law, sphericity, diameter, rho_particle, rho_fluid, mu, g` | out: m/s; err: see below |
| `rm_fluidparticles_stokes_drag_coefficient` | `stokes_drag_coefficient(re)` | `re` | out: see the C header; err: see below |
| `rm_fluidparticles_stokes_number` | `stokes_number(velocity, diameter, rho_particle, mu, length)` | `velocity, diameter, rho_particle, mu, length` | out: 1; err: see below |
| `rm_fluidparticles_stokes_relaxation_time` | `stokes_relaxation_time(diameter, rho_particle, mu)` | `diameter, rho_particle, mu` | out: s; err: see below |
| `rm_fluidparticles_stokes_terminal_velocity` | `stokes_terminal_velocity(diameter, rho_particle, rho_fluid, mu, g)` | `diameter, rho_particle, rho_fluid, mu, g` | out: m/s; err: see below |
| `rm_fluidparticles_stokes_transient_distance` | `stokes_transient_distance(time, tau, v0, v_terminal)` | `time, tau, v0, v_terminal` | out: m; err: see below |
| `rm_fluidparticles_stokes_transient_velocity` | `stokes_transient_velocity(time, tau, v0, v_terminal)` | `time, tau, v0, v_terminal` | out: m/s; err: see below |
| `rm_fluidparticles_swamee_ojha_drag_coefficient` | `swamee_ojha_drag_coefficient(re)` | `re` | out: see the C header; err: see below |
| `rm_fluidparticles_terminal_reynolds_number` | `terminal_reynolds_number(drag, ar, re_max)` | `drag, ar, re_max` | out: 1; err: see below |
| `rm_fluidparticles_terminal_velocity` | `terminal_velocity(drag, diameter, rho_particle, rho_fluid, mu, g, re_max)` | `drag, diameter, rho_particle, rho_fluid, mu, g, re_max` | out: m/s; err: see below |
| `rm_fluidparticles_thonglimp_minimum_fluidization_reynolds` | `thonglimp_minimum_fluidization_reynolds(ar)` | `ar` | out: 1; err: see below |
| `rm_fluidparticles_tran_cong_drag_coefficient` | `tran_cong_drag_coefficient(re, diameter_ratio, circularity)` | `re, diameter_ratio, circularity` | out: 1; err: see below |
| `rm_fluidparticles_version` | `version()` | none | char row vector |
| `rm_fluidparticles_wen_yu_minimum_fluidization_reynolds` | `wen_yu_minimum_fluidization_reynolds(ar)` | `ar` | out: 1; err: see below |
| `rm_fluidparticles_wen_yu_voidage_inertial` | `wen_yu_voidage_inertial(sphericity)` | `sphericity` | out: 1; err: see below |
| `rm_fluidparticles_wen_yu_voidage_viscous` | `wen_yu_voidage_viscous(sphericity)` | `sphericity` | out: 1; err: see below |

### Output forms and errors

`out = ricemath.fluidparticles.<function>(...)` returns the value or throws `ricemath:fluidparticles:<kind>`, with the Rust error text as its message. `[out, err] = ricemath.fluidparticles.<function>(...)` returns `err = []` on success; on a C-library error it returns `out = []` and this detail struct:

| Field | Meaning |
|---|---|
| `status`, `code` | C status code; both equal |
| `kind_name` | C error kind name |
| `set` | Presence mask for optional numeric fields |
| `field` | Core input name, possibly empty |
| `reason` | Core error reason |
| `message` | Complete rendered Rust error text |
| `expected`, `found`, `index` | uint64 fields, present only when their mask bits are set |
| `expected_value`, `found_value` | double fields, present only when their mask bits are set |

The current core errors carry no numeric payloads. Status encodes the kind in its low byte and, when known, the C argument position in its high bits; see the [C error details](c-api.md#status-and-caller-owned-details). Failed array calls return no partial result. Calls hold no shared error state.

Core error identifiers use the suffixes `invalid_input`, `out_of_range`, `no_value`, `no_convergence`, `null_pointer`, `panic`, and `unknown_error`. Binding misuse still throws in either output form: `invalid_argument` for an invalid input type or argument count, `size_mismatch` for incompatible shapes, and `unknown_function` for an unknown gateway name. All use the prefix `ricemath:fluidparticles:`. `version()` accepts one output and has no error form.

`terminal_reynolds_number(drag, ar, re_max)` and `terminal_velocity(drag, diameter, rho_particle, rho_fluid, mu, g, re_max)` accept a function handle `drag(re)` returning a real scalar drag coefficient. The C `ctx` pointer is managed by the gateway and is not a MATLAB argument. Choose `re_max` within the callback's valid correlation range. Exceptions in a callback are rethrown after returning from C, even with two outputs. A callback returning an invalid type throws `ricemath:fluidparticles:callback_error`.

`drag_coefficient` and `settling_velocity` take a numeric `law` code and `sphericity`, in C order. The codes are 0 Stokes, 1 Oseen, 2 Schiller-Naumann, 3 Clift-Gauvin, 4 Haider-Levenspiel sphere, 5 Morrison, 6 Cheng, 7 Khan-Richardson, 8 Swamee-Ojha, 9 Rouse, 10 Haider-Levenspiel shape, 11 Ganser. Codes 0 through 9 ignore sphericity. See the C API for shape limits.

The C status helpers `rm_fluidparticles_error_kind` and `rm_fluidparticles_error_kind_name` have no public MATLAB wrappers; use the returned `status` and `kind_name` fields instead. The numerical list comes from `python3 -I tools/matlab/gen_mex.py --list`; it excludes these helpers and `version`, which is documented separately above.

## Bits

Each element calls the Rust core through C and `libm`, with no replacement formulas. The gateway preserves f64 bits and widens f32 exactly before restoring `single`. Generated-fixture replay checks both precisions against native Rust results, including callback solves, error codes, fields and reasons.

## Lint and tests

Run `nice -n 10 tools/gate.sh`; the last line must be `GATE GREEN`. MATLAB steps check generated files; run miss_hit `mh_style`, `mh_lint` and `mh_metric --ci`; lint the C gateway; build with `mkoctfile --mex`; and run every `matlab/tests/test_*.m` through `matlab/tests/run_tests.m`. Replay uses native results supplied via `RICEMATH_FLUID_PARTICLES_RESULTS`; never type fixtures by hand.
`test_docs.m` compares the script and output below, names mismatching output lines, and checks every generated API name. `test_pkg.m` installs, loads, calls and uninstalls with temporary prefix, list and configuration folders in a child Octave; `onCleanup` removes temporary folders.
Generated wrappers come from `tools/matlab/gen_mex.py`; never edit them by hand. Justified exceptions use `%| pragma Justify(mh_metric, "<metric>", "<reason>");` or `% mh:ignore_style -- <reason>`. MATLAB `checkcode` is an owner step (D54).

## Example

[matlab/examples/example.m](../matlab/examples/example.m) checks five modules and both output forms with `%.12g` formatting:

```matlab
% Example of the MATLAB and Octave binding; units are SI.
% Copyright (c) 2026 Kevin J. Rice
fprintf('Particle Reynolds number: %.12g\n', ...
        ricemath.fluidparticles.particle_reynolds_number(0.01, 1e-4, 1000, 1e-3));
fprintf('Stokes Cd (single): %.12g\n', ...
        ricemath.fluidparticles.stokes_drag_coefficient(single(0.5)));
fprintf('Settling velocity: %.12g m/s\n', ...
        ricemath.fluidparticles.settling_velocity(2, 1, 1e-4, 2650, 1000, 1e-3, 9.81));
fprintf('Ergun pressure gradient: %.12g Pa/m\n', ...
        ricemath.fluidparticles.ergun_pressure_gradient(0.001, 0.4, 0.01, 1000, 0.001));
fprintf('Wen-Yu minimum fluidization Re: %.12g\n', ...
        ricemath.fluidparticles.wen_yu_minimum_fluidization_reynolds(100));
[result, err] = ricemath.fluidparticles.stokes_drag_coefficient(0);
fprintf('Error (empty result %d): %s; status %.12g\n', isempty(result), err.message, err.status);
```

<!-- expected output of matlab/examples/example.m -->
```text
Particle Reynolds number: 1
Stokes Cd (single): 48
Settling velocity: 0.00796963582293 m/s
Ergun pressure gradient: 10078.125 Pa/m
Wen-Yu minimum fluidization Re: 0.0604798544097
Error (empty result 1): invalid input re: must be greater than 0; status 257
```
