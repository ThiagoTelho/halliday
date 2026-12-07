// The headset's Fn button: a tap switches passthrough, a hold recenters (issue #22's request).
@main struct TapOrHoldTests {
    static func main() {
        // A tap: nothing at the press, the tap at the release, and only once.
        var fn = TapOrHold(holdSeconds: 0.8)
        precondition(fn.update(down: true, now: 10.00) == nil)
        precondition(fn.update(down: true, now: 10.10) == nil)
        precondition(fn.progress(now: 10.10) == 0, "a tap shows no ring")
        precondition(fn.update(down: false, now: 10.15) == .tap)
        precondition(fn.update(down: false, now: 10.16) == nil)

        // A hold: once, at its time, while still down; the release after it is not a tap.
        precondition(fn.update(down: true, now: 20.0) == nil)
        precondition(fn.update(down: true, now: 20.5) == nil)
        let half = fn.progress(now: 20.5)
        precondition(half > 0.4 && half < 0.6, "the ring fills over the hold")
        precondition(fn.update(down: true, now: 20.79) == nil)
        precondition(fn.update(down: true, now: 20.8) == .hold)
        precondition(fn.progress(now: 20.9) == 0, "the ring is gone once it fired")
        precondition(fn.update(down: true, now: 25.0) == nil, "a long hold fires once")
        precondition(fn.update(down: false, now: 25.1) == nil, "a hold's release is not a tap")

        // The next press starts afresh, whatever came before.
        precondition(fn.update(down: true, now: 30.0) == nil)
        precondition(fn.update(down: false, now: 30.7) == .tap, "just short of a hold is a tap")

        // The headset left with the button down: nothing happens, then or when it comes back.
        precondition(fn.update(down: true, now: 40.0) == nil)
        fn.cancel()
        precondition(fn.progress(now: 40.5) == 0)
        precondition(fn.update(down: false, now: 41.0) == nil)
        precondition(fn.update(down: true, now: 50.0) == nil, "a press already down at the return starts then")
        precondition(fn.update(down: true, now: 50.5) == nil)
        precondition(fn.update(down: true, now: 50.9) == .hold)

        // Frames far apart (a stall): the hold still fires at the first frame past its time.
        var slow = TapOrHold(holdSeconds: 0.8)
        precondition(slow.update(down: true, now: 0) == nil)
        precondition(slow.update(down: true, now: 3) == .hold)
        print("PASS: Fn tapped acts at its release, held acts once at its time and never as a tap; the ring shows only for a hold; a headset that leaves cancels the press")
    }
}
