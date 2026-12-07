// What Halliday's logs may say. Two of the user's choices, in the companion's Overview:
//
// - Logs kept or not (UserDefaults `keepLogs`, on until the user says otherwise). Off, nothing
//   is written: not Halliday's log (`~/Library/Logs/Halliday.log`, stdout and stderr go to
//   /dev/null), not a Quest app's run (`latest.log` in its folder). Turning them off also
//   deletes the logs already written.
// - Apps named by pseudonym (UserDefaults `logPseudonyms`, on until the user says otherwise):
//   every Quest app is "Game N" in every log line, its name and its package both, N given at
//   install in the order apps were installed and never given again (`QuestApps.assignAlias`).
//   A line is checked against every app this run has known, removed ones too, so a line about
//   an app being removed is covered as well. What an app prints about itself under some other
//   name (its product name, when that isn't the one Halliday shows) isn't known, and stays.
//
// `log()` and the reader of a Quest app's output (`QuestApps.launch`) go through here; the
// state is read on every log line, from any thread, behind a lock.

import Foundation

enum LogPrivacy {
    private static let lock = NSLock()
    nonisolated(unsafe) private static var keep: Bool = UserDefaults.standard.object(forKey: "keepLogs") as? Bool ?? true
    nonisolated(unsafe) private static var hide: Bool = UserDefaults.standard.object(forKey: "logPseudonyms") as? Bool ?? true
    /// What to replace, longest first (a package before the name inside it).
    nonisolated(unsafe) private static var pairs: [(String, String)] = []

    static var logsOn: Bool { lock.lock(); defer { lock.unlock() }; return keep }
    static var pseudonyms: Bool { lock.lock(); defer { lock.unlock() }; return hide }

    /// Halliday's log and the one before it.
    static var halliday: URL { RuntimePaths.log }
    static var hallidayPrevious: URL { RuntimePaths.log.deletingPathExtension().appendingPathExtension("previous.log") }

    /// The apps' names and packages, and their pseudonyms. Merged, never shrunk: an app removed
    /// this run is still covered.
    static func know(_ apps: [QuestApp]) {
        lock.lock()
        defer { lock.unlock() }
        var known = Dictionary(pairs, uniquingKeysWith: { a, _ in a })
        for app in apps where !app.alias.isEmpty {
            for word in [app.package, app.name] where word.count >= 3 && word != app.alias { known[word] = app.alias }
        }
        pairs = known.sorted { $0.key.count > $1.key.count }.map { ($0.key, $0.value) }
    }

    /// A line as it may be written.
    static func redact(_ line: String) -> String {
        lock.lock()
        let on = hide, list = pairs
        lock.unlock()
        guard on else { return line }
        var out = line
        for (word, alias) in list where out.contains(word) { out = out.replacingOccurrences(of: word, with: alias) }
        // Unity prints its project's own company and product names as it starts, which need
        // not be the names in the app's manifest: neither is kept.
        for label in ["Unity: Company Name:", "Unity: Product Name:"] {
            if let r = out.range(of: label) { out = String(out[..<r.upperBound]) + " (hidden)" }
        }
        return out
    }

    static func setPseudonyms(_ on: Bool) {
        lock.lock(); hide = on; lock.unlock()
        UserDefaults.standard.set(on, forKey: "logPseudonyms")
    }

    /// Logs on or off from now. Off: Halliday's output goes nowhere and every log already
    /// written is deleted; on: a new log is started.
    static func setLogsOn(_ on: Bool) {
        lock.lock(); keep = on; lock.unlock()
        UserDefaults.standard.set(on, forKey: "keepLogs")
        guard isatty(STDOUT_FILENO) == 0 else { return }
        fflush(stdout); fflush(stderr)
        if on {
            freopen(halliday.path, "a", stdout)
            freopen(halliday.path, "a", stderr)
            log("[logs] logs on")
        } else {
            freopen("/dev/null", "w", stdout)
            freopen("/dev/null", "w", stderr)
            deleteLogs()
        }
    }

    /// At launch, before anything is written: Halliday's output to its log file (the one before
    /// kept beside it), or, with logs off, nowhere. Only when there is no terminal to print to.
    static func startLog() {
        // Debug: --log-file PATH writes this run's log there and leaves the real logs alone
        // (the headset check: a test run must not replace a session's log).
        let args = CommandLine.arguments
        if let i = args.firstIndex(of: "--log-file"), i + 1 < args.count {
            freopen(args[i + 1], "w", stdout)
            freopen(args[i + 1], "a", stderr)
            return
        }
        guard isatty(STDOUT_FILENO) == 0 else { return }
        let fm = FileManager.default
        if logsOn {
            // The run before is kept beside it: a session worth reading is often followed by a
            // restart (or a test run) before anyone reads it.
            try? fm.removeItem(at: hallidayPrevious)
            try? fm.moveItem(at: halliday, to: hallidayPrevious)
            freopen(halliday.path, "w", stdout)
            freopen(halliday.path, "a", stderr)
        } else {
            freopen("/dev/null", "w", stdout)
            freopen("/dev/null", "w", stderr)
        }
    }

    /// Every log Halliday and its Quest apps' runs wrote.
    static func deleteLogs() {
        let fm = FileManager.default
        for file in [halliday, hallidayPrevious] { try? fm.removeItem(at: file) }
        for folder in (try? fm.contentsOfDirectory(at: QuestApps.folder, includingPropertiesForKeys: nil)) ?? [] {
            for name in ["latest.log", "crash.log"] { try? fm.removeItem(at: folder.appendingPathComponent(name)) }
        }
        // Where the runner kept a copy of a crash's report before Halliday told it not to.
        let tmp = URL(fileURLWithPath: "/tmp/klepton-crash.log")
        if let owner = (try? fm.attributesOfItem(atPath: tmp.path))?[.ownerAccountID] as? NSNumber, owner.uint32Value == getuid() {
            try? fm.removeItem(at: tmp)
        }
    }
}
