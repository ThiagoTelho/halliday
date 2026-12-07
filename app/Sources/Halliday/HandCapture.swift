import Foundation

/// The lines `--camera-dump FILE` writes beside each exposure's spots, so a capture holds
/// everything the controllers' tracking worked from and everything it gave: a benchmark can
/// then be measured, and another solver or filter tried, on the same session afterwards.
///
/// - `report HAND HOST_NS HEX`: one input report of a controller, as it arrived (the bytes
///   `halliday_sense_report` was given), so its orientation and its place filter can be run
///   again exactly.
/// - `fix HAND EXPOSURE_NS COUNTER X,Y,Z ROOM_X,ROOM_Y,ROOM_Z HEADING TILT_X,TILT_Y SIGHTINGS RMS`:
///   what the cameras' tracker found for an exposure (the place in the head's frame, then in
///   the room).
/// - `pose HAND NOW_NS TARGET_NS X,Y,Z QX,QY,QZ,QW SEEN`: the hand as given to a game for the
///   moment TARGET_NS, written at NOW_NS; SEEN is 0 when the place was only a guess beside
///   the body.
///
/// Nothing here names a file, an app or a person: times, numbers and a controller's own bytes.
enum HandCaptureFormat {
    static func report(hand: String, hostNs: Int64, bytes: UnsafeBufferPointer<UInt8>) -> String {
        var hex = ""
        hex.reserveCapacity(bytes.count * 2)
        for byte in bytes {
            hex.append(digits[Int(byte >> 4)])
            hex.append(digits[Int(byte & 15)])
        }
        return "report \(hand) \(hostNs) \(hex)"
    }

    /// The hand, the time and the bytes of a `report` line; nil for any other line.
    static func parseReport(_ line: String) -> (hand: String, hostNs: Int64, bytes: [UInt8])? {
        let parts = line.split(separator: " ")
        guard parts.count == 4, parts[0] == "report", let hostNs = Int64(parts[2]),
              parts[3].count % 2 == 0 else { return nil }
        var bytes: [UInt8] = []
        bytes.reserveCapacity(parts[3].count / 2)
        var high: UInt8?
        for character in parts[3] {
            guard let value = character.hexDigitValue else { return nil }
            if let h = high { bytes.append(h << 4 | UInt8(value)); high = nil } else { high = UInt8(value) }
        }
        return (String(parts[1]), hostNs, bytes)
    }

    static func fix(hand: String, exposureNs: Int64, counter: Int64, inHead: SIMD3<Float>,
                    inRoom: SIMD3<Float>, heading: Float, tilt: SIMD2<Float>, sightings: Int, rms: Float) -> String {
        "fix \(hand) \(exposureNs) \(counter) \(triple(inHead)) \(triple(inRoom)) "
            + "\(number(heading)) \(number(tilt.x)),\(number(tilt.y)) \(sightings) \(number(rms))"
    }

    static func pose(hand: String, nowNs: Int64, targetNs: Int64, position: SIMD3<Float>,
                     orientation: SIMD4<Float>, seen: Bool) -> String {
        "pose \(hand) \(nowNs) \(targetNs) \(triple(position)) "
            + "\(number(orientation.x)),\(number(orientation.y)),\(number(orientation.z)),\(number(orientation.w)) \(seen ? 1 : 0)"
    }

    private static let digits = Array("0123456789abcdef")
    private static func triple(_ v: SIMD3<Float>) -> String { "\(number(v.x)),\(number(v.y)),\(number(v.z))" }
    /// Five decimals: a hundredth of a millimeter, and no exponent for a parser to trip on.
    private static func number(_ value: Float) -> String {
        guard value.isFinite else { return "0" }
        let scaled = (Double(value) * 100_000).rounded()
        let sign = scaled < 0 ? "-" : ""
        let whole = Int64(abs(scaled))
        let fraction = String(whole % 100_000)
        return "\(sign)\(whole / 100_000).\(String(repeating: "0", count: 5 - fraction.count))\(fraction)"
    }
}

/// The capture's file, written from any thread (the controllers' reports arrive on their own).
final class HandCapture: @unchecked Sendable {
    static let shared = HandCapture()
    private let lock = NSLock()
    private let queue = DispatchQueue(label: "halliday.hand-capture", qos: .utility)
    private var file: FileHandle?
    private var running = false

    var isOn: Bool { lock.lock(); defer { lock.unlock() }; return running }

    func start(path: String) -> Bool {
        FileManager.default.createFile(atPath: path, contents: nil)
        guard let handle = FileHandle(forWritingAtPath: path) else { return false }
        lock.lock(); file = handle; running = true; lock.unlock()
        return true
    }

    func write(_ line: String) {
        lock.lock(); let handle = running ? file : nil; lock.unlock()
        guard let handle else { return }
        queue.async { handle.write((line + "\n").data(using: .utf8)!) }
    }

    func stop() {
        lock.lock(); let handle = file; file = nil; running = false; lock.unlock()
        queue.async { try? handle?.close() }
    }
}
