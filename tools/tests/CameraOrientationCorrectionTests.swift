// What the cameras see of a controller's orientation is eased in while it is close to what is
// shown and taken whole once it is far: the pointer trailed a fast swing by 5 to 11 degrees
// one time in a hundred with the fixed easing (worn sessions of 2026-12-07).
@main struct CameraOrientationCorrectionTests {
    static func main() {
        let degree = Float.pi / 180
        let on = CameraOrientationCorrection(compensates: true)
        let off = CameraOrientationCorrection(compensates: false)

        // At rest (the solver's grain, a few tenths of a degree): eased as before.
        precondition(on.headingWeight(difference: 0.2 * degree) == CameraOrientationCorrection.headingEase)
        precondition(on.leanWeight(difference: 0.3 * degree) == CameraOrientationCorrection.leanEase)
        // After a swing: the whole fix, either way round.
        precondition(on.headingWeight(difference: 4 * degree) == 1)
        precondition(on.headingWeight(difference: -4 * degree) == 1)
        precondition(on.leanWeight(difference: 6 * degree) == 1)
        // Between: more with the difference, never less than the easing.
        var last: Float = 0
        for tenth in 0...30 {
            let w = on.leanWeight(difference: Float(tenth) * 0.1 * degree)
            precondition(w >= last && w >= CameraOrientationCorrection.leanEase && w <= 1)
            last = w
        }
        // Switched off: the fixed parts, whatever the difference.
        for d in [Float(0), 1 * degree, 10 * degree] {
            precondition(off.headingWeight(difference: d) == CameraOrientationCorrection.headingEase)
            precondition(off.leanWeight(difference: d) == CameraOrientationCorrection.leanEase)
        }
        // A difference that is no number changes nothing.
        precondition(on.leanWeight(difference: .nan) == CameraOrientationCorrection.leanEase)

        // A swing's error is gone in one fix, not in ten: eased by a fixed 0.3 a 6-degree lean
        // is still over a degree off five fixes later.
        var shown: Float = 0, eased: Float = 0
        let seen = 6 * degree
        for _ in 0..<5 {
            shown += (seen - shown) * on.leanWeight(difference: seen - shown)
            eased += (seen - eased) * off.leanWeight(difference: seen - eased)
        }
        precondition(abs(seen - shown) < 0.01 * degree)
        precondition(abs(seen - eased) > 1 * degree)
        print("camera orientation correction: ok")
    }
}
