import Foundation

/// The root of the repository, found from the place of this file.
func repositoryRoot() -> URL {
  URL(fileURLWithPath: #filePath)
    .deletingLastPathComponent().deletingLastPathComponent()
    .deletingLastPathComponent().deletingLastPathComponent()
}

func readText(_ relative: String) throws -> String {
  try String(contentsOf: repositoryRoot().appendingPathComponent(relative), encoding: .utf8)
}

/// A value that four threads may share, with a lock.
final class Collector: @unchecked Sendable {
  private let lock = NSLock()
  private var items: [String] = []
  func add(_ item: String) {
    lock.lock()
    items.append(item)
    lock.unlock()
  }
  var all: [String] {
    lock.lock()
    defer { lock.unlock() }
    return items
  }
}
