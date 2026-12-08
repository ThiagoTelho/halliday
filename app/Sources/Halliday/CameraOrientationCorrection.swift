import Foundation

/// How much of what the cameras see of a controller's orientation is taken at one fix.
///
/// A controller's own orientation drifts between the cameras' looks: its reports come 15 ms
/// apart over Bluetooth, about one in twenty not at all, and a swing turns a long way in a
/// report that never came. The cameras see where it really points and how it leans, 60 times
/// a second. That was eased in by a fixed part a fix (a fifth of the heading, three tenths of
/// the lean): steady at rest, but after a fast swing the pointer trailed the controller by
/// 2 to 4 degrees one time in ten, 5 to 11 one time in a hundred (two play captures,
/// 2026-12-08). A small difference is still eased, so the solver's own grain doesn't shake a
/// hand held still; a large one is taken at once.
struct CameraOrientationCorrection: Equatable {
    /// With the compensation off: the fixed parts, as before 2026-12-08.
    var compensates = true

    static let headingEase: Float = 0.2
    static let leanEase: Float = 0.3
    /// The difference (radians) from which a fix is taken whole: 1.5 degrees.
    static let whole: Float = 1.5 * .pi / 180

    /// The part of a fix's heading taken, the heading shown being `difference` radians off it.
    func headingWeight(difference: Float) -> Float {
        weight(ease: Self.headingEase, difference: difference)
    }

    /// The part of a fix's lean taken, the lean shown being `difference` radians off it.
    func leanWeight(difference: Float) -> Float {
        weight(ease: Self.leanEase, difference: difference)
    }

    private func weight(ease: Float, difference: Float) -> Float {
        guard compensates, difference.isFinite else { return ease }
        return min(1, max(ease, abs(difference) / Self.whole))
    }
}
