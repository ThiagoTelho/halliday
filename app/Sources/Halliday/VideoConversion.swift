// Videos macOS can't decode: AV1 on chips before the M3, VP9, 10-bit H.264 and the like. Finder
// shows no picture for them and AVPlayer plays their sound alone, while players that carry
// decoders of their own (VLC) show them. With ffmpeg on the Mac (`brew install ffmpeg`, as for
// MKV files) Halliday takes their pictures through it (the wall's tiles) and, when one is
// opened, converts it once into HEVC with the Mac's own hardware encoder, into the caches folder
// (Caches/Halliday/Converted), and plays that copy, kept for the next time. Nothing leaves the
// Mac; the user's file is only read.

import AVFoundation
import CoreGraphics
import ImageIO

enum VideoConversion {
    static var ffmpeg: String? {
        ["/opt/homebrew/bin/ffmpeg", "/usr/local/bin/ffmpeg", "/opt/local/bin/ffmpeg"].first { FileManager.default.isExecutableFile(atPath: $0) }
    }

    /// Whether macOS can decode a video's picture (its video track's own `isPlayable`); true for
    /// a file without a video track (nothing to convert there).
    static func decodable(_ url: URL) async -> Bool {
        guard let track = try? await AVURLAsset(url: url).loadTracks(withMediaType: .video).first else { return true }
        return (try? await track.load(.isPlayable)) ?? true
    }

    private static var folder: URL {
        FileManager.default.urls(for: .cachesDirectory, in: .userDomainMask)[0].appendingPathComponent("\(RuntimePaths.folderName)/Converted")
    }

    /// Where the converted copy of `source` goes: its name and a stamp of its size and date, so a
    /// changed file is converted again.
    static func copyLocation(of source: URL) -> URL {
        let attributes = try? FileManager.default.attributesOfItem(atPath: source.path)
        let stamp = "\((attributes?[.size] as? Int) ?? 0)-\(Int((attributes?[.modificationDate] as? Date)?.timeIntervalSince1970 ?? 0))"
        return folder.appendingPathComponent("\(source.deletingPathExtension().lastPathComponent)-\(stamp).mp4")
    }

    static func existingCopy(of source: URL) -> URL? {
        let copy = copyLocation(of: source)
        return FileManager.default.fileExists(atPath: copy.path) ? copy : nil
    }

    /// A picture of a video at about `seconds` in, no wider than `width`: through macOS when it
    /// can decode it (read as hvc1 for HEVC labelled hev1), else from its converted copy, else through ffmpeg (the key frame before
    /// that moment: quick even at 8K). Nil when none of them can.
    static func picture(of url: URL, at seconds: Double, maxSize: CGSize, tolerance: Double) async -> CGImage? {
        func generated(_ asset: AVURLAsset) async -> CGImage? {
            let generator = AVAssetImageGenerator(asset: asset)
            generator.appliesPreferredTrackTransform = true
            generator.maximumSize = maxSize
            generator.requestedTimeToleranceBefore = CMTime(seconds: tolerance, preferredTimescale: 600)
            generator.requestedTimeToleranceAfter = CMTime(seconds: tolerance, preferredTimescale: 600)
            return try? await generator.image(at: CMTime(seconds: seconds, preferredTimescale: 600)).image
        }
        if let image = await generated(AVURLAsset(url: url)) { return image }
        guard url.isFileURL else { return nil }
        // HEVC labelled hev1: through the relabelling reader (RelabeledVideo.swift).
        if let r = await Task.detached(priority: .utility, operation: { RelabeledVideo.relabeled(url) }).value,
           let image = await generated(r.asset()) { return image }
        if let copy = existingCopy(of: url), let image = await generated(AVURLAsset(url: copy)) { return image }
        guard let ffmpeg else { return nil }
        let width = Int(maxSize.width)
        return await Task.detached(priority: .utility) {
            let p = Process()
            p.executableURL = URL(fileURLWithPath: ffmpeg)
            p.arguments = ["-nostdin", "-loglevel", "error", "-noaccurate_seek", "-ss", String(format: "%.2f", max(0, seconds)), "-i", url.path,
                           "-frames:v", "1", "-vf", "scale='min(\(width),iw)':-2", "-f", "image2pipe", "-c:v", "png", "-"]
            let out = Pipe()
            p.standardOutput = out
            p.standardError = FileHandle.nullDevice
            guard (try? p.run()) != nil else { return nil }
            let data = out.fileHandleForReading.readDataToEndOfFile()
            p.waitUntilExit()
            guard p.terminationStatus == 0, let source = CGImageSourceCreateWithData(data as CFData, nil) else { return nil }
            return CGImageSourceCreateImageAtIndex(source, 0, nil)
        }.value
    }

    /// One conversion: ffmpeg decoding the picture in software and the Mac's media engine
    /// encoding it as HEVC (10-bit kept 10-bit), the sound as AAC, at a bit rate above the
    /// source's (a newer codec packs more into each bit). `progress` gets the share done and the
    /// seconds left, about every five seconds, on the main actor. `cancel()` stops it and leaves
    /// nothing behind.
    final class Job: @unchecked Sendable {
        private let lock = NSLock()
        private var process: Process?
        private var cancelled = false

