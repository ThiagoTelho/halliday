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
        check(a.value == "Recognized · starting…" && a.recognized == true && !a.canPair, "starting")
        a.state = .ready
        check(a.value == "Ready · no controller paired yet" && a.good == true && a.canPair, "ready, nothing paired")
        a.pairedRight = true
        check(a.value == "Ready · right controller paired", "one paired")
        a.pairedLeft = true
        check(a.value == "Ready · both controllers paired", "both paired")
        a.pairing = true
        check(a.value == "Looking for a controller…", "pairing")
        a.state = .failed("the adapter is gone")
        check(a.value == "Recognized, not working: the adapter is gone" && a.advice != nil && a.good == false && !a.canPair, "a failure is said, with why")
        check(SenseAdapterSummary.controllerLine(name: "Left", battery: 80, charging: false, link: .adapter, reportsPerSecond: 398)
              == "Left · 80% · adapter, 398 reports a second", "a controller on the adapter says so, with its rate")
        check(SenseAdapterSummary.controllerLine(name: "Right", battery: 55, charging: true, link: .mac, reportsPerSecond: 0)
              == "Right · 55%, charging · the Mac's Bluetooth", "a controller on the Mac's Bluetooth says so")

        // Whether Halliday recognizes what is plugged in, said plainly.
        typealias G = SenseAdapterGuide
        var r = SenseAdapterSummary()
        check(r.recognized == nil && r.model == "None" && r.advice?.contains("straight into the Mac") == true, "nothing plugged in: says so, and how")
        r.state = G.state(seen: 2, usb: .init(vendor: 0x0A12, product: 0x0001), driven: .absent)
        check(r.state == .unsupported("0a12:0001") && r.recognized == false && r.good == false && !r.canPair,
              "another Bluetooth adapter: not supported, no pairing offered")
        check(r.value == "Not supported" && r.model.contains("0a12:0001") && r.advice?.contains("Realtek RTL8761B") == true
              && r.advice?.contains("TP-Link UB500") == true && r.advice?.contains("keep working") == true,
              "and what would work, and that the controllers still do")
        check(G.state(seen: 1, usb: nil, driven: .absent) == .starting, "a known adapter just plugged in: starting")
        check(G.state(seen: 1, usb: nil, driven: .unsupported("x")) == .starting, "swapped for a known one: starting")
        check(G.state(seen: 1, usb: nil, driven: .ready) == .ready, "a working one stays ready")
        check(G.state(seen: 1, usb: nil, driven: .failed("why")) == .failed("why"), "a failed one stays failed, with why")
        check(G.state(seen: 0, usb: nil, driven: .ready) == .absent, "pulled out: absent")
        r.state = .ready
        r.usb = .init(vendor: 0x2357, product: 0x0604)
        check(r.model == "TP-Link UB500 (Realtek RTL8761B)", "the recommended adapter by name")
        r.usb = .init(vendor: 0x0BDA, product: 0x8771)
        check(r.model == "Realtek RTL8761B adapter", "another of the same chip by its chip")
        check(r.advice == nil, "ready: nothing to do")

        // What is said of the accessory: optional, what to buy, by chip.
        check(G.whatItIs.hasPrefix("Optional. Halliday works without it"), "the adapter is said to be optional first")
        check(G.whatToBuy.contains("TP-Link UB500") && G.whatToBuy.contains("Realtek RTL8761B") && G.whatToBuy.contains("RTL8761BU"),
              "the recommended adapter and the chip to look for are named")
        check(G.pairingSteps.count == 5 && G.pairingSteps[2].contains("Create and PS") && G.pairingSteps[2].contains("Options and PS"),
              "the pairing steps name both controllers' buttons")

        check(G.backToTheMac.contains("no longer connects to the Mac by itself") && G.backToTheMac.contains("remove it from the list"),
              "going back to the Mac: what was found on the hardware (2026-12-08), and the stale entry")

        // A controller's own lines.
        var c = SenseControllerStatus(name: "Left")
        check(c.value == "Off" && c.linkLine == nil && c.pairingHold == "Create and PS", "a controller that is off")
        c.pairedWithAdapter = true
        check(c.value == "Off · paired with the adapter", "off, but paired with the adapter")
        c.connected = true; c.battery = 80; c.link = .adapter; c.reportsPerSecond = 398
        check(c.value == "80%" && c.linkLine == "On the adapter · 398 reports a second", "on the adapter, with its rate")
        c.link = .mac; c.charging = true
        check(c.value == "80%, charging" && c.linkLine == "On the Mac's Bluetooth · 67 reports a second", "on the Mac's Bluetooth")
        check(SenseControllerStatus(name: "Right").pairingHold == "Options and PS", "the right controller's pairing buttons")

        if failures > 0 { exit(1) }
        print("sense link: all passed")
    }
}
