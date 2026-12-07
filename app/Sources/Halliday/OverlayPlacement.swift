// Where one of Halliday's own panels (Settings, the launcher, Files…) goes in height, so the
// dock never covers its lowest controls. The dock sits nearer than the panels and is drawn over
// them: a tall panel placed by its middle alone ran down behind it, and its bottom rows could
// not be pointed at (Settings, 920 dmm tall, on the headset).

import Foundation

enum OverlayPlacement {
    /// Air between a panel's lower edge and the top of the dock's band, in radians.
    static let gap: Float = 0.02

    /// How far below eye level a panel's middle goes, in degrees (negative: above): `nominal`,
    /// or higher when its lower edge would otherwise come within `gap` of the dock's band.
    /// `surfaceHeight` is the panel's glass in dmm (a millimetre at a metre, so its half is that
    /// angle's tangent at any distance); `dockTop` the top of the dock's band, as a pitch in
    /// radians (`Dock.zoneTop`, negative: below eye level).
    static func below(nominal: Float, surfaceHeight: Float, dockTop: Float) -> Float {
        let half = atan(surfaceHeight / 2 / 1000)
        let lowest = (-(dockTop + gap) - half) * 180 / .pi
        return min(nominal, lowest)
    }
}
