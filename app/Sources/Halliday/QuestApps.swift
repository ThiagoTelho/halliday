// Quest apps (ROADMAP W15.3): Android packages made for standalone headsets, installed into
// Halliday's own folder and run by Klepton, whose OpenXR goes to Halliday's runtime.
//
// An app is the user's own APK file. Installing unpacks it into
// Application Support/Halliday/Quest/<package>/ (the package, its unpacked files, the app's own
// data); nothing is fetched and nothing outside that folder changes. Playing starts Klepton's
// runner (a separate process, built by `make klepton` and carried in the bundle) on the unpacked
// package with Halliday's OpenXR runtime; from there the app is a game like any other: it shows
// with its first frame, Halliday comes up over it, and it is asked to quit the same way.
//
// What runs: Unity and Unreal apps, and apps whose manifest starts a NativeActivity of their
// own, all through Klepton's general way in (nothing here or in the patch knows an app by its
// name). An app whose interface is a second, web, activity has that part hosted by Halliday
// (`QuestAppWeb.swift`), which tells the player what to play. What one app needs that others
// don't is a setting in its own folder (`settings.json`, see `QuestApp.settings`).

import CHallidayCore
import Foundation

struct QuestApp: Equatable, Sendable {
    let package: String
    let name: String
    let version: String
    /// "Unity", "Unreal", "native" (a NativeActivity of its own) or "unknown".
    let engine: String
    /// The library a NativeActivity runs, when the manifest names one.
    let nativeLibrary: String?
    /// What it draws with, "gles" or "vulkan", as its runs have shown (`QuestApps.learnGraphics`);
    /// nil until a run has said.
    var graphics: String? = nil
    /// Its folder in Halliday's.
    let folder: URL
    /// What logs call it while apps are named by pseudonym ("Game 3": the third app installed;
    /// `QuestApps.assignAlias`, `LogPrivacy`). Empty only before it has one.
    var alias = ""
    /// Its data files installed (OBB expansion files, and loose data that came with them): how
    /// many and how large.
    var dataFiles = 0
    var dataBytes: Int64 = 0
    /// Its manifest says its content isn't in the package (Unreal's `bPackageDataInsideApk`
    /// false): it can't start without its data file. Unity says nothing of the kind.
    var needsData = false
    /// Whether its player goes online (`settings.json`'s `"network"` isn't false).
    var online = true

    /// Where its data files are kept: where Android keeps them, `/sdcard/Android/obb/<package>`
    /// (the runner's `/sdcard` is `userdata`). `QuestApps.prepareData` shows them in `obb` too.
    var dataFolder: URL { folder.appendingPathComponent("userdata/Android/obb/\(package)") }

    /// Whether there is a way to start it at all.
    var canStart: Bool { ["Unity", "Unreal", "native"].contains(engine) }
    /// Whether it has a web half Halliday can host (a Capacitor application in its package).
    var hasWebInterface: Bool {
        let assets = folder.appendingPathComponent("payload/assets")
        return ["public/index.html", "native-bridge.js", "capacitor.config.json"].allSatisfy {
            FileManager.default.fileExists(atPath: assets.appendingPathComponent($0).path)
        }
    }

    /// What this app needs that others don't, from `settings.json` in its folder (the user's, or
    /// written while finding out why an app misbehaves; a reinstall keeps it):
    /// `"network"`: false keeps its player off the internet (its sign-in and downloads with it);
    /// without it, or true, it goes online as on a headset (Meta's own hosts aside: `launch`);
    /// `"runner"`: settings for Klepton's runner, by name (`{"KL_VK_TARGET_VIEWS_AS_ARRAY": "1"}`
    /// for an app whose menus come out as flat sheets, for one), on top of Halliday's own.
    var settings: (network: Bool?, runner: [String: String]) {
        guard let data = try? Data(contentsOf: folder.appendingPathComponent("settings.json")),
              let d = try? JSONSerialization.jsonObject(with: data) as? [String: Any] else { return (nil, [:]) }
        return (d["network"] as? Bool, d["runner"] as? [String: String] ?? [:])
    }

    /// Whether its player may go online (the companion's switch): `"network"` in its
    /// `settings.json`, the file's other settings kept. Online is the default, so on removes it.
    func setNetwork(_ on: Bool) {
        let file = folder.appendingPathComponent("settings.json")
        var d = (try? Data(contentsOf: file)).flatMap { try? JSONSerialization.jsonObject(with: $0) as? [String: Any] } ?? [:]
        if on { d.removeValue(forKey: "network") } else { d["network"] = false }
        if d.isEmpty {
            try? FileManager.default.removeItem(at: file)
        } else if let data = try? JSONSerialization.data(withJSONObject: d, options: [.prettyPrinted, .sortedKeys]) {
            try? data.write(to: file)
        }
    }
}

enum QuestError: Error, CustomStringConvertible {
    case notAnAPK, unpack(String), noRunner, alreadyRunning, noAppInside, dataWithoutApp(String), unsafeBundle, notData

    var description: String {
        switch self {
        case .notAnAPK: "That file isn't an Android app Halliday can read"
        case .noAppInside: "There is no Android app (.apk) in it"
        case .dataWithoutApp(let package): "That data file belongs to an app that isn't installed (\(package)): install its .apk first"
        case .unsafeBundle: "That archive holds files that would land outside its folder: it wasn't unpacked"
        case .notData: "That .obb file's name doesn't say which app it belongs to (main.<version>.<package>.obb)"
        case .unpack(let why): "The app couldn't be unpacked: \(why)"
        case .noRunner: "Quest apps need Klepton's runner, which this build of Halliday doesn't carry (make klepton)"
        case .alreadyRunning: "A Quest app is already running"
        }
    }
}

final class QuestApps: @unchecked Sendable {
    static let shared = QuestApps()

    static let folder = RuntimePaths.support.appendingPathComponent("Quest")

    /// Klepton's runner, Halliday's OpenXR runtime and MoltenVK, side by side in the bundle.
    static var runtimeFolder: URL? {
        let folder = Bundle.main.resourceURL?.appendingPathComponent("quest")
        return folder.flatMap { FileManager.default.isExecutableFile(atPath: $0.appendingPathComponent("klepton-runner").path) ? $0 : nil }
    }

    private let lock = NSLock()
    private var running: (package: String, process: Process)?
    /// The running app's open text field, and the way to its runner (`type`).
    private var field: (secure: Bool, to: FileHandle)?
    /// A text field of the running app opened or closed (main thread): open, a password's.
    var onTextField: ((Bool, Bool) -> Void)?

    /// Whether the running app waits for text.
    var textFieldOpen: Bool { lock.lock(); defer { lock.unlock() }; return field != nil }

    enum Typing { case text(String), deleteBackward, done, cancel }

