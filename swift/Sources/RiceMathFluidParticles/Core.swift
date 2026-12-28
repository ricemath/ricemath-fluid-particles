import CRiceMathFluidParticles

/// The name space of all functions of this package.
public enum FluidParticles {
  /// The version of the C library.
  public static var version: String { String(cString: rm_fluidparticles_version()) }
}

/// The kind of an error.
public enum ErrorKind: Int32, Sendable, CaseIterable {
  case invalidInput = 1
  case outOfRange = 2
  case noValue = 3
  case noConvergence = 4
  case nullPointer = 5
  case panic = 6
  case unknownError = 7
  case badStdDev = 8
  case badCorrelation = 9
  case unavailable = 10
}

/// The numbers and texts that the C library gives with an error.
public struct ErrorDetail: Sendable, Equatable {
  public var code: Int32 = 0
  /// Bits 1, 2, 4, 8 and 16 say which of the five number fields is valid.
  public var set: UInt32 = 0
  public var expected: UInt64 = 0
  public var found: UInt64 = 0
  public var index: UInt64 = 0
  public var expectedValue: Double = 0
  public var foundValue: Double = 0
  public var field: String = ""
  public var reason: String = ""

  public init() {}
}

/// The error of a failed call.
public struct FluidParticlesError: Error, Sendable, CustomStringConvertible {
  public let kind: ErrorKind
  /// The zero-based position of the argument, or -1.
  public let position: Int
  public let detail: ErrorDetail

  public init(kind: ErrorKind, position: Int, detail: ErrorDetail) {
    self.kind = kind
    self.position = position
    self.detail = detail
  }

  /// The name of the kind that the C library gives, for example `invalid_input`.
  public var kindName: String { String(cString: rm_fluidparticles_error_kind_name(detail.code)) }

  public var description: String {
    "\(kindName) at argument \(position), field '\(detail.field)': \(detail.reason)"
  }
}

func text<T>(_ tuple: T) -> String {
  withUnsafeBytes(of: tuple) { raw in String(decoding: raw.prefix { $0 != 0 }, as: UTF8.self) }
}

func makeError(_ status: Int32, _ raw: rm_fluidparticles_error_detail) -> FluidParticlesError {
  var detail = ErrorDetail()
  detail.code = raw.code
  detail.set = raw.set
  detail.expected = raw.expected
  detail.found = raw.found
  detail.index = raw.index
  detail.expectedValue = raw.expected_value
  detail.foundValue = raw.found_value
  detail.field = text(raw.field)
  detail.reason = text(raw.reason)
  let kind = ErrorKind(rawValue: rm_fluidparticles_error_kind(status)) ?? .unknownError
  return FluidParticlesError(kind: kind, position: Int(status >> 8) - 1, detail: detail)
}

func requireCount(_ found: Int, _ expected: Int, _ field: String) throws {
  guard found != expected else { return }
  var detail = ErrorDetail()
  detail.code = 1
  detail.set = 3
  detail.expected = UInt64(expected)
  detail.found = UInt64(found)
  detail.field = field
  detail.reason = "the array has the wrong number of values"
  throw FluidParticlesError(kind: .invalidInput, position: -1, detail: detail)
}

typealias CDetail = UnsafeMutablePointer<rm_fluidparticles_error_detail>

func invoke<T>(_ initial: T, _ body: (UnsafeMutablePointer<T>, CDetail) -> Int32) throws -> T {
  var out = initial
  var detail = rm_fluidparticles_error_detail()
  let status = body(&out, &detail)
  if status != 0 { throw makeError(status, detail) }
  return out
}

func invokeArray<T>(_ initial: [T], _ body: (UnsafeMutablePointer<T>, CDetail) -> Int32) throws
  -> [T]
{
  var out = initial
  var detail = rm_fluidparticles_error_detail()
  let status = out.withUnsafeMutableBufferPointer { buffer in
    body(buffer.baseAddress!, &detail)
  }
  if status != 0 { throw makeError(status, detail) }
  return out
}

