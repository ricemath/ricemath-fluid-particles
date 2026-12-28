import XCTest

@testable import RiceMathFluidParticles

final class ErrorTests: XCTestCase {
  // Given a bad input, when the call runs, then the error has kind, position and full detail.
  func testInvalidInputError() {
    XCTAssertThrowsError(try FluidParticles.stokesDragCoefficient(re: -1.0)) { error in
      let found = error as? FluidParticlesError
      XCTAssertEqual(found?.kind, .invalidInput)
      XCTAssertEqual(found?.position, 0)
      XCTAssertEqual(found?.detail.field, "re")
      XCTAssertFalse(found?.detail.reason.isEmpty ?? true)
      XCTAssertEqual(found?.detail.set, 0)
      XCTAssertEqual(found?.kindName, "invalid_input")
    }
  }

  // Given a float input out of range, when the call runs, then the kind is outOfRange.
  func testOutOfRangeFloat() {
    XCTAssertThrowsError(try FluidParticles.stokesDragCoefficient(re: Float(2.0))) { error in
      XCTAssertEqual((error as? FluidParticlesError)?.kind, .outOfRange)
    }
  }

  // Given a good call after an error, then the library still works.
  func testLibraryContinues() throws {
    XCTAssertEqual(try FluidParticles.stokesDragCoefficient(re: 0.5), 48.0)
    XCTAssertEqual(try FluidParticles.stokesDragCoefficient(re: Float(0.5)), 48.0)
    XCTAssertFalse(FluidParticles.version.isEmpty)
  }

  // Given a callback that throws, when the solver runs, then the same error comes back.
  func testCallbackErrorIsReturned() {
    struct Marker: Error {}
    XCTAssertThrowsError(try FluidParticles.terminalReynoldsNumber(drag: { _ in throw Marker() }, ar: 1.0, reMax: 1.0)) {
      XCTAssertTrue($0 is Marker)
    }
    XCTAssertThrowsError(
      try FluidParticles.terminalReynoldsNumber(drag: { (_: Float) throws -> Float in throw Marker() }, ar: 1, reMax: 1)
    ) { XCTAssertTrue($0 is Marker) }
  }

  // Given a good callback, when the solver runs, then the result is correct.
  func testCallbackSolve() throws {
    let re = try FluidParticles.terminalReynoldsNumber(drag: { 24 / $0 }, ar: 1.0, reMax: 1.0)
    XCTAssertEqual(re, 1.0 / 18, accuracy: 1e-14)
  }

  // Given a non finite callback result, when the solver runs, then the kind is noValue.
  func testNonFiniteCallback() {
    XCTAssertThrowsError(try FluidParticles.terminalReynoldsNumber(drag: { _ in .infinity }, ar: 1.0, reMax: 1.0)) {
      XCTAssertEqual(($0 as? FluidParticlesError)?.kind, .noValue)
    }
  }

  // Given arrays of a wrong length, when the call runs, then it is an invalidInput error.
  func testWrongArrayLength() {
    XCTAssertThrowsError(
      try FluidParticles.particleTrajectoryStep(
        drag: { 24 / $0 }, state: [0, 0], diameter: 1e-4, rhoParticle: 2650, rhoFluid: 1000, mu: 1e-3,
        g: 9.81, fluidVelocity: [0, 0], dt: 1e-3)
    ) { XCTAssertEqual(($0 as? FluidParticlesError)?.kind, .invalidInput) }
  }

  // Given a measured call, when the inputs are good, then value and standard deviation agree.
  func testMeasuredResult() throws {
    let result = try FluidParticles.stokesDragCoefficient(re: Measured(0.5, stdDev: 0.0005))
    XCTAssertEqual(result.value, 48.0)
    XCTAssertEqual(result.stdDev, 0.048, accuracy: 1e-9)
    XCTAssertNil(result.note)
    let single = try FluidParticles.stokesDragCoefficient(re: Measured<Float>.exact(0.5))
    XCTAssertEqual(single.value, 48.0)
    XCTAssertEqual(single.stdDev, 0.0)
  }

  // Given a negative standard deviation, when the call runs, then the kind is badStdDev.
  func testBadStdDev() {
    XCTAssertThrowsError(try FluidParticles.stokesDragCoefficient(re: Measured(0.5, stdDev: -1))) {
      XCTAssertEqual(($0 as? FluidParticlesError)?.kind, .badStdDev)
    }
  }

  // Given a propagation call, when the arrays are good, then the gradient is returned.
  func testPropagate() throws {
    let result = try FluidParticles.stokesDragCoefficientPropagate(values: [0.5], stdDevs: [0.0005])
    XCTAssertEqual(result.result.value, 48.0)
    XCTAssertEqual(result.gradient[0], -96.0, accuracy: 1e-9)
    XCTAssertThrowsError(try FluidParticles.stokesDragCoefficientPropagate(values: [0.5, 1], stdDevs: [0.1]))
  }

  // Given the basset call, when the samples are good, then a force is returned.
  func testBasset() throws {
    let force = try FluidParticles.bassetHistoryForce(
      relativeVelocity: [0.0, 0.1, 0.2], dt: 0.01, diameter: 1e-4, rhoFluid: 1000, mu: 1e-3)
    XCTAssertTrue(force.isFinite)
  }

  // Given the trajectory call, when the inputs are good, then the new state has four values.
  func testTrajectoryStep() throws {
    let state = try FluidParticles.particleTrajectoryStep(
      drag: { 24 / $0 }, state: [0, 0, 0.1, 0], diameter: 1e-4, rhoParticle: 2650, rhoFluid: 1000,
      mu: 1e-3, g: 9.81, fluidVelocity: [0, 0], dt: 1e-3)
    XCTAssertEqual(state.count, 4)
  }
}
