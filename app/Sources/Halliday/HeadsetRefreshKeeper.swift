/// Keeps the headset at the refresh rate the person chose.
///
/// macOS puts the headset's display back at its default rate, 90 Hz, when the Mac's displays
/// are rearranged: opening Halliday's browser makes a virtual display, and a headset chosen at
/// 120 Hz was at 90 from then on, nothing asking for 120 again (found 2026-12-07: every
/// session with the browser ran at 90 whatever the setting said). After a change of displays
/// the app asks this whether to request the chosen rate again.
///
/// It never insists: a rate macOS keeps refusing is asked for at most `limit` times in
/// `window` seconds, so a headset that can't hold it is left at what it has.
struct HeadsetRefreshKeeper {
    static let limit = 3
    static let window = 30.0

    private var asked: [Double] = []

    /// True when the chosen rate should be requested again now (and counts the request).
    /// `wanted` is the saved choice (0: none), `current` the display's rate now, `available`
    /// the rates the display offers, `switching` whether a request is already under way.
    mutating func shouldRestore(wanted: Int, current: Int?, available: [Int],
                                switching: Bool, now: Double) -> Bool {
        guard wanted == 90 || wanted == 120, let current, current != wanted,
              available.contains(wanted), !switching else { return false }
        asked.removeAll { now - $0 > Self.window }
        guard asked.count < Self.limit else { return false }
        asked.append(now)
        return true
    }

    /// A new connection of the headset starts the count again.
    mutating func reset() { asked.removeAll() }
}
