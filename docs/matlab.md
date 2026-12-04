# MATLAB and Octave binding

## Status

The `ricemath.fluidparticles` functions bind the Rust core through the C library
and one MEX gateway. The binding and Octave package are not published. No File
Exchange upload or binary distribution is provided. The gate builds and tests
Octave; MATLAB requires an owner's MATLAB licence and is not run by the gate.
The project licence is MIT OR Apache-2.0.

## Build with Octave

Requires Octave >= 8.0.0, its development tools (`mkoctfile`), a C compiler,
Rust/Cargo, and Python 3 for generated-file checks and the package function list.
From the repository root, the gate uses these Linux commands:

```sh
cargo build --offline --locked -j 2 --release -p ricemath-fluid-particles-capi
mkdir -p target/matlab
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_fluid_particles_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_fluidparticles_mex.mex
```

In Octave, still at the repository root:

```octave
root = pwd();
addpath(fullfile(root, 'matlab/src'), fullfile(root, 'matlab/generated'), ...
        fullfile(root, 'target/matlab'));
eval(fileread('matlab/examples/example.m'));
addpath(fullfile(root, 'matlab/pkg'));
out_dir = tempname();
archive = build_pkg(out_dir, fullfile(root, 'target/matlab/ricemath_fluidparticles_mex.mex'));
pkg('install', '-local', archive);
pkg('load', 'ricemath-fluidparticles');
ricemath.fluidparticles.stokes_drag_coefficient(0.5)
```

`build_pkg(out_dir, mex_file)` stages all files under `out_dir` and returns
`ricemath-fluidparticles-0.1.0.tar.gz`. It rejects output folders inside this
checkout, including symlinks into it. The archive contains the wrappers,
MATLAB helper sources, prebuilt MEX gateway, DESCRIPTION, an INDEX generated
from `tools/matlab/gen_mex.py --list`, and both licence files. COPYING supplies
the MIT licence; LICENSE-APACHE supplies the alternative Apache-2.0 terms.
Staging is removed on success or failure. The archive and output folder remain.
Build on the target host: this binary package requires a compatible Octave MEX
ABI, operating system and architecture. It does not compile code at install time.

For package-only use in a fresh Octave session, run `pkg load
ricemath-fluidparticles`; checkout `addpath` commands are unnecessary. Unload
and uninstall with `pkg('unload', 'ricemath-fluidparticles')` and
`pkg('uninstall', '-local', 'ricemath-fluidparticles')`.
The package test uses a temporary prefix and package list in a child Octave with
a temporary configuration directory; it loads only installed wrappers and MEX,
then uninstalls and removes its temporary folders with `onCleanup`.

## Build with MATLAB

Build the C static library with the Cargo command above. With MATLAB at the
repository root, the corresponding Linux MEX command is:

```octave
mex('-R2018a', '-Icapi/include', '-Imatlab/src', '-Imatlab/generated', ...
    'matlab/src/mex_core.c', 'target/release/libricemath_fluid_particles_capi.a', ...
    '-ldl', '-lpthread', '-lm', '-outdir', 'target/matlab', ...
    '-output', 'ricemath_fluidparticles_mex');
addpath(fullfile(pwd, 'matlab/src'), fullfile(pwd, 'matlab/generated'), ...
        fullfile(pwd, 'target/matlab'));
```

Create `target/matlab` first. Other platforms need their native library names
and linker flags. Use `addpath` for MATLAB; `build_pkg` and `pkg install` are
Octave tools. No MATLAB licence is available to the gate. Per owner decision
D54, MATLAB `checkcode` and a native MATLAB build are owner steps; no MATLAB
execution result is claimed here.

## API

Use the prefix `ricemath.fluidparticles.` for every MATLAB call in the table.
C names are complete f64 exports; append `_f32` for the single-precision twin.
Each numerical function returns an array `out`, not a result struct. `version`
returns a character row vector. SI result units appear below; `1` means
 dimensionless. Arguments use consistent units per call; see [the C API](c-api.md)
and `spec/` for their units, input domains and correlation ranges.

Inputs are real, full numeric or logical arrays. Scalars broadcast; all
non-scalar inputs must have exactly the same shape, which the result keeps.
Empty arrays return empty arrays. Without a `single` input the calculation is
f64 and the result is `double`. If any numerical input is `single`, all floating
inputs are rounded to f32 before the core call, and the result is `single`.
Integer and logical inputs otherwise convert to double. Complex, sparse and
non-numeric inputs are rejected.

