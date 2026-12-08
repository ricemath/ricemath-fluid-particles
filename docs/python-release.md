# Releasing pyrmathfluidparticles to PyPI

The workflow `.github/workflows/wheels.yml` builds the platform wheels and publishes them to PyPI
when a `py-v*` tag is pushed. It uses PyPI trusted publishing: there is no token and no secret.

## Release steps

1. Bump `version` in `python/pyproject.toml`.
2. Merge the change to `main`.
3. Push the tag `py-v<version>` on `main`, for example `py-v0.1.0` for version `0.1.0`.
   The `publish` job fails if the tag does not equal the `version` in `python/pyproject.toml`.

Tags `v*` are for the Rust crates and do not start this workflow.

## Trusted publisher (set up once, before the first tag)

Create the trusted publisher on PyPI for the project `pyrmathfluidparticles`, with these fields:

| Field | Value |
|---|---|
| PyPI project | `pyrmathfluidparticles` |
| Owner | `ricemath` |
| Repository | `ricemath-fluid-particles` |
| Workflow | `wheels.yml` |
| Environment | `pypi` |

The GitHub environment `pypi` is used by the `publish` job; its URL is `https://pypi.org/p/pyrmathfluidparticles`.
