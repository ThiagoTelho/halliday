import Foundation

private func testRequire(_ value: @autoclosure () -> Bool, _ message: String = "Assertion failed") {
    guard value() else { testFailure(message) }
}
private func testFailure(_ message: String) -> Never {
    FileHandle.standardError.write(Data(("FAIL: " + message + "\n").utf8))
    exit(1)
}
private final class Capture: @unchecked Sendable { var values: [CompositorPresentationTelemetry.Summary] = [] }
@main struct CompositorPresentationTelemetryTests {
 static func main() {
    let capture = Capture(), stats = CompositorPresentationTelemetry(window: 3) { capture.values.append($0) }
    stats.configure(epoch: 1, period: 0.01)
    func frame(_ id: UInt64, _ gen: Bool = false) -> CompositorPresentationTelemetry.Frame {
        .init(epoch: 1, pulse: id, scene: id + 100, nativeSequence: 42, generated: gen,
              targetNs: Int64(id)*10_000_000 + 5_000_000, committedNs: Int64(id)*10_000_000 - 1_000_000, drawableWaitNs: 100_000)
    }
    stats.gpu(frame(1), startNs: 9_100_000, endNs: 9_300_000)
    stats.presented(frame(1), atNs: 10_000_000)
    stats.presented(frame(1), atNs: 10_000_000) // duplicate, never a fake zero-ms frame
    stats.presented(frame(2, true), atNs: 20_000_000)
    stats.presented(frame(3), atNs: 40_000_000)
    testRequire(capture.values.count == 1)
    let s = capture.values[0]
    testRequire(s.frames == 3 && s.native == 2 && s.generated == 1)
    testRequire(s.refreshGaps == 1 && s.rejectedCallbacks == 1)
    testRequire(s.intervalMaxMs == 20 && s.intervalP95Ms == 20)
    testRequire(abs(s.gpuQueueP95Ms - 0.1) < 1e-8 && abs(s.gpuWorkP95Ms - 0.2) < 1e-8)
    testRequire(s.lastPulse == 3 && s.lastScene == 103 && s.lastNativeSequence == 42)
    stats.configure(epoch: 2, period: 1.0/90)
    stats.presented(frame(4), atNs: 50_000_000) // retired callback cannot seed the next epoch
    testRequire(capture.values.count == 1)
    for id in 1...3 {
        let start = Int64(id)*11_111_111
        let f = CompositorPresentationTelemetry.Frame(epoch: 2, pulse: UInt64(id), scene: 9,
            nativeSequence: 99, generated: true, targetNs: start+5_555_555, committedNs: start-1_000_000, drawableWaitNs: 0)
        stats.presented(f, atNs: start)
    }
    testRequire(capture.values.count == 2 && capture.values[1].refreshGaps == 0)
    // A lost refresh is reported with the presents around it, the late one last, and what each
    // spent where (worn session, 2026-12-07: a catch now and then, every lost refresh's own
    // work on time, which only these timings could show).
    final class Gaps: @unchecked Sendable { var values: [CompositorPresentationTelemetry.Gap] = [] }
    let gaps = Gaps()
    let told = CompositorPresentationTelemetry(window: 100, gap: { gaps.values.append($0) }) { _ in }
    told.configure(epoch: 7, period: 0.01)
    func step(_ id: UInt64, shownMs: Int64) {
        let pulse = Int64(id) * 10_000_000
        var f = CompositorPresentationTelemetry.Frame(epoch: 7, pulse: id, scene: id + 500, nativeSequence: 1,
            generated: false, targetNs: pulse + 5_000_000, committedNs: pulse + 4_000_000, drawableWaitNs: 3_000_000)
        f.pulseStartNs = pulse; f.beganNs = pulse + 500_000
        told.gpu(f, startNs: pulse + 4_200_000, endNs: pulse + 5_700_000)
        told.presented(f, atNs: shownMs * 1_000_000)
    }
    for id in 1...7 { step(UInt64(id), shownMs: Int64(id) * 10 + 20) }
    testRequire(gaps.values.isEmpty, "no gap while every refresh shows a picture")
    step(8, shownMs: 110) // a refresh late: 20 ms after the one before
    testRequire(gaps.values.count == 1 && gaps.values[0].lost == 1 && gaps.values[0].epoch == 7)
    let around = gaps.values[0].steps
    testRequire(around.count == 5 && around.map(\.pulse) == [4, 5, 6, 7, 8], "the last five, oldest first")
    let late = around[4], before = around[3]
    testRequire(late.scene == 508 && late.interval == 20 && before.interval == 10)
    testRequire(abs(late.pulseToAsk - 0.5) < 1e-9 && abs(late.drawableWait - 3) < 1e-9 && abs(late.encode - 0.5) < 1e-9)
    testRequire(abs(late.gpuQueue - 0.2) < 1e-9 && abs(late.gpuWork - 1.5) < 1e-9)
    testRequire(abs(late.commitToShown - 26) < 1e-9 && abs(before.commitToShown - 16) < 1e-9)
    step(9, shownMs: 150) // three more lost
    testRequire(gaps.values.count == 2 && gaps.values[1].lost == 3)
    testRequire(capture.values[1].generated == 3)
    print("PASS: actual presentation interval gaps, duplicates, epoch/rate retirement, independent GPU feedback and native/generated identities; no synthetic FPS/latency acceptance claim")
 }
}