    /// What was typed, to the running app's open text field; false when it has none.
    @discardableResult
    func type(_ what: Typing) -> Bool {
        lock.lock()
        let to = field?.to
        lock.unlock()
        guard let to else { return false }
        let line: String
        switch what {
        case .text(let text):
            // One command a line: what can't be in one is left out.
            let plain = text.filter { !$0.isNewline && $0.unicodeScalars.allSatisfy { $0.value >= 0x20 && $0.value != 0x7F } }
            guard !plain.isEmpty else { return true }
            line = "+" + plain
        case .deleteBackward: line = "<"
        case .done: line = "!"
        case .cancel: line = "x"
        }
        // On a queue of its own: a runner that stopped reading must not hold the main thread.
        typingQueue.async { try? to.write(contentsOf: Data((line + "\n").utf8)) }
        return true
    }

    private let typingQueue = DispatchQueue(label: "halliday.quest-typing")

    /// The level the runner plays at, as text it reads again four times a second.
    static let volumeFile = folder.appendingPathComponent("volume")
    static func setVolume(_ level: Float) {
        try? FileManager.default.createDirectory(at: folder, withIntermediateDirectories: true)
        try? String(format: "%.3f\n", level).write(to: volumeFile, atomically: true, encoding: .utf8)
    }

    /// The apps installed, by name. Their names are given to `LogPrivacy` each time.
    static func installed() -> [QuestApp] {
        let fm = FileManager.default
        let folders = (try? fm.contentsOfDirectory(at: folder, includingPropertiesForKeys: nil)) ?? []
        let apps = folders.compactMap { read($0) }.sorted { $0.name.localizedCaseInsensitiveCompare($1.name) == .orderedAscending }
        LogPrivacy.know(apps)
        return apps
    }

    // --- Pseudonyms ("Game N") ---

    private static let aliasLock = NSLock()

    /// The next pseudonym, never given before: one past both the counter kept beside the apps
    /// (`Quest/next-alias`, shared by the app and the command line) and every number in use,
    /// so a removed app's number isn't given to another (an old log would then point at the
    /// wrong app).
    static func assignAlias() -> String {
        aliasLock.lock()
        defer { aliasLock.unlock() }
        let counter = folder.appendingPathComponent("next-alias")
        let kept = (try? String(contentsOf: counter, encoding: .utf8)).flatMap { Int($0.trimmingCharacters(in: .whitespacesAndNewlines)) } ?? 1
        let used = ((try? FileManager.default.contentsOfDirectory(at: folder, includingPropertiesForKeys: nil)) ?? [])
            .compactMap { read($0)?.alias }.compactMap { Int($0.split(separator: " ").last ?? "") }
        let next = max(kept, (used.max() ?? 0) + 1, 1)
        try? FileManager.default.createDirectory(at: folder, withIntermediateDirectories: true)
        try? "\(next + 1)\n".write(to: counter, atomically: true, encoding: .utf8)
        return "Game \(next)"
    }

    /// Apps installed before pseudonyms existed get theirs, in the order they were installed
    /// (their `app.json`'s creation).
    static func assignAliases() {
        let fm = FileManager.default
        let folders = (try? fm.contentsOfDirectory(at: folder, includingPropertiesForKeys: nil)) ?? []
        let created = { (u: URL) in
            (try? u.appendingPathComponent("app.json").resourceValues(forKeys: [.creationDateKey]).creationDate) ?? .distantPast
        }
        for home in folders.filter({ read($0).map { $0.alias.isEmpty } == true }).sorted(by: { created($0) < created($1) }) {
            let file = home.appendingPathComponent("app.json")
            guard let data = try? Data(contentsOf: file), var d = try? JSONSerialization.jsonObject(with: data) as? [String: String] else { continue }
            d["alias"] = assignAlias()
            try? JSONSerialization.data(withJSONObject: d, options: [.prettyPrinted, .sortedKeys]).write(to: file)
        }
    }

    private static func read(_ folder: URL) -> QuestApp? {
        guard let data = try? Data(contentsOf: folder.appendingPathComponent("app.json")),
              let d = try? JSONSerialization.jsonObject(with: data) as? [String: String],
              let package = d["package"], let name = d["name"] else { return nil }
        var app = QuestApp(package: package, name: name, version: d["version"] ?? "", engine: d["engine"] ?? "unknown",
                           nativeLibrary: d["native"].flatMap { $0.isEmpty ? nil : $0 }, graphics: d["graphics"], folder: folder)
        app.alias = d["alias"] ?? ""
        app.online = app.settings.network != false
        for file in dataFiles(in: app.dataFolder) {
            app.dataFiles += 1
            app.dataBytes += Int64((try? file.resourceValues(forKeys: [.fileSizeKey]).fileSize) ?? 0)
        }
        if app.engine == "Unreal", let xml = try? String(contentsOf: folder.appendingPathComponent("payload/AndroidManifest.xml"), encoding: .utf8) {
            app.needsData = xml.split(separator: "\n").contains { $0.contains("bPackageDataInsideApk\"") && $0.contains("android:value=\"false\"") }
        }
        return app
    }

    /// Every regular file under a folder (symbolic links left out: nothing installed points
    /// outside Halliday's folder).
    private static func dataFiles(in folder: URL) -> [URL] {
        let keys: [URLResourceKey] = [.isRegularFileKey, .fileSizeKey]
        guard let walk = FileManager.default.enumerator(at: folder, includingPropertiesForKeys: keys) else { return [] }
        return walk.compactMap { $0 as? URL }.filter { (try? $0.resourceValues(forKeys: [.isRegularFileKey]).isRegularFile) == true }
    }

    // --- Data files (OBB) ---
    //
    // A large app keeps most of its content in an expansion file, `main.<versionCode>.<package>.obb`
    // (and sometimes a `patch.…` one), which Android stores in /sdcard/Android/obb/<package>/ and
    // the app finds through Context.getObbDir() (Unity) or that path (Unreal). They come beside
    // the APK (SideQuest's bundles: the APK and a folder named after the package; an XAPK:
    // `Android/obb/<package>/` inside the archive), or alone. Without its data file such an app
    // stays on its loading screen or stops.

    /// The package an OBB's name says it belongs to, and its kind ("main" or "patch"):
    /// `main.1234.com.example.app.obb`.
    static func dataFileOwner(_ name: String) -> (kind: String, package: String)? {
        guard name.lowercased().hasSuffix(".obb") else { return nil }
        let parts = name.dropLast(4).split(separator: ".", omittingEmptySubsequences: false).map(String.init)
        guard parts.count >= 4, ["main", "patch"].contains(parts[0].lowercased()), !parts[1].isEmpty,
              parts[1].allSatisfy(\.isNumber) else { return nil }
        let package = parts[2...].joined(separator: ".")
        guard package.allSatisfy({ $0.isLetter || $0.isNumber || $0 == "." || $0 == "_" }) else { return nil }
        return (parts[0].lowercased(), package)
    }

