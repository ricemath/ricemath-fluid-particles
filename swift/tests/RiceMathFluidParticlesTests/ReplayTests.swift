import Foundation
import XCTest

@testable import RiceMathFluidParticles

final class ReplayTests: XCTestCase {
  // Given the native reference rows of the Java tests, when Swift replays them,
  // then the bits of each result and the status and field of each error agree.
  func testReplayAgreesWithTheReferenceRows() throws {
    let path = try XCTUnwrap(
      ProcessInfo.processInfo.environment["RICEMATH_REPLAY_FILE"], "RICEMATH_REPLAY_FILE is not set")
    let text = try String(contentsOfFile: path, encoding: .utf8)
    var count = 0
    var end = -1
    var seen = Set<String>()
    for line in text.split(separator: "\n", omittingEmptySubsequences: true) {
      XCTAssertLessThan(end, 0, "record after END")
      if line.hasPrefix("END ") {
        end = Int(line.dropFirst(4)) ?? -2
        continue
      }
      let row = line.split(separator: "\t", omittingEmptySubsequences: false).map(String.init)
      XCTAssertEqual(row.count, 8, "invalid row: \(line)")
      guard row.count == 8, row[0] == "R" else { continue }
      let single = row[1] == "f32"
      XCTAssertTrue(single || row[1] == "f64", "unknown precision")
      let inputs = row[4].split(separator: ",").map { Double(bitPattern: UInt64($0, radix: 16)!) }
      let status = Int32(row[5])!
      do {
        let value = try (single ? dispatchF32(row[2], inputs) : dispatchF64(row[2], inputs))
        let known = try XCTUnwrap(value, "no Swift call for \(row[2])")
        XCTAssertEqual(status, 0, "missing error: \(line)")
        XCTAssertEqual(known.bitPattern, UInt64(row[6], radix: 16)!, "result bits: \(line)")
      } catch let error as FluidParticlesError {
        XCTAssertEqual(error.detail.code, status, "error code: \(line)")
        XCTAssertEqual(error.detail.field, row[7] == "-" ? "" : row[7], "error field: \(line)")
      }
      count += 1
      seen.insert("\(row[1]):\(row[2])")
    }
    XCTAssertEqual(count, end, "the stream has a wrong END count")
    XCTAssertGreaterThan(seen.count, 100, "too few functions in the replay")
    let covered = Set(seen.map { String($0.dropFirst(4)) })
    let names = try CoverageTests.headerNames().map { String($0.dropFirst("rm_fluidparticles_".count)) }
    let plain = names.filter { !$0.hasSuffix("_f32") && !$0.hasSuffix("_u") && !$0.hasSuffix("_propagate") }
    for name in plain where !covered.contains(name) && !name.hasPrefix("error_") && name != "version" && name != "note_text" {
      print("no replay data: \(name): the reference stream has no row for this function")
    }
    print("replay: \(count) rows, \(seen.count) function and precision pairs")
  }
}
