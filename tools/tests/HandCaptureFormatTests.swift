// A capture's lines can be read back as written: the benchmark of the controllers' tracking
// is measured from them.
@main struct HandCaptureFormatTests {
    static func main() {
        let bytes: [UInt8] = [0x31, 0x00, 0xff, 0x0a, 0x80]
        let line = bytes.withUnsafeBufferPointer { HandCaptureFormat.report(hand: "left", hostNs: 123_456_789_012, bytes: $0) }
        precondition(line == "report left 123456789012 3100ff0a80")
        let back = HandCaptureFormat.parseReport(line)!
        precondition(back.hand == "left" && back.hostNs == 123_456_789_012 && back.bytes == bytes)
        precondition(HandCaptureFormat.parseReport("fix left 1 2") == nil)
        precondition(HandCaptureFormat.parseReport("report left 1 abc") == nil)
        precondition(HandCaptureFormat.parseReport("report left 1 zz") == nil)

        let fix = HandCaptureFormat.fix(hand: "right", exposureNs: 5, counter: 7, inHead: [0.1, -0.25, -0.4],
            inRoom: [1, 1.5, -2.000004], heading: -0.5, tilt: [0.01, -0.02], sightings: 14, rms: 0.9)
        precondition(fix == "fix right 5 7 0.10000,-0.25000,-0.40000 1.00000,1.50000,-2.00000 -0.50000 0.01000,-0.02000 14 0.90000", fix)
        let pose = HandCaptureFormat.pose(hand: "left", nowNs: 10, targetNs: 60, position: [0, 1.2, -0.3],
            orientation: [0, 0, 0, 1], seen: false)
        precondition(pose == "pose left 10 60 0.00000,1.20000,-0.30000 0.00000,0.00000,0.00000,1.00000 0", pose)
        // Small negatives keep their sign; nothing is written with an exponent.
        let small = HandCaptureFormat.pose(hand: "left", nowNs: 1, targetNs: 2, position: [-0.00004, 1e-9, .nan],
            orientation: [0, 0, 0, 1], seen: true)
        precondition(small.contains("-0.00004,0.00000,0 "), small)
        print("hand capture format: ok")
    }
}