    /// The data files for `package` found under `root`, each with the path it takes in the app's
    /// data folder: `*.<package>.obb` lying in `root` itself (or anywhere under it, with `deep`:
    /// an unpacked bundle, nothing else in it), and the whole of a folder named after the
    /// package, at `root/<package>` or `root/Android/obb/<package>` (with the loose data some
    /// apps keep beside their OBB).
    static func findData(for package: String, under root: URL, deep: Bool) -> [(source: URL, path: String)] {
        let fm = FileManager.default
        var found: [String: URL] = [:]
        let keys: [URLResourceKey] = [.isRegularFileKey]
        let isFile = { (u: URL) in (try? u.resourceValues(forKeys: Set(keys)).isRegularFile) == true }
        let belongs = { (u: URL) in dataFileOwner(u.lastPathComponent)?.package == package }
        if deep {
            if let walk = fm.enumerator(at: root, includingPropertiesForKeys: keys) {
                for case let u as URL in walk where isFile(u) && belongs(u) { found[u.lastPathComponent] = u }
            }
        } else {
            for u in (try? fm.contentsOfDirectory(at: root, includingPropertiesForKeys: keys)) ?? [] where isFile(u) && belongs(u) {
                found[u.lastPathComponent] = u
            }
        }
        for folder in [root.appendingPathComponent(package), root.appendingPathComponent("Android/obb/\(package)")] {
            let base = folder.resolvingSymlinksInPath().standardizedFileURL.path + "/"
            for u in dataFiles(in: folder) {
                let full = u.resolvingSymlinksInPath().standardizedFileURL.path
                guard full.hasPrefix(base) else { continue }
                found[String(full.dropFirst(base.count))] = u
            }
        }
        return found.map { ($0.value, $0.key) }.sorted { $0.path < $1.path }
    }

    /// Puts data files into an app's data folder: each copied beside its place and moved in
    /// (on the same disk a copy is a clone, which takes no room), one already there with the
    /// same size left alone. An OBB, once in place, replaces the app's earlier one of the same kind (a newer
    /// version's `main` replaces the old `main`, as Android does). Returns the bytes added.
    @discardableResult
    func addData(_ files: [(source: URL, path: String)], to app: QuestApp) throws -> Int64 {
        let fm = FileManager.default
        let size = { (u: URL) in Int64((try? u.resourceValues(forKeys: [.fileSizeKey]).fileSize) ?? -1) }
        var added: Int64 = 0
        for (source, path) in files {
            let target = app.dataFolder.appendingPathComponent(path)
            try fm.createDirectory(at: target.deletingLastPathComponent(), withIntermediateDirectories: true)
            let bytes = size(source)
            if !(fm.fileExists(atPath: target.path) && size(target) == bytes) {
                let partial = target.deletingLastPathComponent().appendingPathComponent(".\(target.lastPathComponent).\(UUID().uuidString).partial")
                do {
                    try fm.copyItem(at: source, to: partial)
                    try? fm.removeItem(at: target)
                    try fm.moveItem(at: partial, to: target)
                } catch {
                    try? fm.removeItem(at: partial)
                    throw QuestError.unpack("its data file \(target.lastPathComponent) couldn't be copied: \(error.localizedDescription)")
                }
                added += max(bytes, 0)
            }
            // Once it is in place, an earlier one of the same kind goes.
            if let owner = Self.dataFileOwner(target.lastPathComponent), !path.contains("/") {
                for old in (try? fm.contentsOfDirectory(at: app.dataFolder, includingPropertiesForKeys: nil)) ?? []
                where old.lastPathComponent != target.lastPathComponent && Self.dataFileOwner(old.lastPathComponent).map({ $0 == owner }) == true {
                    try? fm.removeItem(at: old)
                    log("[quest] \(app.name): \(old.lastPathComponent) replaced by \(target.lastPathComponent)")
                }
            }
        }
        return added
    }

    /// Before a run: the app's data files shown in `userdata/obb` too, which is what
    /// Context.getObbDir() answers (Unity looks there; Unreal, and apps that open the path
    /// themselves, in /sdcard/Android/obb/<package>), as links Halliday made, made again each
    /// time so a replaced or removed file leaves none behind.
    static func prepareData(_ app: QuestApp) {
        let fm = FileManager.default
        let obb = app.folder.appendingPathComponent("userdata/obb")
        if let walk = fm.enumerator(at: obb, includingPropertiesForKeys: [.isSymbolicLinkKey]) {
            for case let u as URL in walk where (try? u.resourceValues(forKeys: [.isSymbolicLinkKey]).isSymbolicLink) == true {
                try? fm.removeItem(at: u)
            }
        }
        let base = app.dataFolder.standardizedFileURL.path + "/"
        var linked = 0
        for file in dataFiles(in: app.dataFolder) {
            let full = file.standardizedFileURL.path
            guard full.hasPrefix(base) else { continue }
            let link = obb.appendingPathComponent(String(full.dropFirst(base.count)))
            guard !fm.fileExists(atPath: link.path) else { continue }
            try? fm.createDirectory(at: link.deletingLastPathComponent(), withIntermediateDirectories: true)
            if (try? fm.createSymbolicLink(at: link, withDestinationURL: file)) != nil { linked += 1 }
        }
        if linked > 0 { log("[quest] \(app.name): \(linked) data file\(linked == 1 ? "" : "s") in place") }
    }

    /// The names inside a zip archive, from its central directory (Zip64 too), without
    /// unpacking anything; nil when it isn't one.
    static func zipNames(_ url: URL) -> [String]? {
        guard let h = try? FileHandle(forReadingFrom: url) else { return nil }
        defer { try? h.close() }
        guard let size = try? h.seekToEnd(), size >= 22 else { return nil }
        func read(_ at: UInt64, _ n: Int) -> [UInt8]? {
            guard (try? h.seek(toOffset: at)) != nil, let d = try? h.read(upToCount: n), d.count == n else { return nil }
            return [UInt8](d)
        }
        func le(_ b: [UInt8], _ i: Int, _ n: Int) -> UInt64 { (0..<n).reduce(0) { $0 | UInt64(b[i + $1]) << (8 * $1) } }
        // The end record: in the last 64 KiB (its comment is at most that long).
        let tailLength = Int(min(size, 65_557))
        guard let tail = read(size - UInt64(tailLength), tailLength),
              let e = stride(from: tail.count - 22, through: 0, by: -1).first(where: { le(tail, $0, 4) == 0x0605_4b50 }) else { return nil }
        var count = le(tail, e + 10, 2), length = le(tail, e + 12, 4), offset = le(tail, e + 16, 4)
        if (count == 0xFFFF || length == 0xFFFF_FFFF || offset == 0xFFFF_FFFF), e >= 20, le(tail, e - 20, 4) == 0x0706_4b50,
           let z = read(le(tail, e - 20 + 8, 8), 56), le(z, 0, 4) == 0x0606_4b50 {
            count = le(z, 32, 8); length = le(z, 40, 8); offset = le(z, 48, 8)
        }
        guard length < 256 << 20, offset + length <= size, let cd = read(offset, Int(length)) else { return nil }
        var names: [String] = []
        var i = 0
        while names.count < count, i + 46 <= cd.count, le(cd, i, 4) == 0x0201_4b50 {
            let n = Int(le(cd, i + 28, 2)), extra = Int(le(cd, i + 30, 2)), comment = Int(le(cd, i + 32, 2))
            guard i + 46 + n <= cd.count else { break }
            names.append(String(decoding: cd[(i + 46)..<(i + 46 + n)], as: UTF8.self))
            i += 46 + n + extra + comment
        }
        return names
    }

