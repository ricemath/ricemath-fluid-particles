import Dispatch
import XCTest

@testable import RiceMathFluidParticles

final class ThreadTests: XCTestCase {
  // Given four threads, when calls and failures overlap, then the state of each call stays separate.
  func testFourThreads() {
    let failures = Collector()
    DispatchQueue.concurrentPerform(iterations: 4) { which in
      let fields = ["re", "sphericity", "mu", "diameter"]
      for _ in 0..<30 {
        if (try? FluidParticles.stokesDragCoefficient(re: 0.5)) != 48 { failures.add("value") }
        do {
          switch which {
          case 0: _ = try FluidParticles.stokesDragCoefficient(re: -1.0)
          case 1: _ = try FluidParticles.ganserDragCoefficient(re: 1.0, sphericity: 1.5)
          case 2: _ = try FluidParticles.archimedesNumber(diameter: 1.0, rhoParticle: 2.0, rhoFluid: 1.0, mu: 0.0, g: 9.81)
          default: _ = try FluidParticles.particleReynoldsNumber(velocity: 1.0, diameter: 0.0, rhoFluid: 1.0, mu: 1.0)
          }
          failures.add("no error in thread \(which)")
        } catch let error as FluidParticlesError {
          if error.detail.field != fields[which] { failures.add("field \(error.detail.field)") }
        } catch { failures.add("other error") }
        if (try? FluidParticles.terminalReynoldsNumber(drag: { 24 / $0 }, ar: 1.0, reMax: 1.0)) == nil {
          failures.add("callback")
        }
      }
    }
    XCTAssertEqual(failures.all, [])
  }
}
