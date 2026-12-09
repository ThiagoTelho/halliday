import Foundation
import CHallidayCore

/// The optional USB Bluetooth adapter for the Sense controllers, driven by Halliday's own
/// Bluetooth host in the core (`adapter/` there): macOS leaves such an adapter alone, and its
/// own Bluetooth holds two controllers at a report every 15 ms where the adapter gives one
/// every 2.5. This is the app's handle on it: the controllers' reports in, Halliday's reports
/// out, pairing. Nothing here touches the Mac's Bluetooth or the network.
final class SenseAdapter: @unchecked Sendable {
    /// Called on the adapter's threads, one at a time. They must not call back into this
    /// adapter on that thread (`output`, `feature`, `close`…): hand the work to a queue.
    var onConnected: ((Int) -> Void)?
    var onDisconnected: ((Int) -> Void)?
    var onReport: ((Int, UnsafeBufferPointer<UInt8>, Int64) -> Void)?
    /// The adapter is ready (true: its firmware was loaded just now), or failed (why).
    var onReady: ((Bool) -> Void)?
    var onFailed: ((String) -> Void)?
    /// A controller in pairing mode was found, or the paired controllers changed.
    var onPairing: (() -> Void)?

    private var handle: OpaquePointer?
    private let lock = NSLock()
    private var featureAnswers: [Int: [UInt8]] = [:]
    private let featureArrived = NSCondition()

    /// Where the paired controllers are kept, and the folder holding the adapter's firmware.
    static var keysFile: URL {
        if let path = argument("--adapter-keys") { return URL(fileURLWithPath: path) }
        return FileManager.default.urls(for: .applicationSupportDirectory, in: .userDomainMask)[0]
            .appendingPathComponent("Halliday/Controllers/adapter-pairings.txt")
    }
    static var firmwareFolder: URL? {
        if let path = argument("--adapter-firmware") { return URL(fileURLWithPath: path) }
        return Bundle.main.resourceURL?.appendingPathComponent("adapter")
    }
    private static func argument(_ name: String) -> String? {
        let a = CommandLine.arguments
        return a.firstIndex(of: name).flatMap { $0 + 1 < a.count ? a[$0 + 1] : nil }
    }

    static var isPresent: Bool { halliday_adapter_present() }

    /// What is plugged in: 0 no USB Bluetooth adapter, 1 one Halliday drives, 2 a Bluetooth
    /// adapter it has no support for, with its USB id. Reads descriptors only.
    static func look() -> (seen: Int, usb: SenseAdapterGuide.USB?) {
        var vendor: UInt16 = 0, product: UInt16 = 0
        let seen = Int(halliday_adapter_look(&vendor, &product))
        return (seen, seen == 0 ? nil : .init(vendor: vendor, product: product))
    }

    /// Takes the adapter and starts it; false when there is none or it can't be taken. Set
    /// the callbacks first.
    func open() -> Bool {
        let folder = Self.firmwareFolder
        let firmware = folder.flatMap { try? Data(contentsOf: $0.appendingPathComponent("rtl8761bu_fw.bin")) } ?? Data()
        let config = folder.flatMap { try? Data(contentsOf: $0.appendingPathComponent("rtl8761bu_config.bin")) } ?? Data()
        let context = Unmanaged.passUnretained(self).toOpaque()
        let opened: OpaquePointer? = Self.keysFile.path.withCString { keys in
            firmware.withUnsafeBytes { fw in
                config.withUnsafeBytes { cfg in
                    halliday_adapter_open(keys, fw.bindMemory(to: UInt8.self).baseAddress, fw.count,
                                          cfg.bindMemory(to: UInt8.self).baseAddress, cfg.count, { context, kind, hand, bytes, length, hostNs in
                        guard let context else { return }
                        Unmanaged<SenseAdapter>.fromOpaque(context).takeUnretainedValue()
                            .receive(kind: kind, hand: Int(hand), UnsafeBufferPointer(start: bytes, count: length), hostNs)
                    }, context)
                }
            }
        }
        lock.lock(); handle = opened; lock.unlock()
        return opened != nil
    }

    /// Ends the controllers' links and lets the adapter go. Not from a callback.
    func close() {
        lock.lock(); let h = handle; handle = nil; lock.unlock()
        if let h { halliday_adapter_close(h) }
    }

    deinit { close() }

    var isAlive: Bool {
        lock.lock(); defer { lock.unlock() }
        return handle.map { halliday_adapter_alive($0) } ?? false
    }

    private func with<T>(_ otherwise: T, _ body: (OpaquePointer) -> T) -> T {
        lock.lock(); defer { lock.unlock() }
        guard let handle else { return otherwise }
        return body(handle)
    }

    @discardableResult
    func output(hand: Int, _ report: [UInt8]) -> Bool {
        with(false) { halliday_adapter_output($0, Int32(hand), report, report.count) }
    }

    @discardableResult
    func setFeature(hand: Int, _ report: [UInt8]) -> Bool {
        with(false) { halliday_adapter_set_feature($0, Int32(hand), report, report.count) }
    }

    /// Asks a controller for a feature report and waits for it, at most `timeout` seconds.
    func feature(hand: Int, id: UInt8, size: Int, timeout: TimeInterval = 1.0) -> [UInt8]? {
        featureArrived.lock(); featureAnswers[hand] = nil; featureArrived.unlock()
        guard with(false, { halliday_adapter_get_feature($0, Int32(hand), id, UInt16(clamping: size)) }) else { return nil }
        let deadline = Date().addingTimeInterval(timeout)
        featureArrived.lock(); defer { featureArrived.unlock() }
        while featureAnswers[hand] == nil {
            if !featureArrived.wait(until: deadline) { break }
        }
        let answer = featureAnswers[hand]
        featureAnswers[hand] = nil
        return answer?.first == id ? answer : nil
    }

    func setPairing(_ on: Bool) { with(()) { halliday_adapter_set_pairing($0, on) } }
    /// Whether the left and the right controller are paired with the adapter.
    var paired: (left: Bool, right: Bool) {
        let bits = with(UInt32(0)) { halliday_adapter_paired($0) }
        return (bits & 1 != 0, bits & 2 != 0)
    }
    func forget(hand: Int) { with(()) { halliday_adapter_forget($0, Int32(hand)) } }

    private func receive(kind: Int32, hand: Int, _ bytes: UnsafeBufferPointer<UInt8>, _ hostNs: Int64) {
        let text = { String(decoding: bytes, as: UTF8.self) }
        switch kind {
        case 1: if hand >= 0 { onReport?(hand, bytes, hostNs) }
        case 2: if hand >= 0 { onConnected?(hand) }
        case 3: if hand >= 0 { onDisconnected?(hand) }
        case 4:
            guard hand >= 0 else { return }
            featureArrived.lock()
            featureAnswers[hand] = Array(bytes)
            featureArrived.broadcast()
            featureArrived.unlock()
        case 5: onReady?(bytes.first == 1)
        case 6: onFailed?(text())
        case 7: log("[sense] adapter: \(text())")
        case 8, 9: onPairing?()
        default: break
        }
    }
}