    /// Whether a zip archive holds an Android app (SideQuest's bundles, XAPK).
    static func bundleHoldsApp(_ url: URL) -> Bool {
        zipNames(url)?.contains { $0.lowercased().hasSuffix(".apk") && !$0.hasPrefix("__MACOSX/") } == true
    }

    /// Whether a file is something `install` takes: an APK, a data file, or a bundle holding an
    /// APK (a zip is opened to see; it reads only the archive's directory).
    static func isInstallable(_ url: URL) -> Bool {
        switch url.pathExtension.lowercased() {
        case "apk", "obb": true
        case "xapk", "zip": bundleHoldsApp(url)
        default: false
        }
    }

    /// What an app draws with, from what its run just printed (`RunOutput`, logs kept or not):
    /// Klepton logs each OpenGL ES context an app makes (`[egl] context`) and each Vulkan
    /// instance (`[vk] vkCreateInstance`). Kept in `app.json`, so the next run is started for
    /// it: OpenGL ES apps need ANGLE (KL_GLFB), and Vulkan apps are left without it. Nothing is
    /// kept when a run showed both or neither.
    static func learnGraphics(_ app: QuestApp, gles: Bool, vulkan: Bool) {
        guard gles != vulkan else { return }
        let found = gles ? "gles" : "vulkan"
        let file = app.folder.appendingPathComponent("app.json")
        guard found != app.graphics, let data = try? Data(contentsOf: file),
              var d = try? JSONSerialization.jsonObject(with: data) as? [String: String] else { return }
        d["graphics"] = found
        try? JSONSerialization.data(withJSONObject: d, options: [.prettyPrinted, .sortedKeys]).write(to: file)
        log("[quest] \(app.name) draws with \(gles ? "OpenGL ES" : "Vulkan")")
    }

    /// What a binary manifest says, through the core: the summary's lines, and the text document.
    private static func manifest(_ bytes: Data) -> (facts: [String: String], xml: String)? {
        func text(xml: Bool) -> String? {
            bytes.withUnsafeBytes { raw -> String? in
                let p = raw.bindMemory(to: UInt8.self).baseAddress
                let need = halliday_apk_manifest(p, bytes.count, xml, nil, 0)
                guard need >= 0 else { return nil }
                var out = [UInt8](repeating: 0, count: Int(need))
                guard halliday_apk_manifest(p, bytes.count, xml, &out, out.count) == need else { return nil }
                return String(decoding: out, as: UTF8.self)
            }
        }
        guard let summary = text(xml: false), let xml = text(xml: true) else { return nil }
        var facts: [String: String] = [:]
        for line in summary.split(separator: "\n") {
            let parts = line.split(separator: "=", maxSplits: 1, omittingEmptySubsequences: false)
            if parts.count == 2 { facts[String(parts[0])] = String(parts[1]) }
        }
        return (facts, xml)
    }

    /// A name to show for a package that carries none Halliday can read (the label is in the
    /// package's resource table): the part of its id that isn't a common word.
    static func displayName(package: String, file: URL) -> String {
        let common: Set<String> = ["com", "org", "net", "ai", "io", "app", "apps", "game", "games", "quest", "questapp", "vr", "android", "oculus", "meta"]
        let part = package.split(separator: ".").map(String.init).last { !common.contains($0.lowercased()) }
        let raw = part ?? file.deletingPathExtension().lastPathComponent
        return raw.prefix(1).uppercased() + raw.dropFirst()
    }

    /// What one install did: the app, the bytes of data files it added, whether only those were
    /// added (an `.obb` for an app already installed).
    struct Installed {
        let app: QuestApp
        let dataAdded: Int64
        let onlyData: Bool
    }

    /// Installs what the user chose: an APK (with the data files lying beside it: see
    /// `findData`), an app's data file alone (`.obb`, for an app already installed), a bundle of
    /// both (a `.zip` or `.xapk` holding the APK) or a folder holding them. Blocking: call it
    /// off the main thread.
    func install(_ url: URL) throws -> [Installed] {
        let fm = FileManager.default
        // Apps installed before pseudonyms existed take theirs first, in their order.
        Self.assignAliases()
        var isFolder: ObjCBool = false
        guard fm.fileExists(atPath: url.path, isDirectory: &isFolder) else { throw QuestError.unpack("the file isn't there") }
        let ext = url.pathExtension.lowercased()
        if isFolder.boolValue { return try installAll(in: url, deep: false) }
        if ext == "obb" {
            guard let owner = Self.dataFileOwner(url.lastPathComponent) else { throw QuestError.notData }
            guard let app = Self.installed().first(where: { $0.package == owner.package }) else { throw QuestError.dataWithoutApp(owner.package) }
            let added = try addData([(url, url.lastPathComponent)], to: app)
            return [Installed(app: Self.read(app.folder) ?? app, dataAdded: added, onlyData: true)]
        }
        if ext == "apk" { return try installAll(apks: [url], dataRoot: url.deletingLastPathComponent(), deep: false) }
        // A bundle: its names are checked before anything is unpacked.
        guard let names = Self.zipNames(url) else { throw QuestError.notAnAPK }
        guard names.contains(where: { $0.lowercased().hasSuffix(".apk") }) else { throw QuestError.noAppInside }
        guard names.allSatisfy({ !$0.hasPrefix("/") && !$0.split(separator: "/").contains("..") }) else { throw QuestError.unsafeBundle }
        try fm.createDirectory(at: Self.folder, withIntermediateDirectories: true)
        let staging = Self.folder.appendingPathComponent(".unpacking-\(UUID().uuidString)")
        defer { try? fm.removeItem(at: staging) }
        try fm.createDirectory(at: staging, withIntermediateDirectories: true)
        let ditto = Process()
        ditto.executableURL = URL(fileURLWithPath: "/usr/bin/ditto")
        ditto.arguments = ["-x", "-k", url.path, staging.path]
        let errors = Pipe()
        ditto.standardError = errors
        ditto.standardOutput = FileHandle.nullDevice
        do { try ditto.run() } catch { throw QuestError.unpack(error.localizedDescription) }
        let said = errors.fileHandleForReading.readDataToEndOfFile()
        ditto.waitUntilExit()
        guard ditto.terminationStatus == 0 else {
            throw QuestError.unpack(Self.lastLine(said))
        }
        return try installAll(in: staging, deep: true)
    }

