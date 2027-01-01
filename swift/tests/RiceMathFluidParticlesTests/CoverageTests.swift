import Foundation
import XCTest

final class CoverageTests: XCTestCase {
  /// The names of all C functions, read from the headers.
  static func headerNames() throws -> [String] {
    var names: [String] = []
    for header in ["ricemath_fluidparticles.h", "ricemath_fluid_particles_uncertain.h"] {
      let text = try readText("capi/include/\(header)")
      let pattern = try NSRegularExpression(
        pattern: "^(?:int32_t|const char \\*)\\s*(rm_fluidparticles_\\w+)\\(", options: [.anchorsMatchLines])
      let whole = NSRange(text.startIndex..., in: text)
      for match in pattern.matches(in: text, range: whole) {
        names.append(String(text[Range(match.range(at: 1), in: text)!]))
      }
    }
    return names
  }

  static func wrapperSource() throws -> String {
    let folder = repositoryRoot().appendingPathComponent("swift/Sources/RiceMathFluidParticles")
    let files = try FileManager.default.contentsOfDirectory(atPath: folder.path)
    return try files.filter { $0.hasSuffix(".swift") }.sorted().map {
      try String(contentsOf: folder.appendingPathComponent($0), encoding: .utf8)
    }.joined(separator: "\n")
  }

  /// The C names that have no call in the wrapper and no line in the file of reasons.
  static func missing(names: [String], source: String, reasons: String) -> [String] {
    let left = Set(reasons.split(separator: "\n").map { String($0.split(separator: "\t").first ?? "") })
    return names.filter { name in
      !source.contains("\(name)(") && !left.contains(String(name.dropFirst("rm_fluidparticles_".count)))
    }
  }

  // Given the C headers, when the names are read, then each name has a wrapper call or a reason.
  func testEveryHeaderFunctionHasACallOrAReason() throws {
    let names = try Self.headerNames()
    XCTAssertFalse(names.isEmpty, "no function name was found in the headers")
    let reasons = try readText("swift/not-in-this-package.tsv")
    let missing = Self.missing(names: names, source: try Self.wrapperSource(), reasons: reasons)
    XCTAssertEqual(missing, [], "functions with no Swift call and no reason")
  }

  // Given a function that no wrapper calls, when the check runs, then it names the function.
  func testAMissingFunctionIsNamed() throws {
    let unknown = [
      "rm_fluidparticles_made_up_function",
      "rm_fluidparticles_made_up_function_f32",
      "rm_fluidparticles_made_up_function_ratio",
      "rm_fluidparticles_made_up_function_i64",
    ]
    let names = try Self.headerNames() + unknown
    // The number forms of this language come with their own task; keep their explicit reasons.
    let reasons = try readText("swift/not-in-this-package.tsv")
    let missing = Self.missing(names: names, source: try Self.wrapperSource(), reasons: reasons)
    XCTAssertEqual(missing, unknown)
  }

  // Given a missing plain wrapper, when reasons cover deferred forms, then the plain name still fails.
  func testAMissingPlainWrapperIsNamed() throws {
    let name = "rm_fluidparticles_particle_reynolds_number"
    let source = try Self.wrapperSource().replacingOccurrences(of: "\(name)(", with: "missing(")
    let reasons = try readText("swift/not-in-this-package.tsv")
    let missing = Self.missing(names: try Self.headerNames(), source: source, reasons: reasons)
    XCTAssertEqual(missing, [name])
  }

  // Given the file of reasons, when a function has a line, then it is not named.
  func testAReasonLineCoversAFunction() throws {
    let names = ["rm_fluidparticles_made_up_function"]
    let missing = Self.missing(names: names, source: "", reasons: "made_up_function\tNo C entry.\n")
    XCTAssertEqual(missing, [])
  }
}
