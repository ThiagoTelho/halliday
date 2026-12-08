import Foundation

// The optional Bluetooth adapter: each link's LED timing, and when the adapter is taken or
// let go. Halliday must behave exactly as before when no adapter is plugged in.
@MainActor @main struct SenseLinkTests {
    static var failures = 0
    static func check(_ ok: Bool, _ what: String) {
        if !ok { failures += 1; print("FAIL: \(what)") }
    }

    static func main() {
        // The Mac's Bluetooth keeps the timing it always had.
        check(SenseLink.mac.ledOffsetNs(asked: nil) == 2_300_000, "the Mac's link keeps 2.3 ms")
        // Through the adapter 2.3 ms put the pulses outside the exposures: hands were lost all the time.
        check(SenseLink.adapter.ledOffsetNs(asked: nil) == 800_000, "the adapter's link uses 0.8 ms")
        check(SenseLink.adapter.ledOffsetNs(asked: 5) == 5_000_000 && SenseLink.mac.ledOffsetNs(asked: 0) == 0,
              "an offset asked for wins on both links")

        typealias W = SenseAdapterWatch
        check(W.next(allowed: true, present: false, open: false, alive: false, failures: 0) == .nothing, "no adapter: nothing happens")
        check(W.next(allowed: true, present: true, open: false, alive: false, failures: 0) == .open, "an adapter plugged in is taken")
        check(W.next(allowed: false, present: true, open: false, alive: false, failures: 0) == .nothing, "switched off for the run: left alone")
        check(W.next(allowed: true, present: true, open: true, alive: true, failures: 0) == .nothing, "a working adapter is kept")
        check(W.next(allowed: true, present: false, open: true, alive: false, failures: 0) == .close, "an adapter pulled out is let go")
        check(W.next(allowed: true, present: true, open: true, alive: false, failures: 0) == .close, "an adapter that failed is let go")
        check(W.next(allowed: false, present: true, open: true, alive: true, failures: 0) == .close, "Halliday's controllers stopped: let go")
        check(W.next(allowed: true, present: true, open: false, alive: false, failures: 2) == .open, "a failed start is tried again")
        check(W.next(allowed: true, present: true, open: false, alive: false, failures: 3) == .nothing, "not for ever")

        // What the companion says of the adapter.
        var a = SenseAdapterSummary()
        check(a.value == "Not plugged in" && a.good == nil && !a.canPair, "no adapter is not a fault, and offers no pairing")
        a.state = .starting
        check(a.value == "Starting…" && !a.canPair, "starting")
        a.state = .ready
        check(a.value == "Ready · no controller paired yet" && a.good == true && a.canPair, "ready, nothing paired")
        a.pairedRight = true
        check(a.value == "Ready · right controller paired", "one paired")
        a.pairedLeft = true
        check(a.value == "Ready · both controllers paired", "both paired")
        a.pairing = true
        check(a.value == "Looking for a controller…", "pairing")
        a.state = .failed("the adapter is gone")
        check(a.value == "Not working: the adapter is gone" && a.good == false && !a.canPair, "a failure is said, with why")
        check(SenseAdapterSummary.controllerLine(name: "Left", battery: 80, charging: false, link: .adapter, reportsPerSecond: 398)
              == "Left · 80% · adapter, 398 reports a second", "a controller on the adapter says so, with its rate")
        check(SenseAdapterSummary.controllerLine(name: "Right", battery: 55, charging: true, link: .mac, reportsPerSecond: 0)
              == "Right · 55%, charging · the Mac's Bluetooth", "a controller on the Mac's Bluetooth says so")

        if failures > 0 { exit(1) }
        print("sense link: all passed")
    }
}
