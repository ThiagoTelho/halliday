import Foundation

/// Which of the headset's camera modes Halliday asks for, and what a picture's size says of
/// the mode it came in. Pure: no AppKit, no core.
///
/// The headset has no mode with everything (measured 2026-12-08, docs/sense-tracking.md):
/// - 0x10: the two bottom cameras' whole pictures at full size. The only one passthrough can
///   show, and the most precise for hands in front of the body; no top cameras.
/// - 4: all four cameras at half size, exposed so briefly that only the controllers' LEDs
///   show. Hands are found overhead, out wide and behind the shoulders, where the bottom pair
///   does not see; places a little coarser; no picture for passthrough.
/// So the mode follows the need: the bottom pair's pictures while passthrough is on, all four
/// cameras otherwise.
enum CameraModePolicy {
    static let bottomPictures = 0x10
    static let fourCameras = 4

    /// `asked`: `--cameras MODE`, by hand. `forced`: `--four-cameras` or `--two-cameras`, one
    /// mode whatever passthrough does (for comparing). `wide`: not `--narrow-cameras`.
    /// Nil: the cameras are not needed.
    static func mode(trackHands: Bool, wide: Bool, passthrough: Bool, asked: Int? = nil, forced: Int? = nil) -> Int? {
        if let asked { return asked }
        guard trackHands else { return passthrough ? (wide ? bottomPictures : 1) : nil }
        if let forced { return forced }
        guard wide else { return 3 }
        return passthrough ? bottomPictures : fourCameras
    }

    /// What the tracker must be told of an exposure's pictures.
    struct Geometry: Equatable {
        /// The bottom pair's spots are in the raw fisheyes' own pixels (mode 0x10).
        var fisheyes = false
        /// All four cameras' fisheyes at half size (mode 4).
        var fourFisheyes = false
    }

    /// How long an exposure's bottom pictures wait for its top ones before the hands are
    /// looked for without them.
    static let topWaitNs: Int64 = 12_000_000

    /// Whether an exposure can be given to the tracker now. In mode 4 an exposure comes as two
    /// transfers, the bottom pair's pictures and then the top pair's a few milliseconds later:
    /// solved at the first, nine exposures in ten went without their top cameras (measured
    /// 2026-12-08: hands found live in 67 and 69 % of a capture whose replay, with all four,
    /// found them in 75 and 78 %). So the bottom pair waits for the top pair of the same
    /// exposure, but not for long: the next exposure is 16.7 ms away.
    static func ready(fourFisheyes: Bool, bottomCounter: Int, topCounters: [Int?], waitedNs: Int64) -> Bool {
        guard fourFisheyes else { return true }
        if topCounters.count == 2, topCounters.allSatisfy({ $0 == bottomCounter }) { return true }
        return waitedNs >= topWaitNs
    }

    /// From the picture itself, not from the mode asked for: around a change of mode the
    /// pictures of the old one still arrive for a moment, and a tracker told the wrong
    /// geometry puts a hand anywhere. A bottom view is about 1000 pixels wide in mode 0x10,
    /// 512 in mode 4, and 640 in the cropped modes (1 and 3).
    static func geometry(viewWidth: Int) -> Geometry {
        if viewWidth > 700 { return Geometry(fisheyes: true, fourFisheyes: false) }
        if viewWidth > 0, viewWidth <= 520 { return Geometry(fisheyes: false, fourFisheyes: true) }
        return Geometry()
    }
}
