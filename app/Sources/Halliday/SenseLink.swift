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
