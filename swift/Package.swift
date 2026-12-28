// swift-tools-version:6.0
import PackageDescription

let package = Package(
  name: "RiceMathFluidParticles",
  products: [
    .library(name: "RiceMathFluidParticles", targets: ["RiceMathFluidParticles"]),
    .executable(name: "RiceMathFluidParticlesExample", targets: ["RiceMathFluidParticlesExample"]),
  ],
  targets: [
    .systemLibrary(name: "CRiceMathFluidParticles", path: "Sources/CRiceMathFluidParticles"),
    .target(name: "RiceMathFluidParticles", dependencies: ["CRiceMathFluidParticles"]),
    .executableTarget(
      name: "RiceMathFluidParticlesExample", dependencies: ["RiceMathFluidParticles"]),
    .testTarget(
      name: "RiceMathFluidParticlesTests", dependencies: ["RiceMathFluidParticles"],
      path: "tests/RiceMathFluidParticlesTests"),
  ],
  swiftLanguageModes: [.v6]
)
