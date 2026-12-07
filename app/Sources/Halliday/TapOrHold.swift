// A button that does one thing when tapped and another when held: the headset's Fn button
// (tap: passthrough; hold: recenter, as holding PS or R does). Pure, so it is tested without a
// headset (tools/test-tap-or-hold.sh).

/// Fed the button's state once a frame. A tap is acted on at the release, since only then is it
/// known not to be a hold; a hold is acted on once, at `holdSeconds`, and its release does nothing.
struct TapOrHold {
    enum Action: Equatable { case tap, hold }

    let holdSeconds: Double
    /// The ring that shows a hold filling starts this long after the press, so a tap shows none.
    let ringDelay: Double
    private var downAt: Double?
    private var fired = false

    init(holdSeconds: Double, ringDelay: Double = 0.2) {
        self.holdSeconds = holdSeconds
        self.ringDelay = min(ringDelay, holdSeconds)
    }

    /// The button's state now; what to do about it, if anything.
    mutating func update(down: Bool, now: Double) -> Action? {
        guard down else {
            defer { downAt = nil; fired = false }
            return downAt != nil && !fired ? .tap : nil
        }
        guard let downAt else { self.downAt = now; return nil }
        if !fired, now - downAt >= holdSeconds {
            fired = true
            return .hold
        }
        return nil
    }

    /// The button can no longer be read (the headset left): a press under way does nothing.
    mutating func cancel() { downAt = nil; fired = false }

    /// How far a hold has come, 0 to 1, for the ring: 0 during a tap's length, and once it fired.
    func progress(now: Double) -> Double {
        guard let downAt, !fired, holdSeconds > ringDelay else { return 0 }
        return min(1, max(0, (now - downAt - ringDelay) / (holdSeconds - ringDelay)))
    }
}
