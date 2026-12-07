// A tall panel's lower edge stays above the dock (found on the headset, 2026-12-07: the dock
// covered the bottom rows of Settings, which could not be pointed at).

import Foundation

@main struct OverlayPlacementTests {
    static func main() {
        // The dock's band as the app has it: 27° below eye level, 96 dmm tall, a little air.
        let dockTop: Float = -27 * .pi / 180 + 0.048 + 0.035

        /// The pitch of a panel's lower edge, in radians, placed `below` degrees under eye level.
        func lowerEdge(_ below: Float, _ height: Float) -> Float { -below * .pi / 180 - atan(height / 2000) }

        // Settings (920 dmm) at its nominal 4° ran 8° into the dock's band: that was the fault.
        precondition(lowerEdge(4, 920) < dockTop)
        let settings = OverlayPlacement.below(nominal: 4, surfaceHeight: 920, dockTop: dockTop)
        precondition(settings < 4)
        precondition(lowerEdge(settings, 920) >= dockTop + OverlayPlacement.gap - 1e-4)
        // No higher than it must be: its edge sits at the gap.
        precondition(abs(lowerEdge(settings, 920) - (dockTop + OverlayPlacement.gap)) < 1e-4)

        // Every panel height in use clears the band.
        for height: Float in [300, 452, 600, 620, 660, 668, 680, 700, 920, 1200] {
            let below = OverlayPlacement.below(nominal: 4, surfaceHeight: height, dockTop: dockTop)
            precondition(lowerEdge(below, height) >= dockTop + OverlayPlacement.gap - 1e-4)
        }

        // A short panel stays where it was designed to be.
        precondition(OverlayPlacement.below(nominal: 6, surfaceHeight: 300, dockTop: dockTop) == 6)
        precondition(OverlayPlacement.below(nominal: 6, surfaceHeight: 452, dockTop: dockTop) == 6)

        // A lower dock asks less of a panel; a higher one more.
        let lowDock = OverlayPlacement.below(nominal: 4, surfaceHeight: 920, dockTop: dockTop - 0.1)
        let highDock = OverlayPlacement.below(nominal: 4, surfaceHeight: 920, dockTop: dockTop + 0.1)
        precondition(highDock < settings && settings < lowDock)
        print("overlay placement: ok")
    }
}