    /// What a tool said last, without the paths it starts with (unzip names the file first).
    private static func lastLine(_ said: Data) -> String {
        let line = String(decoding: said, as: UTF8.self).split(separator: "\n").last { !$0.trimmingCharacters(in: .whitespaces).isEmpty } ?? ""
        let text = line.split(separator: ":").last.map { String($0) } ?? String(line)
        return String(text.trimmingCharacters(in: .whitespaces).prefix(200))
    }

    /// The APKs in a folder (at its top, or anywhere under it with `deep`), installed with the
    /// data found there for each.
    private func installAll(in root: URL, deep: Bool) throws -> [Installed] {
        let fm = FileManager.default
        let keys: [URLResourceKey] = [.isRegularFileKey, .fileSizeKey]
        let candidates: [URL]
        if deep {
            candidates = (fm.enumerator(at: root, includingPropertiesForKeys: keys)?.compactMap { $0 as? URL } ?? [])
                .filter { !$0.path.contains("/__MACOSX/") }
        } else {
            candidates = (try? fm.contentsOfDirectory(at: root, includingPropertiesForKeys: keys)) ?? []
        }
        let apks = candidates.filter {
            $0.pathExtension.lowercased() == "apk" && (try? $0.resourceValues(forKeys: [.isRegularFileKey]).isRegularFile) == true
        }
        guard !apks.isEmpty else { throw QuestError.noAppInside }
        return try installAll(apks: apks, dataRoot: root, deep: deep)
    }

    /// Largest first: a bundle that carries an app in parts (a base and its splits) has the
    /// base largest, and a part of a package already installed from it is left out.
    private func installAll(apks: [URL], dataRoot: URL, deep: Bool) throws -> [Installed] {
        let size = { (u: URL) in (try? u.resourceValues(forKeys: [.fileSizeKey]).fileSize) ?? 0 }
        var done: [Installed] = []
        var firstError: Error?
        for apk in apks.sorted(by: { size($0) > size($1) }) {
            do {
                guard let app = try installAPK(apk, skipping: Set(done.map(\.app.package))) else {
                    log("[quest] an APK of a package already installed from the same place (a part of it) left out")
                    continue
                }
                let added = try addData(Self.findData(for: app.package, under: dataRoot, deep: deep), to: app)
                done.append(Installed(app: Self.read(app.folder) ?? app, dataAdded: added, onlyData: false))
            } catch {
                // One file of a bundle that isn't an app (a part Halliday can't read) doesn't
                // undo the app installed from it.
                log("[quest] an APK not installed: \(error)")
                firstError = firstError ?? error
            }
        }
        if done.isEmpty, let firstError { throw firstError }
        return done
    }

    /// Unpacks an APK into Halliday's folder (replacing an earlier install of the same package,
    /// whose own data is kept). Nil, with nothing changed, for a package in `skipping`.
    private func installAPK(_ apk: URL, skipping: Set<String> = []) throws -> QuestApp? {
        let fm = FileManager.default
        guard Self.zipNames(apk) != nil else { throw QuestError.notAnAPK }
        try fm.createDirectory(at: Self.folder, withIntermediateDirectories: true)
        let staging = Self.folder.appendingPathComponent(".installing-\(UUID().uuidString)")
        defer { try? fm.removeItem(at: staging) }
        let payload = staging.appendingPathComponent("payload")
        try fm.createDirectory(at: payload, withIntermediateDirectories: true)
        let unzip = Process()
        unzip.executableURL = URL(fileURLWithPath: "/usr/bin/unzip")
        unzip.arguments = ["-q", "-o", apk.path, "-d", payload.path]
        let errors = Pipe()
        unzip.standardError = errors
        unzip.standardOutput = FileHandle.nullDevice
        do { try unzip.run() } catch { throw QuestError.unpack(error.localizedDescription) }
        let said = errors.fileHandleForReading.readDataToEndOfFile()
        unzip.waitUntilExit()
        // (unzip answers 1 for warnings it got past.)
        guard unzip.terminationStatus <= 1 else {
            throw QuestError.unpack(Self.lastLine(said))
        }
        let manifestFile = payload.appendingPathComponent("AndroidManifest.xml")
        guard let bytes = try? Data(contentsOf: manifestFile), let read = Self.manifest(bytes),
              let package = read.facts["package"], !package.isEmpty,
              package.allSatisfy({ $0.isLetter || $0.isNumber || $0 == "." || $0 == "_" }) else { throw QuestError.notAnAPK }
        if skipping.contains(package) { return nil }
        // Klepton reads the manifest as text, and the version from apktool's file.
        try read.xml.write(to: manifestFile, atomically: true, encoding: .utf8)
        let version = read.facts["versionName"] ?? ""
        try "versionInfo:\n  versionCode: \(read.facts["versionCode"] ?? "0")\n  versionName: \(version)\n"
            .write(to: payload.appendingPathComponent("apktool.yml"), atomically: true, encoding: .utf8)
        let libraries = Set((try? fm.contentsOfDirectory(atPath: payload.appendingPathComponent("lib/arm64-v8a").path)) ?? [])
        let native = read.facts["native"] ?? ""
        let engine: String
        if libraries.contains("libunity.so"), libraries.contains("libmain.so") {
            engine = "Unity"
        } else if libraries.contains("libUnreal.so") || libraries.contains("libUE4.so") {
            engine = "Unreal"
        } else if !native.isEmpty, libraries.contains("lib\(native).so") {
            engine = "native"
        } else {
            engine = "unknown"
        }
        let home = Self.folder.appendingPathComponent(package)
        try fm.createDirectory(at: home.appendingPathComponent("userdata"), withIntermediateDirectories: true)
        for old in ["payload", "app.apk"] { try? fm.removeItem(at: home.appendingPathComponent(old)) }
        try fm.moveItem(at: payload, to: home.appendingPathComponent("payload"))
        try fm.copyItem(at: apk, to: home.appendingPathComponent("app.apk"))
        let name = Self.displayName(package: package, file: apk)
        // An app installed again keeps its pseudonym.
        let alias = Self.read(home)?.alias ?? ""
        let facts = ["package": package, "name": name, "version": version, "engine": engine, "native": native,
                     "alias": alias.isEmpty ? Self.assignAlias() : alias]
        try JSONSerialization.data(withJSONObject: facts, options: [.prettyPrinted, .sortedKeys])
            .write(to: home.appendingPathComponent("app.json"))
        var app = QuestApp(package: package, name: name, version: version, engine: engine,
                           nativeLibrary: native.isEmpty ? nil : native, folder: home)
        app.alias = facts["alias"] ?? ""
        // Known to the logs before any line about it.
        LogPrivacy.know([app])
        return app
    }