final class DragBox<T> {
  let function: (T) throws -> T
  var failure: (any Error)?
  init(_ function: @escaping (T) throws -> T) { self.function = function }
}

func invokeDrag(
  _ drag: @escaping (Double) throws -> Double, _ initial: Double,
  _ body: (rm_fluidparticles_drag_fn, UnsafeMutableRawPointer, UnsafeMutablePointer<Double>, CDetail)
    -> Int32
) throws -> Double {
  let box = DragBox(drag)
  let callback: rm_fluidparticles_drag_fn = { re, context in
    guard let context else { return .nan }
    let box = Unmanaged<DragBox<Double>>.fromOpaque(context).takeUnretainedValue()
    if box.failure != nil { return .nan }
    do { return try box.function(re) } catch {
      box.failure = error
      return .nan
    }
  }
  let outcome = Result<Double, any Error> {
    try invoke(initial) { out, detail in
      body(callback, Unmanaged.passUnretained(box).toOpaque(), out, detail)
    }
  }
  if let failure = box.failure { throw failure }
  return try outcome.get()
}

func invokeDragF32(
  _ drag: @escaping (Float) throws -> Float, _ initial: Float,
  _ body: (
    rm_fluidparticles_drag_fn_f32, UnsafeMutableRawPointer, UnsafeMutablePointer<Float>, CDetail
  ) -> Int32
) throws -> Float {
  let box = DragBox(drag)
  let callback: rm_fluidparticles_drag_fn_f32 = { re, context in
    guard let context else { return .nan }
    let box = Unmanaged<DragBox<Float>>.fromOpaque(context).takeUnretainedValue()
    if box.failure != nil { return .nan }
    do { return try box.function(re) } catch {
      box.failure = error
      return .nan
    }
  }
  let outcome = Result<Float, any Error> {
    try invoke(initial) { out, detail in
      body(callback, Unmanaged.passUnretained(box).toOpaque(), out, detail)
    }
  }
  if let failure = box.failure { throw failure }
  return try outcome.get()
}

func invokeDragArray(
  _ drag: @escaping (Double) throws -> Double, _ initial: [Double],
  _ body: (rm_fluidparticles_drag_fn, UnsafeMutableRawPointer, UnsafeMutablePointer<Double>, CDetail)
    -> Int32
) throws -> [Double] {
  let box = DragBox(drag)
  let callback: rm_fluidparticles_drag_fn = { re, context in
    guard let context else { return .nan }
    let box = Unmanaged<DragBox<Double>>.fromOpaque(context).takeUnretainedValue()
    if box.failure != nil { return .nan }
    do { return try box.function(re) } catch {
      box.failure = error
      return .nan
    }
  }
  let outcome = Result<[Double], any Error> {
    try invokeArray(initial) { out, detail in
      body(callback, Unmanaged.passUnretained(box).toOpaque(), out, detail)
    }
  }
  if let failure = box.failure { throw failure }
  return try outcome.get()
}

func invokeDragArrayF32(
  _ drag: @escaping (Float) throws -> Float, _ initial: [Float],
  _ body: (
    rm_fluidparticles_drag_fn_f32, UnsafeMutableRawPointer, UnsafeMutablePointer<Float>, CDetail
  ) -> Int32
) throws -> [Float] {
  let box = DragBox(drag)
  let callback: rm_fluidparticles_drag_fn_f32 = { re, context in
    guard let context else { return .nan }
    let box = Unmanaged<DragBox<Float>>.fromOpaque(context).takeUnretainedValue()
    if box.failure != nil { return .nan }
    do { return try box.function(re) } catch {
      box.failure = error
      return .nan
    }
  }
  let outcome = Result<[Float], any Error> {
    try invokeArray(initial) { out, detail in
      body(callback, Unmanaged.passUnretained(box).toOpaque(), out, detail)
    }
  }
  if let failure = box.failure { throw failure }
  return try outcome.get()
}

