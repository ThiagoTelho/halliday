import Foundation

/// Bounded observed presentation telemetry. Refresh gaps describe intervals
/// between actual presented callbacks, not game FPS or a claimed photon time.
final class CompositorPresentationTelemetry: @unchecked Sendable {
    struct Frame: Sendable {
        let epoch: UInt64
        let pulse: UInt64
        let scene: UInt64
        let nativeSequence: UInt64
        let generated: Bool
        let targetNs: Int64
        let committedNs: Int64
        let drawableWaitNs: Int64
        /// When the refresh's pulse arrived and when its drawable was asked for (0: not known).
        var pulseStartNs: Int64 = 0
        var beganNs: Int64 = 0
    }
    /// One present as the gap report tells it: all times in ms.
    struct Step: Sendable, Equatable {
        let pulse: UInt64
        let scene: UInt64
        /// From the pulse to asking for a drawable, waiting for it, and from having it to the commit.
        let pulseToAsk: Double, drawableWait: Double, encode: Double
        /// On the GPU: waiting, working (nan: its callback hadn't come).
        var gpuQueue: Double, gpuWork: Double
        let commitToShown: Double
        /// Since the present before.
        let interval: Double
    }
    /// A refresh lost: the presents around it, oldest first, the last one the late one.
    struct Gap: Sendable { let epoch: UInt64; let lost: Int; let steps: [Step] }
    struct Summary: Sendable {
        let epoch: UInt64
        let frames: Int
        let native: Int
        let generated: Int
        let refreshGaps: Int
        let rejectedCallbacks: Int
        let intervalP50Ms: Double
        let intervalP95Ms: Double
        let intervalP99Ms: Double
        let intervalMaxMs: Double
        let commitToPresentP95Ms: Double
        let gpuQueueP95Ms: Double
        let gpuWorkP95Ms: Double
        let targetErrorP95Ms: Double
        let drawableWaitP95Ms: Double
        let lastPulse: UInt64
        let lastScene: UInt64
        let lastNativeSequence: UInt64
    }
    private let lock = NSLock()
    private let window: Int
    private let report: @Sendable (Summary) -> Void
    private let gap: (@Sendable (Gap) -> Void)?
    private var gpuTimes: [UInt64: (queue: Double, work: Double)] = [:]
    private var steps: [Step] = []
    private var epoch: UInt64 = 0
    private var periodNs: Int64 = 8_333_333
    private var previousPresented: Int64?
    private var frames = 0, native = 0, generated = 0, gaps = 0, rejected = 0
    private var intervals: [Double] = [], lead: [Double] = [], gpuQueue: [Double] = []
    private var gpuWork: [Double] = [], targetError: [Double] = [], drawableWait: [Double] = []
    init(window: Int = 600, gap: (@Sendable (Gap) -> Void)? = nil, report: @escaping @Sendable (Summary) -> Void) {
        precondition(window >= 2 && window <= 10_000)
        self.window = window; self.report = report; self.gap = gap
    }
    func configure(epoch: UInt64, period: Double) {
        guard epoch > 0, period.isFinite, period > 0, period < 1 else { return }
        lock.lock(); defer { lock.unlock() }
        let ns = Int64((period * 1e9).rounded())
        guard self.epoch != epoch || periodNs != ns else { return }
        self.epoch = epoch; periodNs = ns; previousPresented = nil
        gpuTimes.removeAll(keepingCapacity: true); steps.removeAll(keepingCapacity: true)
        clearWindow()
    }
    private func clearWindow() {
        frames = 0; native = 0; generated = 0; gaps = 0; rejected = 0
        intervals.removeAll(keepingCapacity: true); lead.removeAll(keepingCapacity: true)
        gpuQueue.removeAll(keepingCapacity: true); gpuWork.removeAll(keepingCapacity: true)
        targetError.removeAll(keepingCapacity: true); drawableWait.removeAll(keepingCapacity: true)
    }
    func gpu(_ frame: Frame, startNs: Int64, endNs: Int64) {
        lock.lock(); defer { lock.unlock() }
        guard frame.epoch == epoch, startNs > 0, endNs >= startNs else { return }
        // GPU feedback can arrive before or after presented feedback; these
        // distributions explicitly describe the bounded GPU callback window.
        if startNs >= frame.committedNs && gpuQueue.count < window * 2 {
            gpuQueue.append(Double(startNs - frame.committedNs) / 1e6)
        }
        if gpuWork.count < window * 2 { gpuWork.append(Double(endNs - startNs) / 1e6) }
        let times = (queue: Double(startNs - frame.committedNs) / 1e6, work: Double(endNs - startNs) / 1e6)
        if let at = steps.lastIndex(where: { $0.pulse == frame.pulse }) {
            steps[at].gpuQueue = times.queue; steps[at].gpuWork = times.work
        } else {
            if gpuTimes.count > 16 { gpuTimes.removeAll(keepingCapacity: true) }
            gpuTimes[frame.pulse] = times
        }
    }
    func presented(_ frame: Frame, atNs shown: Int64) {
        lock.lock()
        guard frame.epoch == epoch, shown > frame.committedNs else { lock.unlock(); return }
        var lost = 0, interval = Double.nan
        if let previous = previousPresented {
            guard shown > previous else { rejected += 1; lock.unlock(); return }
            let delta = shown - previous
            interval = Double(delta) / 1e6
            intervals.append(interval)
            if delta > periodNs + periodNs / 2 {
                lost = max(1, Int((Double(delta) / Double(periodNs)).rounded()) - 1)
                gaps += lost
            }
        }
        let ms = { (a: Int64, b: Int64) -> Double in a > 0 && b > 0 ? Double(b - a) / 1e6 : .nan }
        let times = gpuTimes.removeValue(forKey: frame.pulse)
        steps.append(Step(pulse: frame.pulse, scene: frame.scene,
            pulseToAsk: ms(frame.pulseStartNs, frame.beganNs), drawableWait: Double(max(0, frame.drawableWaitNs)) / 1e6,
            encode: frame.beganNs > 0 ? ms(frame.beganNs + max(0, frame.drawableWaitNs), frame.committedNs) : .nan,
            gpuQueue: times?.queue ?? .nan, gpuWork: times?.work ?? .nan,
            commitToShown: Double(shown - frame.committedNs) / 1e6, interval: interval))
        if steps.count > 5 { steps.removeFirst(steps.count - 5) }
        let lostGap = lost > 0 ? Gap(epoch: epoch, lost: lost, steps: steps) : nil
        previousPresented = shown
        frames += 1
        if frame.generated { generated += 1 } else { native += 1 }
        lead.append(Double(shown - frame.committedNs) / 1e6)
        // targetNs uses the existing scanout-centre convention. Actual
        // presentedTime marks presentation start, not the middle row/photons.
        targetError.append(Double(shown + periodNs / 2 - frame.targetNs) / 1e6)
        drawableWait.append(Double(max(0, frame.drawableWaitNs)) / 1e6)
        guard frames == window else { lock.unlock(); if let lostGap { gap?(lostGap) }; return }
        func percentile(_ a: [Double], _ p: Double) -> Double {
            guard !a.isEmpty else { return .nan }
            let s = a.sorted(); return s[min(s.count - 1, Int((Double(s.count - 1) * p).rounded()))]
        }
        let summary = Summary(epoch: epoch, frames: frames, native: native, generated: generated,
            refreshGaps: gaps, rejectedCallbacks: rejected,
            intervalP50Ms: percentile(intervals, 0.5), intervalP95Ms: percentile(intervals, 0.95), intervalP99Ms: percentile(intervals, 0.99), intervalMaxMs: intervals.max() ?? .nan,
            commitToPresentP95Ms: percentile(lead, 0.95), gpuQueueP95Ms: percentile(gpuQueue, 0.95),
            gpuWorkP95Ms: percentile(gpuWork, 0.95), targetErrorP95Ms: percentile(targetError, 0.95),
            drawableWaitP95Ms: percentile(drawableWait, 0.95), lastPulse: frame.pulse,
            lastScene: frame.scene, lastNativeSequence: frame.nativeSequence)
        clearWindow(); lock.unlock()
        if let lostGap { gap?(lostGap) }
        report(summary) // never invoke user/log code while the telemetry lock is held
    }
}
