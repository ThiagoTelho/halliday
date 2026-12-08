import Foundation

/// Which radio a Sense controller is on: the Mac's own Bluetooth, or the optional USB
/// Bluetooth adapter Halliday drives itself (`SenseAdapter`). Pure: no IOKit, no core.
enum SenseLink: Equatable, Sendable {
    case mac, adapter

    /// Where the middle of an LED pulse is asked to fall after a camera exposure's own time,
    /// in milliseconds. The moment a controller takes for "now" depends on how long its
    /// reports take to reach Halliday, and the two radios differ: through the Mac's
    /// Bluetooth the LEDs show from −2 to +6.5 ms (middle 2.3); through the adapter the
    /// window sits about 1.5 ms earlier (a sweep, 2026-12-08: left around 0.3, right 1.2).
    var ledOffsetMs: Double {
        switch self {
        case .mac: return 2.3
        case .adapter: return 0.8
        }
    }

    /// The offset to use: what was asked for on the command line (`--led-offset`, or a
    /// sweep's current step) wins over the link's own.
    func ledOffsetNs(asked: Double?) -> Int64 {
        Int64(((asked ?? ledOffsetMs) * 1e6).rounded())
    }
}

/// What to do about the adapter, looked at every couple of seconds: it may be plugged in or
/// pulled out at any moment, and it is optional, so nothing here may disturb the controllers
/// on the Mac's own Bluetooth.
enum SenseAdapterWatch {
    enum Action: Equatable { case nothing, open, close }

    /// `allowed`: not switched off for this run. `present`: an adapter is plugged in.
    /// `open`: Halliday is driving one. `alive`: the one being driven still answers.
    /// `failures`: how many times in a row opening it failed.
    static func next(allowed: Bool, present: Bool, open: Bool, alive: Bool, failures: Int) -> Action {
        if open { return (!allowed || !alive) ? .close : .nothing }
        // An adapter that could not be started (no firmware, taken by another program) is
        // tried a few times, then left alone until it is plugged in again.
        guard allowed, present, failures < 3 else { return .nothing }
        return .open
    }
}

/// What the companion shows of the adapter, and what it lets the person do with it.
struct SenseAdapterSummary: Equatable, Sendable {
    enum State: Equatable, Sendable { case absent, starting, ready, failed(String) }
    var state = State.absent
    var pairedLeft = false
    var pairedRight = false
    /// Looking for controllers in pairing mode right now.
    var pairing = false

    /// How long a search for controllers in pairing mode lasts.
    static let pairingSeconds = 60.0

    var value: String {
        switch state {
        case .absent: return "Not plugged in"
        case .starting: return "Starting…"
        case .failed(let why): return "Not working: \(why)"
        case .ready:
            if pairing { return "Looking for a controller…" }
            switch (pairedLeft, pairedRight) {
            case (true, true): return "Ready · both controllers paired"
            case (true, false): return "Ready · left controller paired"
            case (false, true): return "Ready · right controller paired"
            case (false, false): return "Ready · no controller paired yet"
            }
        }
    }

    /// Nil while there is nothing to say about how it is doing (no adapter is not a fault).
    var good: Bool? {
        switch state {
        case .absent, .starting: return nil
        case .ready: return true
        case .failed: return false
        }
    }

    var canPair: Bool { state == .ready }

    /// One controller's line: its battery and which radio it is on.
    static func controllerLine(name: String, battery: Int, charging: Bool, link: SenseLink?, reportsPerSecond: Int) -> String {
        var line = "\(name) · \(battery)%\(charging ? ", charging" : "")"
        switch link {
        case .adapter?: line += reportsPerSecond > 0 ? " · adapter, \(reportsPerSecond) reports a second" : " · adapter"
        case .mac?: line += " · the Mac's Bluetooth"
        case nil: break
        }
        return line
    }
}
