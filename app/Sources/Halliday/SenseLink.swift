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
    /// `unsupported`: a USB Bluetooth adapter is plugged in that Halliday has no support for
    /// (its USB id, for the person to look up or report).
    enum State: Equatable, Sendable { case absent, unsupported(String), starting, ready, failed(String) }
    var state = State.absent
    /// The adapter's USB vendor and product, once one is recognized.
    var usb: SenseAdapterGuide.USB?
    var pairedLeft = false
    var pairedRight = false
    /// Looking for controllers in pairing mode right now.
    var pairing = false

    /// How long a search for controllers in pairing mode lasts.
    static let pairingSeconds = 60.0

    /// One line: what Halliday sees and how it is doing.
    var value: String {
        switch state {
        case .absent: return "Not plugged in"
        case .unsupported: return "Not supported"
        case .starting: return "Recognized · starting…"
        case .failed(let why): return "Recognized, not working: \(why)"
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

    /// Whether Halliday recognizes what is plugged in: nil with nothing plugged in.
    var recognized: Bool? {
        switch state {
        case .absent: return nil
        case .unsupported: return false
        case .starting, .ready, .failed: return true
        }
    }

    /// What is plugged in, by name.
    var model: String {
        switch state {
        case .absent: return "None"
        case .unsupported(let id): return "A Bluetooth adapter Halliday can't use (USB \(id))"
        case .starting, .ready, .failed: return usb.map(SenseAdapterGuide.name) ?? SenseAdapterGuide.chipset + " adapter"
        }
    }

    /// What the person can do about the state it is in; nil when there is nothing to do.
    var advice: String? {
        switch state {
        case .absent:
            return "Plug the adapter straight into the Mac (not into a hub: the link dropped there). Halliday finds it within a couple of seconds."
        case .unsupported:
            return "Halliday drives adapters built on \(SenseAdapterGuide.chipset) only, such as the \(SenseAdapterGuide.recommended). This one is left alone, and the controllers keep working on the Mac's own Bluetooth."
        case .starting:
            return nil
        case .failed:
            return "Unplug it and plug it in again, straight into the Mac. If another program is using it, close that program first. Meanwhile the controllers work on the Mac's own Bluetooth."
        case .ready:
            return nil
        }
    }

    /// Nil while there is nothing to say about how it is doing (no adapter is not a fault).
    var good: Bool? {
        switch state {
        case .absent, .starting: return nil
        case .ready: return true
        case .unsupported, .failed: return false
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

/// One controller as the companion's Controllers section shows it.
struct SenseControllerStatus: Equatable, Sendable {
    var name: String
    var connected = false
    var battery = 0
    var charging = false
    var link: SenseLink?
    var reportsPerSecond = 0
    /// Paired with the adapter (whether or not it is connected now).
    var pairedWithAdapter = false

    var value: String {
        guard connected else { return pairedWithAdapter ? "Off · paired with the adapter" : "Off" }
        return "\(battery)%\(charging ? ", charging" : "")"
    }

    /// Which radio it is on, and how often it is heard.
    var linkLine: String? {
        guard connected else { return nil }
        switch link {
        case .adapter?: return reportsPerSecond > 0 ? "On the adapter · \(reportsPerSecond) reports a second" : "On the adapter"
        case .mac?: return "On the Mac's Bluetooth · \(SenseAdapterGuide.macReports) reports a second"
        case nil: return "Connected by cable"
        }
    }

    /// What pressing its pair button asks of the person.
    var pairingHold: String { name == "Left" ? "Create and PS" : "Options and PS" }
}

/// What Halliday tells people about the adapter, in the companion and in the documents.
enum SenseAdapterGuide {
    struct USB: Equatable, Sendable { var vendor: UInt16; var product: UInt16 }

    /// The adapter Halliday is developed and measured with.
    static let recommended = "TP-Link UB500"
    /// The only family of chips supported so far.
    static let chipset = "Realtek RTL8761B"
    /// How the chip is usually named on a box or in a listing.
    static let chipsetOnTheBox = "RTL8761B or RTL8761BU"
    static let macReports = 67
    static let adapterReports = 400

    static let whatItIs = "Optional. Halliday works without it: the controllers then use the Mac's own Bluetooth, which hears each of them \(macReports) times a second. A USB Bluetooth adapter that Halliday drives itself hears them about \(adapterReports) times a second, so hands follow much closer in fast games."
    static let whatToBuy = "Recommended: the \(recommended). Any adapter built on the \(chipset) chip (sold as \(chipsetOnTheBox)) should work; other chips are not supported yet."
    static let backToTheMac = "A controller paired with the adapter no longer connects to the Mac by itself. To use it with the Mac's own Bluetooth again: forget it here, remove it from the list in System Settings → Bluetooth if it is still there, then pair it there again."
    static let looksByItself = "Halliday also looks by itself every two seconds, plugged in or pulled out at any time."

    /// The steps to pair a controller with the adapter, in order.
    static let pairingSteps = [
        "Plug the adapter straight into the Mac and wait for “Ready” above.",
        "Press “Pair a controller”. Halliday looks for one minute.",
        "On the controller, hold Create and PS together (left) or Options and PS (right) until its light blinks fast.",
        "It connects by itself. Repeat for the other controller.",
        "From then on a press of PS connects it, and it switches off when Halliday quits."
    ]

    /// The adapter's name by its USB id.
    static func name(_ usb: USB) -> String {
        switch (usb.vendor, usb.product) {
        case (0x2357, 0x0604): return "\(recommended) (\(chipset))"
        default: return "\(chipset) adapter"
        }
    }

    static func id(_ usb: USB) -> String {
        String(format: "%04x:%04x", usb.vendor, usb.product)
    }

    /// The state for what the core's look at USB found (0 nothing, 1 known, 2 another
    /// Bluetooth adapter), keeping what is known of an adapter being driven.
    static func state(seen: Int, usb: USB?, driven: SenseAdapterSummary.State) -> SenseAdapterSummary.State {
        switch seen {
        case 1:
            switch driven {
            case .absent, .unsupported: return .starting
            default: return driven
            }
        case 2: return .unsupported(usb.map(id) ?? "unknown")
        default: return .absent
        }
    }
}
