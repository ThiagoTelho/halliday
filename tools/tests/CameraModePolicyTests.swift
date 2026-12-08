import Foundation

// Which camera mode Halliday asks the headset for. Measured worn 2026-12-08 with arms
// overhead, out wide and behind the shoulders: all four cameras found the hands in 75 and 78 %
// of exposures where the bottom pair alone found them in 62 and 54 %; passthrough has a
// picture only in the bottom pair's mode.
@MainActor @main struct CameraModePolicyTests {
    static var failures = 0
    static func check(_ ok: Bool, _ what: String) {
        if !ok { failures += 1; print("FAIL: \(what)") }
    }

    static func main() {
        typealias P = CameraModePolicy
        check(P.mode(trackHands: true, wide: true, passthrough: false) == 4, "hands, no passthrough: all four cameras")
        check(P.mode(trackHands: true, wide: true, passthrough: true) == 0x10, "passthrough on: the bottom pair's pictures")
        check(P.mode(trackHands: true, wide: true, passthrough: true, forced: 4) == 4, "--four-cameras holds through passthrough")
        check(P.mode(trackHands: true, wide: true, passthrough: false, forced: 0x10) == 0x10, "--two-cameras holds without passthrough")
        check(P.mode(trackHands: true, wide: false, passthrough: false) == 3, "--narrow-cameras: the four crops")
        check(P.mode(trackHands: true, wide: true, passthrough: false, asked: 1, forced: 4) == 1, "--cameras MODE wins")
        check(P.mode(trackHands: false, wide: true, passthrough: false) == nil, "no hands, no passthrough: cameras off")
        check(P.mode(trackHands: false, wide: true, passthrough: true) == 0x10, "no hands, passthrough: the bottom pair's pictures")
        check(P.mode(trackHands: false, wide: false, passthrough: true) == 1, "no hands, narrow passthrough: mode 1")
        check(P.mode(trackHands: false, wide: true, passthrough: false, forced: 4) == nil, "nothing forced on without hands")

        // The geometry comes from the picture: around a change of mode the old mode's
        // pictures still arrive.
        check(P.geometry(viewWidth: 1000) == .init(fisheyes: true, fourFisheyes: false), "mode 0x10's pictures")
        check(P.geometry(viewWidth: 1024) == .init(fisheyes: true, fourFisheyes: false), "mode 0x10's pictures, padded")
        check(P.geometry(viewWidth: 512) == .init(fisheyes: false, fourFisheyes: true), "mode 4's pictures")
        check(P.geometry(viewWidth: 640) == .init(), "the cropped modes' pictures")
        check(P.geometry(viewWidth: 0) == .init(), "no picture yet")

        // Mode 4: an exposure's top pictures arrive after its bottom ones. Solved at once,
        // nine exposures in ten went without their top cameras.
        check(P.ready(fourFisheyes: false, bottomCounter: 7, topCounters: [nil, nil], waitedNs: 0), "two cameras: nothing to wait for")
        check(!P.ready(fourFisheyes: true, bottomCounter: 7, topCounters: [6, 6], waitedNs: 0), "four: the top pair is still the exposure before")
        check(!P.ready(fourFisheyes: true, bottomCounter: 7, topCounters: [7, 6], waitedNs: 4_000_000), "four: one top picture is not both")
        check(!P.ready(fourFisheyes: true, bottomCounter: 7, topCounters: [nil, nil], waitedNs: 4_000_000), "four: no top picture yet")
        check(P.ready(fourFisheyes: true, bottomCounter: 7, topCounters: [7, 7], waitedNs: 0), "four: all there")
        check(P.ready(fourFisheyes: true, bottomCounter: 7, topCounters: [6, 6], waitedNs: 12_000_000), "four: not waited for past 12 ms")

        if failures > 0 { exit(1) }
        print("camera mode policy: all passed")
    }
}
