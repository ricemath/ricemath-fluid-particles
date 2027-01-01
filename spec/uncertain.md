# Optional Rust uncertainty API

`src/uncertain.rs` defines Measured, Uncertain, Warning, WarningKind, Unavailable,
Field, UncertainError (including Plain(Error)) and Propagated, using the owner-defined
private Measured fields and checked standard deviation. There is no allocation or dependency.

`fluid_particle::eotvos_number_u<T: Float>` takes five Measured<T> values in the
plain order: diameter, rho_particle, rho_fluid, surface_tension, g. It returns
Result<Uncertain<T>, UncertainError>. `eotvos_number_propagate<T: Float>` takes
values: [T; 5], std_dev: [T; 5], correlation: Option<[[T; 5]; 5]> and returns
Result<Propagated<T, 5>, UncertainError>.

Eotvos = g abs(rho_particle-rho_fluid) diameter^2 / surface_tension. Its gradient
is [2 E/d, sign(delta) g d^2/sigma, -sign(delta) g d^2/sigma, -E/sigma, E/g].
All five inputs are finite and positive. An interval leaving a positive range warns.
The density difference has no single derivative at zero; the difference's standard
deviation uses the full supplied covariance. A difference within twice that standard
deviation of zero is unavailable. At equality _propagate always fails; _u can ignore
exact density derivatives. Other exact inputs likewise do not require derivatives in _u.

The three uncertain_*.yaml specs cover every drag wrapper. f64 arithmetic calculates
uncertainty and gradients; f32 rounds those outputs once. Nominal results always call
the plain implementation in its original type, preserving every bit of the existing API.
Invalid correlations fail before propagation: finite, exactly symmetric, unit diagonal,
positive semidefinite (factor residual allowance 64 f64 eps for roundoff).

Validation: route O is tools/oracle/uncertain_reference.py (mpmath 50 digits), replayed
from tests/data/uncertain_reference.tsv in tests/uncertain.rs at relative tolerance 1e-9.
Route X is the existing independent plain oracle, pinned by tests/plain_api_unchanged.rs.
Route P is tests/uncertain.rs: exact inputs, gradients including exact inputs, f32,
nominal bits, limits, invalid and singular correlations, density singularity, and five
fixed-seed Monte Carlo comparisons including correlated Eotvos. No jump exists in this part.

Citations: plain correlation specs; source text read: none; locator: missing.

## Remaining dispatch and history forms

`law::drag_coefficient_u` accepts `DragLaw<Measured<T>>` and a measured
Reynolds number. `law::settling_velocity_u` accepts the same measured law and
measured diameter, particle density, fluid density, viscosity and gravity.
`particle_motion::basset_history_force_u` accepts a slice of measured velocities,
a caller-owned work slice of equal length and measured dt, diameter, fluid density
and viscosity. All return `Result<Uncertain<T>, UncertainError>`.
The nominal value is the plain result bit for bit. Independent input standard
deviations follow first-order propagation. Tests: `tests/uncertain_rest.rs`;
analytic derivatives (O), unchanged plain independent-reference replay (X, in
`tests/plain_api_unchanged.rs`) and domain/precision properties (P).
