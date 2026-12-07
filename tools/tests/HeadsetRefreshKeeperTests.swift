// The headset stays at the chosen refresh rate through a change of the Mac's displays
// (found worn 2026-12-07: opening the browser left a headset chosen at 120 Hz at 90).
@main struct HeadsetRefreshKeeperTests {
    static func main() {
        var keeper = HeadsetRefreshKeeper()
        // The fault: 120 chosen, the display back at 90 after the virtual display came.
        precondition(keeper.shouldRestore(wanted: 120, current: 90, available: [90, 120], switching: false, now: 0))
        // Nothing to do at the chosen rate, with no choice, or with no display.
        precondition(!keeper.shouldRestore(wanted: 120, current: 120, available: [90, 120], switching: false, now: 1))
        precondition(!keeper.shouldRestore(wanted: 0, current: 90, available: [90, 120], switching: false, now: 1))
        precondition(!keeper.shouldRestore(wanted: 120, current: nil, available: [90, 120], switching: false, now: 1))
        // A rate the display doesn't offer is never asked for; nor while a switch is under way.
        precondition(!keeper.shouldRestore(wanted: 120, current: 90, available: [90], switching: false, now: 1))
        precondition(!keeper.shouldRestore(wanted: 120, current: 90, available: [90, 120], switching: true, now: 1))
        // Both ways: 90 chosen and the display at 120.
        precondition(keeper.shouldRestore(wanted: 90, current: 120, available: [90, 120], switching: false, now: 2))
        // It never insists: three requests in thirty seconds, then none until they are old.
        precondition(keeper.shouldRestore(wanted: 120, current: 90, available: [90, 120], switching: false, now: 3))
        precondition(!keeper.shouldRestore(wanted: 120, current: 90, available: [90, 120], switching: false, now: 4))
        precondition(!keeper.shouldRestore(wanted: 120, current: 90, available: [90, 120], switching: false, now: 29))
        precondition(keeper.shouldRestore(wanted: 120, current: 90, available: [90, 120], switching: false, now: 31))
        // A new connection starts the count again.
        var refused = HeadsetRefreshKeeper()
        for at in 0..<3 { precondition(refused.shouldRestore(wanted: 120, current: 90, available: [90, 120], switching: false, now: Double(at))) }
        precondition(!refused.shouldRestore(wanted: 120, current: 90, available: [90, 120], switching: false, now: 4))
        refused.reset()
        precondition(refused.shouldRestore(wanted: 120, current: 90, available: [90, 120], switching: false, now: 5))
        print("headset refresh keeper: ok")
    }
}
