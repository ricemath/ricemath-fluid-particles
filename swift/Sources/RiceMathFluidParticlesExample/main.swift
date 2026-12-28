import RiceMathFluidParticles

print(try FluidParticles.stokesDragCoefficient(re: 0.5))
do {
  _ = try FluidParticles.stokesDragCoefficient(re: -1.0)
} catch let error as FluidParticlesError {
  print("\(error.kind): \(error.detail.field)")
}