    /// Removes an app and everything it kept.
    func remove(_ app: QuestApp) {
        stop()
        try? FileManager.default.removeItem(at: app.folder)
    }

    var runningPackage: String? { lock.lock(); defer { lock.unlock() }; return running?.package }
    /// Whether the running app's sound goes straight to the headset (`KL_AUDIO_DEVICE_UID`).
    var soundInHeadset: Bool { lock.lock(); defer { lock.unlock() }; return running != nil && playsToHeadset }
    private var playsToHeadset = false

    /// Starts an app. `session`: for an app that is told what to play by its other half, the
    /// file holding what it was handed. `ended` is called (on any thread) when its process goes.
    func launch(_ app: QuestApp, session: URL? = nil, extras: URL? = nil, ended: @escaping @Sendable (Int32) -> Void) throws {
        guard let runtime = Self.runtimeFolder else { throw QuestError.noRunner }
        lock.lock()
        let busy = running?.process.isRunning == true
        lock.unlock()
        guard !busy else { throw QuestError.alreadyRunning }
        let fm = FileManager.default
        // Klepton looks for `<name>/` and `<name>.apk` where it is started.
        let alias = "game"
        let work = app.folder.appendingPathComponent("session")
        try? fm.removeItem(at: work)
        try fm.createDirectory(at: work, withIntermediateDirectories: true)
        let userdata = app.folder.appendingPathComponent("userdata")
        try fm.createSymbolicLink(at: work.appendingPathComponent(alias), withDestinationURL: app.folder.appendingPathComponent("payload"))
        try fm.createSymbolicLink(at: work.appendingPathComponent("\(alias).apk"), withDestinationURL: app.folder.appendingPathComponent("app.apk"))
        try fm.createSymbolicLink(at: work.appendingPathComponent("sdcard"), withDestinationURL: userdata)
        var env = ProcessInfo.processInfo.environment.filter { !$0.key.hasPrefix("KL_") && $0.key != "XR_RUNTIME_JSON" }
        env["KL_VIEW"] = "1"
        env["KL_MOLTENVR"] = "1"
        // OpenGL ES apps draw through ANGLE (Metal), carried beside the runner: without it they
        // show nothing. On for an app not yet seen drawing with Vulkan (a run tells, then it's
        // kept: `learnGraphics`); the fork's own settings for it (KL_GLFB_MTL: eye textures
        // shared with Metal; no variable rasterization rate, whose layout the compositor doesn't
        // undo).
        if app.graphics != "vulkan", fm.fileExists(atPath: runtime.appendingPathComponent("libGLESv2.dylib").path) {
            env["KL_GLFB"] = "1"
            env["KL_GLFB_MTL"] = "1"
            env["KL_VRR"] = "0"
            env["KL_ANGLE_DIR"] = runtime.path
            // ANGLE gives OpenGL ES 3.0 and Klepton describes 3.2, as a Quest has: Unity
            // checks the level before it accepts a shader, and one it refuses is drawn in
            // solid magenta, without a word (told 3.0, whole surfaces of a model; 2026-12-03). With
            // 3.2 go the ES 3.1 storage limits (zero otherwise: Unity then refuses every
            // shader built for `#pragma target 4.5`, magenta again). Skinning stays on the
            // CPU (Klepton's `disable-gpu-skinning`, which every untested Unity app gets):
            // ANGLE compiles no compute shader, and nothing on bones was drawn.
            if app.engine == "Unity" { env["KL_GL_ES31_LIMITS"] = "1" }
        } else {
            env["KL_GLFB"] = "0"
        }
        env["KL_LIFECYCLE"] = "1"
        env["KL_ELF_TLSDESC"] = "1"
        // An app's own panels (its menus, as OpenXR quad layers) are drawn into its eye
        // pictures by the runner: Halliday's runtime shows projection layers only, and an app
        // that leaves holes in its picture for panels under it showed black there.
        env["KL_MOLTENVR_COMPOSITE_PANELS"] = "1"
        // The app's world starts where the wearer is and faces, with its floor at Halliday's
        // floor (in plain LOCAL the head is at height 0, and an app's floor came out at the
        // eyes' height: a scene stood above the head).
        env["KL_MOLTENVR_LOCAL_FLOOR"] = "1"
        // With `--app-web-log`: the app's own panels as it drew them, saved twice in a run
        // beside its log (`panels/`), for a menu that shows wrong.
        if CommandLine.arguments.contains("--app-web-log") {
            let panels = app.folder.appendingPathComponent("panels")
            try? fm.createDirectory(at: panels, withIntermediateDirectories: true)
            env["KL_MOLTENVR_PANEL_DUMP"] = panels.path
        }
        env["KL_FILES_DIR"] = userdata.path
        env["KL_MVK_DIR"] = runtime.path
        env["KL_APK"] = app.folder.appendingPathComponent("app.apk").path
        env["KL_OPENXR_RUNTIME"] = runtime.appendingPathComponent("libhalliday_openxr.dylib").path
        env["HALLIDAY_APP_NAME"] = app.name
        // Each eye at the headset's own size (2000 × 2040), not the smaller one Windows games
        // are asked for (their frames are copied by the processor; a Quest app's on the GPU),
        // times the game render scale (Settings → Game image, 50 to 100 %): the app's drawing
        // shares the GPU with Halliday's, and at full size an OpenGL ES app drew 60 to 66
        // frames a second on the 90 Hz display (2026-11-30). Applies from the next start.
        // `--quest-eye WxH` asks for another, to compare (an app that scales its own
        // resolution with the load draws fewer frames, or scales further down, at a larger).
        let a = CommandLine.arguments
        let percent = min(max(UserDefaults.standard.object(forKey: "gameRenderPercent") as? Int ?? 100, 50), 100) // Settings.gameRenderPercent
        let full = Headsets.current.appEyeSize
        let even = { (n: Int) in max(2, Int((Double(n) * Double(percent) / 100 / 2).rounded()) * 2) }
        env["HALLIDAY_EYE_SIZE"] = a.firstIndex(of: "--quest-eye").flatMap { $0 + 1 < a.count ? a[$0 + 1] : nil } ?? "\(even(full.width))x\(even(full.height))"
        // Klepton's general way in: no table entry, its answers for apps it hasn't met.
        env["KL_UNTESTED"] = "1"
        // What Klepton's own launcher sets for every app (its release's shared environment,
        // `launcher/shared-runtime.json`, and `runtime_policy.py`), the network aside (Halliday's
        // apps are online, below):
        // - no watchdog: a large app's first load (its data file, its shaders) can pass the
        //   20 s and 60 s Klepton allows otherwise, and was ended for it;
        env["KL_ALARM"] = "0"
        // - the picture an app rendered is mapped from the cone it rendered with onto the
        //   display's own: Unity's OculusXR plugin is told both eyes' union, and stretched
        //   over each eye's narrower cone without this, everything sat a little off;
        env["KL_MOLTENVR_NATIVE_CONE"] = "1"
        env["KL_MOLTENVR_RECENTER_WATCH"] = "1"
        // - video inside apps (intro clips, players), on Vulkan as on OpenGL ES;
        env["KL_VK_VIDEO_IMPORT"] = "1"
        env["KL_MEDIA_EXTRACTOR"] = "1"
        env["KL_VTDEC_BGRA"] = "1"
        // - a pipeline MoltenVK refuses for a vertex input the shader reads and the pipeline
        //   doesn't give is made again with zeroes there (Unreal; the rest untouched), each
        //   zero input apart;
        env["KL_VK_VIN_SEPARATE_OFFSETS"] = "1"
        if app.engine == "Unreal" { env["KL_VK_VIN_FILL"] = "1" }
        // - Unity's OpenXR plugin on OpenGL ES renders single-pass with multisampling, whose
        //   eye framebuffers are incomplete unless the implicit-resolve extensions come together;
        if app.engine == "Unity", fm.fileExists(atPath: app.folder.appendingPathComponent("payload/lib/arm64-v8a/libUnityOpenXR.so").path) {
            env["KL_GL_MSRTT"] = "1"
        }
        // - and no diagnostic read-backs of the eyes.
        env["KL_VK_EYE_CHECK"] = "0"
        // Its data files: in /sdcard/Android/obb/<package>, and shown in what getObbDir()
        // answers. Unreal looks for its own in the first (Klepton's runner takes `obb` for it
        // unless told, as Klepton's own launcher tells it).
        Self.prepareData(app)
        if app.engine == "Unreal" { env["KL_GUEST_OBB"] = "Android/obb/\(app.package)" }
        // A NativeActivity's library, from the manifest (Unity and Unreal are found by theirs).
        if app.engine == "native", let library = app.nativeLibrary { env["KL_NATIVE_ACTIVITY_LIB"] = library }
        // The controllers are Sense controllers, not a Quest's Touch: an app built on OVRPlugin
        // is handed the pose a Touch controller's model is drawn around (its "tracked" origin,
        // 20.6° of pitch and some centimetres off the OpenXR grip, plus the residual Klepton
        // measured on its own PS VR2 Sense frontend), which Klepton leaves out under KL_MOLTENVR
        // because MoltenVR streams a real Quest's. Apps built on OpenXR take the grip as it is.
        // Without it an OVRPlugin app's hands were held at the wrong angle (2026-11-30).
        env["KL_OVRP_TOUCH_FRAME"] = "1"
        // XR_FB_space_warp by name: some players stop without it, and one that gets it is
        // refused its motion-vector swapchain and draws every frame itself.
        env["KL_XR_SPACE_WARP"] = "1"
        // The internet, for the player itself, as on a headset: apps sign in to their own
        // accounts and download their content. Off for an app whose settings say so (the
        // companion's switch): then no name resolves and no connection is made. Meta's own hosts
        // never resolve (KL_NET_NO_META: oculus.com, oculuscdn.com, facebook.com, facebook.net,
        // fbcdn.net, meta.com): there is no Meta account here, the player is Klepton's stand-in
        // offline user, and an app would send that made-up user to Meta with its analytics and
        // leaderboard requests. An app's settings may lift it ("runner": {"KL_NET_NO_META": "0"}).
        let settings = app.settings
        if settings.network == false {
            env["KL_NET_OFFLINE"] = "1"
        } else {
            env["KL_NET_NO_META"] = "1"
        }
        // What the app's other half handed over (`kl_jni_appsession.c` in the patch).
        if let session { env["KL_APP_SESSION"] = session.path }
        if let extras { env["KL_APP_EXTRAS"] = extras.path }
        // How the player's own Java methods are answered: the app's extensions say, by name and
        // signature, from the runner's fixed set of answers (docs/extensions.md). A line each:
        // method, signature, answer. Only for a player started with a session, as before.
        let java = session == nil ? [] : Extensions.active(for: app.package).flatMap(\.manifest.java)
        if !java.isEmpty {
            let table = app.folder.appendingPathComponent("session-java")
            try java.map { "\($0.method) \($0.signature) \($0.answer)" }.joined(separator: "\n").appending("\n")
                .write(to: table, atomically: true, encoding: .utf8)
            env["KL_APP_JAVA"] = table.path
        }
        // Its sound's level is Halliday's to set, also while it plays (the volume keys).
        Self.setVolume(min(max(UserDefaults.standard.object(forKey: "volume") as? Float ?? 0.5, 0), 1)) // Settings.volume
        env["KL_AUDIO_VOLUME_FILE"] = Self.volumeFile.path
        // Its sound goes straight to the headset's own audio output when the headset is there,
        // so Halliday needn't capture the Mac's mix to carry it there (`updateGameAudio`): a
        // capture has the headset's frames composited, later and uneven.
        if let uid = SystemGameAudio.headsetOutputUID() { env["KL_AUDIO_DEVICE_UID"] = uid }
        // This app's own settings last: they may change any of the above.
        // (An empty value takes a setting away: some are on by being there at all.)
        for (name, value) in settings.runner where name.hasPrefix("KL_") { env[name] = value.isEmpty ? nil : value }
        let toHeadset = !(env["KL_AUDIO_DEVICE_UID"] ?? "").isEmpty
        // A crash's report reaches Halliday with the rest of what it prints, not a copy of its
        // own in /tmp (Klepton's default: readable by anyone on the Mac, and unfiltered).
        env["KL_CRASH_LOG"] = ""
        // The Mac's keyboard types into an app's text field (the platform's own: Unity's
        // TouchScreenKeyboard, Unreal's virtual keyboard, which stays open for it): the runner
        // says when one opens and takes what is typed on its standard input (the patch's end
        // of `kl_jni_softinput.c`). Typed text is in no log.
        env["KL_SOFT_INPUT_STDIN"] = "1"
        if app.engine == "Unreal" { env["KL_UE_KEYBOARD"] = "1" }
        let process = Process()
        process.executableURL = runtime.appendingPathComponent("klepton-runner")
        process.arguments = ["game/lib/arm64-v8a"]
        process.currentDirectoryURL = work
        process.environment = env
        // What it prints comes through Halliday (`RunOutput`): into a file beside the app, the
        // newest run only, as the logs allow (none while they are off; apps by pseudonym).
        let logFile = app.folder.appendingPathComponent("latest.log")
        try? fm.removeItem(at: logFile)
        let pipe = Pipe()
        process.standardOutput = pipe
        process.standardError = pipe
        let typing = Pipe()
        process.standardInput = typing
        let output = RunOutput(pipe: pipe, file: LogPrivacy.logsOn ? logFile : nil)
        output.onField = { [weak self] open, secure in
            self?.lock.lock()
            self?.field = open ? (secure: secure, to: typing.fileHandleForWriting) : nil
            self?.lock.unlock()
            let changed = self?.onTextField
            DispatchQueue.main.async { changed?(open, secure) }
        }
        process.terminationHandler = { [weak self] p in
            // What it printed last, before its end is told.
            output.finish()
            Self.learnGraphics(app, gles: output.sawGLES, vulkan: output.sawVulkan)
            self?.lock.lock()
            if self?.running?.process === p { self?.running = nil; self?.field = nil }
            self?.failures[app.package] = output.lastFailure
            self?.lock.unlock()
            ended(p.terminationStatus)
        }
        try process.run()
        output.start()
        lock.lock()
        running = (app.package, process)
        playsToHeadset = toHeadset
        lock.unlock()
    }

