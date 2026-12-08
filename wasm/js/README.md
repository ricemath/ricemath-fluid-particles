# @ricemath/fluid-particles

JavaScript wrapper of the ricemath-fluid-particles WebAssembly module: drag coefficients of spheres
and non-spherical particles, terminal settling velocity, hindered settling, Ergun packed-bed pressure
drop and minimum fluidization, in f64 and f32. The wrapper computes nothing; the packaged
`fluid-particles.wasm` (no imports) does all the work.

## Install

```sh
npm install @ricemath/fluid-particles
```

Node 22 or later. In a browser, `load()` fetches `fluid-particles.wasm` next to the module file.

## Example (Node)

```js
import { load, LAW, FluidParticlesError } from '@ricemath/fluid-particles';

const m = await load(); // reads the packaged fluid-particles.wasm
console.log(m.version);
console.log(m.f64.stokesDragCoefficient(0.5)); // 48
console.log(m.f64.dragCoefficient(LAW.GANSER, 0.7, 10)); // law, sphericity, Re
try { m.f64.stokesDragCoefficient(2); } catch (e) {
  if (e instanceof FluidParticlesError) console.log(e.code, e.field);
}
```

`load(bytes)` still accepts module bytes or a compiled `WebAssembly.Module`.

## Documentation

See [docs/wasm.md](https://github.com/ricemath/ricemath-fluid-particles-rust/blob/main/docs/wasm.md)
for the function list, error statuses and the detail record.

## Licence

MIT OR Apache-2.0, at your option. See LICENSE-MIT, LICENSE-APACHE and NOTICE.
