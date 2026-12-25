# Methods of `batch`

Each function says what the code does. The three batch functions have no section: they are the same as the plain functions.

## batch_kernel

**What it calculates.** The name of the code that runs the batch functions: `scalar`, `avx2` or `neon`.

**Equation.**

```text
result = "avx2" or "neon" when the feature `simd` is on and the processor is supported; else "scalar"
```

**Steps in the code.**

1. With the feature `simd`, ask `simd::active()`.
2. If it is active, return `neon` on `aarch64` and `avx2` on other targets.
3. Else return `scalar`.

**Valid range and errors.** No input and no error. Every kernel gives the bits of the scalar functions.

**Definition.** `batch_kernel` is defined as the name of the kernel that the batch functions use now; it has no formula.

**Source.** No source: it is a helper that reports a build state.

