// HEVC labelled `hev1`: the same picture as `hvc1`, but macOS refuses the label (no picture in
// Finder, the sound alone in AVPlayer), while VLC takes both. When such a file already carries
// its parameter sets in the sample entry (its `hvcC` box has them), the label is the only thing
// in the way, so Halliday plays the file as it is: AVFoundation reads it through a resource
// loader (`AVAssetResourceLoaderDelegate`, a URL of Halliday's own scheme) that serves the
// file's bytes with each `hev1` sample entry's four letters read as `hvc1` (`dvhe` as `dvh1`,
// Dolby Vision's pair). Nothing is copied or converted, and the file isn't changed. Found
// 2026-12-01: such files took hours to convert where a four-letter label was all it needed.

import AVFoundation
import UniformTypeIdentifiers

final class RelabeledVideo: NSObject, AVAssetResourceLoaderDelegate, @unchecked Sendable {
    static let scheme = "halliday-hvc1"

    let file: URL
    /// Where each label to read differently starts in the file, and what to read there.
    private let patches: [(offset: UInt64, label: [UInt8])]
    private let length: UInt64
    private let contentType: String
    private let queue = DispatchQueue(label: "halliday.relabel")

    private init(file: URL, patches: [(UInt64, [UInt8])], length: UInt64) {
        self.file = file
        self.patches = patches
        self.length = length
        contentType = UTType(filenameExtension: file.pathExtension)?.identifier ?? UTType.mpeg4Movie.identifier
    }

    // The readers made so far, kept alive (an asset holds its loader's delegate weakly).
    private static let lock = NSLock()
    nonisolated(unsafe) private static var kept: [URL: RelabeledVideo] = [:]
    nonisolated(unsafe) private static var checked: [URL: Bool] = [:]

    /// The reader for a local file whose HEVC is labelled `hev1` and needs nothing else; nil for
    /// any other file. The file's boxes are read once per run.
    static func relabeled(_ url: URL) -> RelabeledVideo? {
        guard url.isFileURL else { return nil }
        lock.lock()
        if let r = kept[url] { lock.unlock(); return r }
        if checked[url] == false { lock.unlock(); return nil }
        lock.unlock()
        let found = labels(in: url)
        lock.lock()
        defer { lock.unlock() }
        checked[url] = found != nil
        guard let found, let size = (try? FileManager.default.attributesOfItem(atPath: url.path))?[.size] as? NSNumber else { return nil }
        let r = RelabeledVideo(file: url, patches: found, length: size.uint64Value)
        kept[url] = r
        return r
    }

    /// An asset for a video: read through the relabelling reader when its HEVC is labelled
    /// `hev1`, as it is otherwise.
    static func asset(for url: URL, options: [String: Any]? = nil) -> AVURLAsset {
        guard let r = relabeled(url) else { return AVURLAsset(url: url, options: options) }
        return r.asset()
    }

    func asset() -> AVURLAsset {
        var c = URLComponents()
        c.scheme = Self.scheme
        c.path = file.path
        let asset = AVURLAsset(url: c.url ?? file)
        asset.resourceLoader.setDelegate(self, queue: queue)
        return asset
    }