    /// Ends the running app, if any (after Halliday asked it to quit and it didn't).
    func stop() {
        lock.lock()
        let process = running?.process
        lock.unlock()
        if process?.isRunning == true { process?.terminate() }
    }

    /// Why an app's last run gave up: the last line it printed that says something failed,
    /// without the logger's prefix (`RunOutput.lastFailure`).
    func failure(of package: String) -> String? { lock.lock(); defer { lock.unlock() }; return failures[package] }
    private var failures: [String: String] = [:]

    /// What an install did, in a sentence.
    static func describe(_ done: Installed) -> String {
        let app = done.app
        let data = ByteCountFormatter.string(fromByteCount: done.dataAdded, countStyle: .file)
        if done.onlyData { return done.dataAdded > 0 ? "\(app.name)'s data file is installed (\(data))" : "\(app.name)'s data file was already installed" }
        if !app.canStart { return "\(app.name) is installed, but Halliday can't start this kind of app yet" }
        if app.needsData && app.dataFiles == 0 {
            return "\(app.name) is installed, but it needs its data file (.obb): open it in Files or drop it on the companion"
        }
        return done.dataAdded > 0 ? "\(app.name) is installed with its data (\(data)): it is in Games" : "\(app.name) is installed: it is in Games"
    }

    // --- From the command line (`halliday --install-apk FILE`, `--quest-apps`) ---

