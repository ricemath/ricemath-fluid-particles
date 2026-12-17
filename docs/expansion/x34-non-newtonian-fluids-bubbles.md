# X34: non-Newtonian fluids, bubbles and drops, random-bed voidage, Basset force, trajectory

For the later tasks that port these functions to other languages.

## Search result (2026-12-15)

| Item in the task | Before this work | Now |
|---|---|---|
| Non-Newtonian fluids | missing | built (power law; gravity yield number) |
| Bubbles and drops beyond Hadamard-Rybczynski | missing (only Hadamard-Rybczynski in `drag_shape`) | built |
| Random-bed voidage | missing (`fluidization` and `hindered` only had the voidage of expanded or fluidized beds) | built |
| Basset force | missing (`transient` states it has none) | built |
| Trajectory integration | missing (only the closed Stokes form in `transient`) | built |

`PLAN.md` lists some of these as out of scope for release 0.1. The owner request of 2026-12-15 asks
for them.

## New public functions

Rust crate only, generic over `T: Float`; every one returns `Result<_, Error>`. They are reached
through their modules; none is re-exported at the crate root. SI units.

```text
non_newtonian
  power_law_particle_reynolds_number(velocity, diameter, rho_fluid, consistency, flow_index)
  power_law_drag_coefficient_amu(re, flow_index)          // re <= 1, 0.1 <= n <= 1
  power_law_drag_coefficient_kmy(re, flow_index)          // the same range
  power_law_terminal_velocity_amu(diameter, rho_particle, rho_fluid, consistency, flow_index, g)
  power_law_terminal_velocity_kmy(diameter, rho_particle, rho_fluid, consistency, flow_index, g)
  gravity_yield_number(yield_stress, diameter, rho_particle, rho_fluid, g)
fluid_particle
  eotvos_number(diameter, rho_particle, rho_fluid, surface_tension, g)
  morton_number(rho_particle, rho_fluid, mu, surface_tension, g)
  mendelson_bubble_velocity(diameter, rho_fluid, surface_tension, g)
  davies_taylor_bubble_velocity(curvature_radius, g)
  bubble_drag_coefficient_tomiyama_clean(re, eotvos)
  bubble_drag_coefficient_tomiyama_contaminated(re, eotvos)
  distorted_drag_coefficient_ishii_zuber(eotvos)
  grace_terminal_velocity(diameter, rho_particle, rho_fluid, mu, surface_tension, g)
random_bed
  random_bed_voidage_jeschar(diameter_ratio)              // 0 < d/D <= 0.5
  random_bed_voidage_dixon(diameter_ratio)                // 0 < d/D <= 0.5
particle_motion
  basset_history_force(relative_velocity: &[T], dt, diameter, rho_fluid, mu)
  particle_trajectory_step(state: [T; 4], sphere: SphereInFluid<T>, dt, drag_law) -> [x, y, vx, vy]
  struct SphereInFluid { diameter, rho_particle, rho_fluid, mu, g, fluid_velocity: [T; 2] }
```

## Sources and checking

- The formulas are the commonly quoted forms from the papers named in each module. No paper was
  read (the run was offline): `read: none`, locator `missing`. **A person must check the
  coefficients against the papers before release.** This includes the input ranges of Grace.
- The ranges `n` in `[0.1, 1]`, `Re <= 1` and `d/D <= 0.5` are limits chosen for the crate.
- Reference values: `tests/data/x34.tsv`, made by `tools/oracle/gen_x34.py` (mpmath at 70 digits;
  the Basset integral by quadrature; trajectories by scipy DOP853). The oracle shares no code with
  the crate, but it uses the same formulas, so it checks the arithmetic and not the transcription.
  One file serves `f64` and `f32` (`tests/x34.rs`).
- These modules have no `spec/*.yaml` file, like the other functions added after release 0.1.

## Left out, with the reason

| Left out | Reason |
|---|---|
| Power-law drag above `Re = 1` | the published fits differ and none could be read offline |
| Drag and terminal velocity in Bingham and Herschel-Bulkley fluids | the same |
| Critical value of the gravity yield number | published values disagree; the caller chooses |
| Shear-thickening fluids (`n > 1`) | outside the accepted range of both drag factors |
| Voidage of non-spherical or mixed-size random beds | needs tables or fits that could not be read offline |
| Basset force inside the trajectory step | it needs the whole velocity history; a coupled solver is a separate task |
| Window kernels for the history force, lift forces, turbulent dispersion | not named by the task |
| C, WebAssembly, Python and other bindings | the task asks for the Rust crate only |

## Go port

All 19 functions and `SphereInFluid` are ported to `go/` in Go style (for example `PowerLawDragCoefficientAMU`).
`go/x34_test.go` replays `tests/data/x34.tsv` for `float64` and `float32` with the tolerances of `tests/x34.rs`.

## C, WebAssembly and R

The 16 functions with number inputs are in the C ABI, the WebAssembly module (with its JavaScript
and TypeScript types) and the R package, in `f64` and `f32`. `basset_history_force` (a slice input)
and `particle_trajectory_step` (a state array, a struct and a drag law) are not exported to C,
WebAssembly or R.

## MATLAB, Octave and Excel

The same 16 functions are in MATLAB and Octave (`ricemath.fluidparticles`), in the Excel custom
functions (Office.js, namespace `FLUIDPARTICLES`) and in the XLL. `matlab/tests/test_replay.m`,
`excel/tests/x34.test.ts` and `excel-xll/tests/replay.c` check that they agree with Rust.
`basset_history_force` and `particle_trajectory_step` are not in MATLAB, Octave or Excel: these
parts call the C library or the WebAssembly module, which do not export the two functions.

## Ada and Perl

All 19 functions and `SphereInFluid` are ported to Ada in `ada/src/` (packages `Non_Newtonian`,
`Fluid_Particle`, `Random_Bed` and `Particle_Motion`, for `Float` and `Long_Float`).
`ada/tests/x34_tests.adb` replays `tests/data/x34.tsv` with the tolerances of `tests/x34.rs`.

Perl binds the C library, so it has the 16 functions of the C ABI, in `f64` and `f32`
(`perl/t/04-x34.t` replays their rows). Perl does not have `basset_history_force` or
`particle_trajectory_step`, because the C library does not export them.