| C export (f64) | MATLAB call (prefix omitted) | Arguments in order | Result / fields |
|---|---|---|---|
| `rm_fluidparticles_almedeij_drag_coefficient` | `almedeij_drag_coefficient(re)` | `re` | out: 1; err: see below |
| `rm_fluidparticles_archimedes_number` | `archimedes_number(diameter, rho_particle, rho_fluid, mu, g)` | `diameter, rho_particle, rho_fluid, mu, g` | out: see the C header; err: see below |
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
| `rm_fluidparticles_richardson_zaki_exponent` | `richardson_zaki_exponent(re, wall_ratio)` | `re, wall_ratio` | out: 1; err: see below |
| `rm_fluidparticles_rouse_drag_coefficient` | `rouse_drag_coefficient(re)` | `re` | out: see the C header; err: see below |
| `rm_fluidparticles_rowe_exponent` | `rowe_exponent(re)` | `re` | out: 1; err: see below |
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
| `rm_fluidparticles_tran_cong_drag_coefficient` | `tran_cong_drag_coefficient(re, diameter_ratio, circularity)` | `re, diameter_ratio, circularity` | out: 1; err: see below |
| `rm_fluidparticles_version` | `version()` | none | char row vector |
| `rm_fluidparticles_wen_yu_minimum_fluidization_reynolds` | `wen_yu_minimum_fluidization_reynolds(ar)` | `ar` | out: 1; err: see below |
| `rm_fluidparticles_wen_yu_voidage_inertial` | `wen_yu_voidage_inertial(sphericity)` | `sphericity` | out: 1; err: see below |
| `rm_fluidparticles_wen_yu_voidage_viscous` | `wen_yu_voidage_viscous(sphericity)` | `sphericity` | out: 1; err: see below |

### Output forms and errors

`out = ricemath.fluidparticles.<function>(...)` returns the value or throws
`ricemath:fluidparticles:<kind>`, with the Rust error text as its message.
`[out, err] = ricemath.fluidparticles.<function>(...)` returns `err = []` on
success; on a C-library error it returns `out = []` and this detail struct:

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

The current core errors carry no numeric payloads. Status encodes the kind in
its low byte and, when known, the C argument position in its high bits; see the
[C error details](c-api.md#status-and-caller-owned-details). Failed array calls
return no partial result. Calls hold no shared error state.

Core error identifiers use the suffixes `invalid_input`, `out_of_range`,
`no_value`, `no_convergence`, `null_pointer`, `panic`, and `unknown_error`.
Binding misuse still throws in either output form: `invalid_argument` for an
invalid input type or argument count, `size_mismatch` for incompatible shapes,
and `unknown_function` for an unknown gateway name. All use the prefix
`ricemath:fluidparticles:`. `version()` accepts one output and has no error form.

`terminal_reynolds_number(drag, ar, re_max)` and
`terminal_velocity(drag, diameter, rho_particle, rho_fluid, mu, g, re_max)`
accept a function handle `drag(re)` returning a real scalar drag coefficient.
The C `ctx` pointer is managed by the gateway and is not a MATLAB argument.
Choose `re_max` within the callback's valid correlation range. Exceptions in a
callback are rethrown after returning from C, even with two outputs. A callback
returning an invalid type throws `ricemath:fluidparticles:callback_error`.

`drag_coefficient` and `settling_velocity` take a numeric `law` code and
`sphericity`, in C order. The codes are 0 Stokes, 1 Oseen, 2 Schiller-Naumann,
3 Clift-Gauvin, 4 Haider-Levenspiel sphere, 5 Morrison, 6 Cheng,
7 Khan-Richardson, 8 Swamee-Ojha, 9 Rouse, 10 Haider-Levenspiel shape,
11 Ganser. Codes 0 through 9 ignore sphericity. See the C API for shape limits.

The C status helpers `rm_fluidparticles_error_kind` and
`rm_fluidparticles_error_kind_name` have no public MATLAB wrappers; use the
returned `status` and `kind_name` fields instead. The numerical list comes from
`python3 -I tools/matlab/gen_mex.py --list`; it excludes these helpers and
`version`, which is documented separately above.

## Bits

The wrapper contains no replacement formulas. Each element calls the Rust
core through C, using `libm` for transcendental math. The f64 result is returned
unchanged; the f32 result is widened exactly through the gateway then restored
to `single`. The gate compares both precisions bit for bit with the native Rust
results over the generated fixtures, including callback solves and error codes,
fields and reasons. Input conversion follows the precision rules above.

## Lint and tests

Run `nice -n 10 tools/gate.sh` from the checkout. Its last line must be
`GATE GREEN`. MATLAB steps check generated files, run `mh_style`, `mh_lint`,
and `mh_metric --ci` over `matlab/`, lint the MEX C gateway, build the MEX with
`mkoctfile --mex`, and run every `matlab/tests/test_*.m` through
`matlab/tests/run_tests.m`. The fixture replay reads the native results supplied
through `RICEMATH_FLUID_PARTICLES_RESULTS` by the gate. No fixture is typed by
hand. The documentation test compares the script below and its captured output
exactly; an output mismatch names the line. It also checks every generated API
name. Package tests install, load, call, unload and uninstall in temporary folders.

Generated wrappers come from `tools/matlab/gen_mex.py`; never edit them by hand.
For a justified MATLAB lint exception use `%| pragma Justify(mh_metric,
"<metric>", "<reason>");` on one line, or `% mh:ignore_style -- <reason>`.
The owner runs MATLAB `checkcode` separately (D54).

## Example

The checked script is [matlab/examples/example.m](../matlab/examples/example.m).
It uses five modules and both output forms, with `%.12g` formatting.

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
