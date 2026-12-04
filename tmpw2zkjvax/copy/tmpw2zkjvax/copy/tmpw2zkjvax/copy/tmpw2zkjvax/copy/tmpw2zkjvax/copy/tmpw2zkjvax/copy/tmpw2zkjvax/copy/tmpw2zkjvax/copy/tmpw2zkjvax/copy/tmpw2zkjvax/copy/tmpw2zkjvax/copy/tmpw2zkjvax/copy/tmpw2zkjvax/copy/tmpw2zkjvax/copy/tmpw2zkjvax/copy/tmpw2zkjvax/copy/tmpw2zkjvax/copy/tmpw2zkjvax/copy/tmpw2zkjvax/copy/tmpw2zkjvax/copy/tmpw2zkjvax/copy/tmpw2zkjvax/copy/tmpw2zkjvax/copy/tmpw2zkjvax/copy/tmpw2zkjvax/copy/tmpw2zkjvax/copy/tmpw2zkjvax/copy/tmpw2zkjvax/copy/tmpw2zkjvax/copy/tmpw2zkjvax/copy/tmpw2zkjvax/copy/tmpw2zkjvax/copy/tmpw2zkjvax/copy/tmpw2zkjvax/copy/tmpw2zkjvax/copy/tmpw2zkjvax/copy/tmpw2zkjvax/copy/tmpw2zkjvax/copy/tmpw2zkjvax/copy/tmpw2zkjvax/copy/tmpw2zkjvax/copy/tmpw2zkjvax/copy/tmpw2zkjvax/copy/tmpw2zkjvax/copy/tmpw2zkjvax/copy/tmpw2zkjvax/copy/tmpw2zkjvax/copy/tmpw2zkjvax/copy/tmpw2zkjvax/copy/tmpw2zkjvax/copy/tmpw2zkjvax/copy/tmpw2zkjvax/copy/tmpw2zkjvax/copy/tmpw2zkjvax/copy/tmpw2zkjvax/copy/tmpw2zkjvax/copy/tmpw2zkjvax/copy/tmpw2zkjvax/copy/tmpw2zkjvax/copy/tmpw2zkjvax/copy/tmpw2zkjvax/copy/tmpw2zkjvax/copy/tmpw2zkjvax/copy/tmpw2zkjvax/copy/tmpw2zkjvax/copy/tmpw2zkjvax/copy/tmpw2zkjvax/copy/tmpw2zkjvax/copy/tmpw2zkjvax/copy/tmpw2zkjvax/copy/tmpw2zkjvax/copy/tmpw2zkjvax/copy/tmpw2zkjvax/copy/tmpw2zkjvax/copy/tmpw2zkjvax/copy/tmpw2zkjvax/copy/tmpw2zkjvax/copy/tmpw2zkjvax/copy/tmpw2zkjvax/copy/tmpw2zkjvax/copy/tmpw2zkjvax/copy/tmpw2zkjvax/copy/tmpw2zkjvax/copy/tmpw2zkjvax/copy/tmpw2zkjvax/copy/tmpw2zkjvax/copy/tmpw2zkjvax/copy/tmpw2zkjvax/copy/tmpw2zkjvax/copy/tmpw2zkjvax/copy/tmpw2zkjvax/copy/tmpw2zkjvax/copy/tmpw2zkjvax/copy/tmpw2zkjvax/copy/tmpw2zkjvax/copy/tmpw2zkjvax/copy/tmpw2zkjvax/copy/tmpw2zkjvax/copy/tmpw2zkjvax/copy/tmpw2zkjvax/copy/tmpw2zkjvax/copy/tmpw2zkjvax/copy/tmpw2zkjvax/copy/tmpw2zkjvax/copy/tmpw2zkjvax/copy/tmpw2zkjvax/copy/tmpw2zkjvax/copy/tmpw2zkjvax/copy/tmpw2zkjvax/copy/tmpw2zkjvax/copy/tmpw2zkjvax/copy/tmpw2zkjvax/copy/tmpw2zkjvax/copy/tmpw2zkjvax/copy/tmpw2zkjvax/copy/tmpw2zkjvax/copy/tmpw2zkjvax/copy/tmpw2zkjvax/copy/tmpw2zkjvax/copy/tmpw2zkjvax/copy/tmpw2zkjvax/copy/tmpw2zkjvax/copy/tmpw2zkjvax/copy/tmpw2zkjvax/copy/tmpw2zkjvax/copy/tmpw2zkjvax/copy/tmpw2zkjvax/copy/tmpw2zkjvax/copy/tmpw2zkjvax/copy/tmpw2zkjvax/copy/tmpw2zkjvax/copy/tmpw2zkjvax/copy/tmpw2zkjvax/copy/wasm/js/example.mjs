import { readFileSync } from 'node:fs';
import { load, LAW, FluidParticlesError } from './fluid-particles.js';

const { f64, f32 } = await load(readFileSync(process.argv[2]));
const particle = [1e-4, 2650, 1000, 1e-3, 9.81];
const law = [LAW.SCHILLER_NAUMANN, 1];
function format(value, digits = 15) {
  return value.toPrecision(digits).replace(/(\.\d*?[1-9])0+(?=e|$)|\.0+(?=e|$)/g, '$1');
}
console.log(`Stokes Cd: ${format(f64.stokesDragCoefficient(0.5))}`);
console.log(`Archimedes number: ${format(f64.archimedesNumber(...particle))}`);
console.log(`Settling velocity: ${format(f64.settlingVelocity(...law, ...particle))} m/s`);
console.log(`Stokes terminal velocity: ${format(f64.stokesTerminalVelocity(...particle))} m/s`);
console.log(`Callback terminal velocity: ${format(f64.terminalVelocity(...law, ...particle, 1000))} m/s`);
console.log(`Ergun pressure gradient: ${format(f64.ergunPressureGradient(1e-3, 0.4, 0.01, 1000, 1e-3))} Pa/m`);
console.log(`Settling velocity f32: ${format(f32.settlingVelocity(...law, ...particle), 6)} m/s`);
try {
  f64.stokesDragCoefficient(2);
  throw new Error('Expected Stokes range error');
} catch (error) {
  if (!(error instanceof FluidParticlesError)) throw error;
  console.log(`Stokes at Re=2: status=${error.status} kind=${error.kind} name=${error.code} position=${error.position} field=${error.field} reason=${error.reason}`);
}