    static func installCommand(_ path: String) -> Bool {
        do {
            for done in try shared.install(URL(fileURLWithPath: path)) {
                let app = done.app
                print("\(describe(done)). \(app.version) (\(app.package), \(app.engine)) in \(app.folder.path)")
            }
            return true
        } catch {
            print("\(error)")
            return false
        }
    }

    static func listCommand() {
        assignAliases()
        let apps = installed()
        if apps.isEmpty { print("No Quest apps installed (halliday --install-apk FILE.apk|.obb|.zip).") }
        for app in apps {
            let data = app.dataFiles > 0 ? " · data \(ByteCountFormatter.string(fromByteCount: app.dataBytes, countStyle: .file))"
                : app.needsData ? " · needs its data file (.obb)" : ""
            print("\(app.name) \(app.version) · \(app.package) · \(app.engine)\(data) · \(app.alias) in logs\(app.canStart ? "" : " · no way to start it yet")")
        }
        print(runtimeFolder == nil ? "Klepton's runner isn't in this build (make klepton)." : "Runner: \(runtimeFolder!.path)")
    }
}

/// What a Quest app's runner prints, read as it comes: written to the run's log (each line as
/// `LogPrivacy` allows, nothing without a file), and what Halliday needs from it kept in memory
/// whether or not a log is written: what the app draws with, and the last failure it reported.
final class RunOutput: @unchecked Sendable {
    private let pipe: Pipe
    private let file: FileHandle?
    private let lock = NSLock()
    private let done = DispatchSemaphore(value: 0)
    private var gles = false, vulkan = false, failure: String?
    /// A text field of the app opened or closed (the runner's `[keyboard]` lines): open, secure.
    var onField: ((Bool, Bool) -> Void)?

    init(pipe: Pipe, file: URL?) {
        self.pipe = pipe
        if let file {
            FileManager.default.createFile(atPath: file.path, contents: nil)
            self.file = FileHandle(forWritingAtPath: file.path)
        } else {
            self.file = nil
        }
    }

    var sawGLES: Bool { lock.lock(); defer { lock.unlock() }; return gles }
    var sawVulkan: Bool { lock.lock(); defer { lock.unlock() }; return vulkan }
    var lastFailure: String? { lock.lock(); defer { lock.unlock() }; return failure }

    /// Reads until the runner (and anything it started) closes its output, on a thread of its own.
    func start() {
        let thread = Thread { [self] in
            let input = pipe.fileHandleForReading
            var pending = Data()
            while true {
                let chunk = input.availableData
                if chunk.isEmpty { break }
                pending.append(chunk)
                guard let last = pending.lastIndex(of: 10) else { continue }
                take(pending[pending.startIndex...last])
                pending = Data(pending[(last + 1)...])
            }
            if !pending.isEmpty { take(pending) }
            try? file?.close()
            done.signal()
        }
        thread.name = "quest-output"
        thread.start()
    }

    /// Waits (a moment at most) for what was printed before the end.
    func finish() { _ = done.wait(timeout: .now() + 2) }

    private func take(_ data: Data) {
        let text = String(decoding: data, as: UTF8.self)
        var written = ""
        for line in text.split(separator: "\n", omittingEmptySubsequences: false) {
            if line.contains("  [egl] context ") { lock.lock(); gles = true; lock.unlock() }
            if line.contains("  [vk] vkCreateInstance") { lock.lock(); vulkan = true; lock.unlock() }
            if line.hasPrefix("  [keyboard] open") { onField?(true, line.hasSuffix(" secure")) }
            if line == "  [keyboard] closed" { onField?(false, false) }
            for marker in ["failed: ", "FAIL: "] {
                if let r = line.range(of: marker) {
                    let why = LogPrivacy.redact(String(line[r.upperBound...]).trimmingCharacters(in: .whitespaces))
                    lock.lock(); failure = why; lock.unlock()
                }
            }
            if file != nil { written += LogPrivacy.redact(String(line)) + "\n" }
        }
        if let file, !written.isEmpty {
            // The split leaves one empty piece after the last newline.
            try? file.write(contentsOf: Data(written.dropLast(text.hasSuffix("\n") ? 1 : 0).utf8))
        }
    }
}