        func cancel() {
            lock.lock()
            cancelled = true
            let p = process
            lock.unlock()
            if p?.isRunning == true { p?.terminate() }
        }

        /// Takes the process on unless the job was cancelled first.
        private func adopt(_ p: Process) -> Bool {
            lock.lock(); defer { lock.unlock() }
            if !cancelled { process = p }
            return !cancelled
        }

        private var wasCancelled: Bool { lock.lock(); defer { lock.unlock() }; return cancelled }

        /// The copy, or nil (cancelled, ffmpeg failed or is missing).
        func run(_ source: URL, duration: Double, progress: @escaping @MainActor (Double, Double) -> Void) async -> URL? {
            guard let ffmpeg = VideoConversion.ffmpeg else { return nil }
            let out = VideoConversion.copyLocation(of: source)
            return await Task.detached(priority: .userInitiated) { [self] () -> URL? in
                let fm = FileManager.default
                try? fm.createDirectory(at: out.deletingLastPathComponent(), withIntermediateDirectories: true)
                let partial = out.deletingPathExtension().appendingPathExtension("part.mp4")
                let facts = VideoConversion.probe(source, ffmpeg: ffmpeg)
                let tenBit = facts.pixelFormat.contains("10")
                // The source's video bit rate (or, unknown, one for its size), half again for
                // the change of codec, within what the encoder does well.
                let pixels = Double(max(facts.width * facts.height, 1920 * 1080))
                let base = facts.bitRate > 0 ? facts.bitRate * 1.5 : pixels * 30 * 0.12
                let bitRate = Int(min(max(base, 8_000_000), 150_000_000))
                let p = Process()
                p.executableURL = URL(fileURLWithPath: ffmpeg)
                p.arguments = ["-nostdin", "-y", "-loglevel", "error", "-progress", "pipe:1", "-nostats",
                               "-i", source.path, "-map", "0:v:0", "-map", "0:a:0?",
                               "-c:v", "hevc_videotoolbox", "-tag:v", "hvc1", "-b:v", "\(bitRate)", "-allow_sw", "1"]
                    + (tenBit ? ["-profile:v", "main10", "-pix_fmt", "p010le"] : ["-pix_fmt", "yuv420p"])
                    + ["-c:a", "aac", "-b:a", "256k", "-map_metadata", "0", partial.path]
                let pipe = Pipe()
                p.standardOutput = pipe
                p.standardError = FileHandle.nullDevice
                guard adopt(p), (try? p.run()) != nil else { return nil }
                let started = Date()
                var said = Date.distantPast
                var pending = ""
                let reader = pipe.fileHandleForReading
                while true {
                    let chunk = reader.availableData
                    if chunk.isEmpty { break }
                    pending += String(decoding: chunk, as: UTF8.self)
                    while let nl = pending.firstIndex(of: "\n") {
                        let line = pending[..<nl]
                        pending.removeSubrange(...nl)
                        guard line.hasPrefix("out_time_us="), let us = Double(line.dropFirst(12)), duration > 0 else { continue }
                        let done = min(max(us / 1e6 / duration, 0), 1)
                        guard Date().timeIntervalSince(said) >= 5, done > 0.001 else { continue }
                        said = Date()
                        let elapsed = Date().timeIntervalSince(started)
                        let left = elapsed / done * (1 - done)
                        Task { @MainActor in progress(done, left) }
                    }
                }
                p.waitUntilExit()
                guard !wasCancelled, p.terminationStatus == 0, (try? fm.moveItem(at: partial, to: out)) != nil else {
                    try? fm.removeItem(at: partial)
                    return nil
                }
                return out
            }.value
        }
    }

    /// What ffprobe says of a video's picture: size, pixel format, bit rate (bits a second).
    fileprivate static func probe(_ url: URL, ffmpeg: String) -> (width: Int, height: Int, pixelFormat: String, bitRate: Double) {
        let ffprobe = (ffmpeg as NSString).deletingLastPathComponent + "/ffprobe"
        guard FileManager.default.isExecutableFile(atPath: ffprobe) else { return (0, 0, "", 0) }
        let p = Process()
        p.executableURL = URL(fileURLWithPath: ffprobe)
        p.arguments = ["-v", "error", "-select_streams", "v:0", "-show_entries", "stream=width,height,pix_fmt,bit_rate:format=bit_rate",
                       "-of", "default=noprint_wrappers=1", url.path]
        let out = Pipe()
        p.standardOutput = out
        p.standardError = FileHandle.nullDevice
        guard (try? p.run()) != nil else { return (0, 0, "", 0) }
        let text = String(decoding: out.fileHandleForReading.readDataToEndOfFile(), as: UTF8.self)
        p.waitUntilExit()
        var d: [String: String] = [:]
        for line in text.split(separator: "\n") {
            let kv = line.split(separator: "=", maxSplits: 1).map(String.init)
            // The stream's bit rate comes first; the file's (all streams) only stands in for it.
            if kv.count == 2, d[kv[0]] == nil || d[kv[0]] == "N/A" { d[kv[0]] = kv[1] }
        }
        return (Int(d["width"] ?? "") ?? 0, Int(d["height"] ?? "") ?? 0, d["pix_fmt"] ?? "", Double(d["bit_rate"] ?? "") ?? 0)
    }
}