/// A value with a standard deviation.
public struct Measured<T: BinaryFloatingPoint & Sendable>: Sendable {
  public var value: T
  public var stdDev: T

  public init(_ value: T, stdDev: T) {
    self.value = value
    self.stdDev = stdDev
  }

  /// A value with a standard deviation of zero.
  public static func exact(_ value: T) -> Measured<T> { Measured(value, stdDev: 0) }
}

/// What a note says.
public enum NoteKind: Int32, Sendable {
  /// The interval reaches a limit or a corner.
  case nearLimit = 1
  /// The result is not available: value and standard deviation are NaN.
  case unavailable = 2
}

/// A note that the library gives with a result.
public struct Note: Sendable, Equatable {
  public let kind: NoteKind
  /// The zero-based position of the input that causes the note.
  public let position: Int
  public let text: String
}

/// A result with a standard deviation and an optional note.
public struct MeasuredResult<T: BinaryFloatingPoint & Sendable>: Sendable {
  public let value: T
  public let stdDev: T
  public let note: Note?
}

/// A result with its gradient, from a call that takes a correlation matrix.
public struct Propagation<T: BinaryFloatingPoint & Sendable>: Sendable {
  public let result: MeasuredResult<T>
  /// The partial derivatives of the value for each input.
  public let gradient: [T]
}

protocol COut {
  associatedtype Scalar: BinaryFloatingPoint & Sendable
  init()
  var measuredResult: MeasuredResult<Scalar> { get }
}

func makeNote(_ code: Int32) -> Note? {
  guard code != 0 else { return nil }
  let kind = NoteKind(rawValue: code & 255) ?? .unavailable
  let words = String(cString: rm_fluidparticles_note_text(code))
  return Note(kind: kind, position: Int(code >> 8) - 1, text: words)
}

extension rm_measured_out: COut {
  var measuredResult: MeasuredResult<Double> {
    MeasuredResult(value: value, stdDev: std_dev, note: makeNote(note))
  }
}

extension rm_measured_out_f32: COut {
  var measuredResult: MeasuredResult<Float> {
    MeasuredResult(value: value, stdDev: std_dev, note: makeNote(note))
  }
}

func makeResult<O: COut>(_ raw: O) -> MeasuredResult<O.Scalar> { raw.measuredResult }

func cMeasured(_ input: Measured<Double>) -> rm_measured {
  rm_measured(value: input.value, std_dev: input.stdDev)
}

func cMeasured(_ input: Measured<Float>) -> rm_measured_f32 {
  rm_measured_f32(value: input.value, std_dev: input.stdDev)
}

func withOptionalPointer<T, R>(_ array: [T]?, _ body: (UnsafePointer<T>?) -> R) -> R {
  guard let array else { return body(nil) }
  return array.withUnsafeBufferPointer { body($0.baseAddress) }
}

func propagate<T, O: COut>(
  values: [T], stdDevs: [T], correlation: [T]?, arity: Int, zero: O,
  _ body: (
    UnsafePointer<T>, UnsafePointer<T>, UnsafePointer<T>?, UnsafeMutablePointer<O>,
    UnsafeMutablePointer<T>, CDetail
  ) -> Int32
) throws -> Propagation<T> where O.Scalar == T {
  try requireCount(values.count, arity, "values")
  try requireCount(stdDevs.count, arity, "std_devs")
  if let correlation { try requireCount(correlation.count, arity * arity, "correlation") }
  var out = zero
  var gradient = [T](repeating: 0, count: arity)
  var detail = rm_fluidparticles_error_detail()
  let status = values.withUnsafeBufferPointer { v in
    stdDevs.withUnsafeBufferPointer { s in
      withOptionalPointer(correlation) { c in
        gradient.withUnsafeMutableBufferPointer { g in
          body(v.baseAddress!, s.baseAddress!, c, &out, g.baseAddress!, &detail)
        }
      }
    }
  }
  if status != 0 { throw makeError(status, detail) }
  return Propagation(result: makeResult(out), gradient: gradient)
}