    /// The `hev1`/`dvhe` sample entries of an MP4 or QuickTime file whose `hvcC` holds its
    /// parameter sets (one without them, in-band only, isn't helped by the label: nil). Only
    /// box headers and the sample descriptions are read.
    static func labels(in url: URL) -> [(UInt64, [UInt8])]? {
        guard let h = try? FileHandle(forReadingFrom: url) else { return nil }
        defer { try? h.close() }
        guard let end = try? h.seekToEnd() else { return nil }
        func read(_ at: UInt64, _ n: Int) -> [UInt8]? {
            guard (try? h.seek(toOffset: at)) != nil, let d = try? h.read(upToCount: n), d.count == n else { return nil }
            return [UInt8](d)
        }
        func be(_ b: [UInt8], _ i: Int, _ n: Int) -> UInt64 { (0..<n).reduce(0) { $0 << 8 | UInt64(b[i + $1]) } }
        var found: [(UInt64, [UInt8])] = []
        var missingSets = false
        func walk(_ start: UInt64, _ stop: UInt64, depth: Int) {
            var at = start
            while at + 8 <= stop, depth < 8, let head = read(at, 16) ?? read(at, 8) {
                var size = be(head, 0, 4), header: UInt64 = 8
                let type = String(decoding: head[4..<8], as: UTF8.self)
                if size == 1, head.count == 16 { size = be(head, 8, 8); header = 16 } else if size == 0 { size = stop - at }
                guard size >= header, at + size <= stop else { return }
                switch type {
                case "moov", "trak", "mdia", "minf", "stbl":
                    walk(at + header, at + size, depth: depth + 1)
                case "stsd" where size < 1 << 20:
                    guard let box = read(at, Int(size)), box.count >= 16 else { return }
                    var e = Int(header) + 8
                    for _ in 0..<be(box, Int(header) + 4, 4) {
                        guard e + 8 <= box.count else { break }
                        let entry = Int(be(box, e, 4)), label = String(decoding: box[(e + 4)..<(e + 8)], as: UTF8.self)
                        guard entry >= 8, e + entry <= box.count else { break }
                        if label == "hev1" || label == "dvhe" {
                            // hvcC's numOfArrays (VPS, SPS, PPS…) is its 23rd byte.
                            let body = Array(box[e..<(e + entry)])
                            if let c = (0..<max(0, body.count - 27)).first(where: { body[$0..<($0 + 4)].elementsEqual("hvcC".utf8) }), body[c + 4 + 22] >= 3 {
                                found.append((at + UInt64(e + 4), Array((label == "hev1" ? "hvc1" : "dvh1").utf8)))
                            } else {
                                missingSets = true
                            }
                        }
                        e += entry
                    }
                default:
                    break
                }
                at += size
            }
        }
        walk(0, end, depth: 0)
        return found.isEmpty || missingSets ? nil : found
    }

    // --- The reader ---

    func resourceLoader(_ resourceLoader: AVAssetResourceLoader,
                        shouldWaitForLoadingOfRequestedResource request: AVAssetResourceLoadingRequest) -> Bool {
        if let info = request.contentInformationRequest {
            info.contentType = contentType
            info.contentLength = Int64(length)
            info.isByteRangeAccessSupported = true
        }
        guard let data = request.dataRequest else {
            request.finishLoading()
            return true
        }
        // Each request on a queue of its own: the player asks for ranges ahead and cancels some.
        nonisolated(unsafe) let request = request
        DispatchQueue.global(qos: .userInitiated).async { [self] in
            guard let h = try? FileHandle(forReadingFrom: file) else {
                request.finishLoading(with: CocoaError(.fileReadUnknown))
                return
            }
            defer { try? h.close() }
            var offset = UInt64(max(0, data.requestedOffset))
            let end = data.requestsAllDataToEndOfResource ? length : min(length, offset + UInt64(max(0, data.requestedLength)))
            do {
                try h.seek(toOffset: offset)
                while offset < end {
                    if request.isCancelled { return }
                    let n = Int(min(4 << 20, end - offset))
                    guard var chunk = try h.read(upToCount: n), !chunk.isEmpty else { break }
                    for (at, label) in patches where at + 4 > offset && at < offset + UInt64(chunk.count) {
                        for (i, byte) in label.enumerated() {
                            let p = Int64(at) + Int64(i) - Int64(offset)
                            if p >= 0, p < chunk.count { chunk[chunk.startIndex + Int(p)] = byte }
                        }
                    }
                    data.respond(with: chunk)
                    offset += UInt64(chunk.count)
                }
                request.finishLoading()
            } catch {
                request.finishLoading(with: error)
            }
        }
        return true
    }
}
