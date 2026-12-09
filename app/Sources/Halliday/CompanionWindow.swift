// The companion: Halliday's window on the Mac's own screen, for what is easier with the headset
// off (ROADMAP W16): what the headset and the controllers are doing, the settings, the apps
// installed from .apk files (installing one, by a file dialog or by dropping it on the window),
// the display and tracking adjustments. It is an ordinary Mac window (SwiftUI in an NSWindow):
// while it is the key window the mouse is the Mac's, not the VR pointer's (`AppDelegate`
// `companionIsFront`), and "Back to the headset" hands it over again.
//
// Everything it sets goes through `Settings.shared`, as the panels in VR do, so the two are
// always in step; what it shows of the running session is asked for twice a second.

import AppKit
import SwiftUI
import UniformTypeIdentifiers

/// What the companion shows of the running session.

struct CompanionStatus: Equatable {
    var onHeadset = false
    var headset = "Not connected"
    var displayHz = 0
    var framesPerSecond = 0.0
    var controllers: [String] = []
    /// Both controllers, connected or not, for the Controllers section.
    var controllerStates = [SenseControllerStatus(name: "Left"), SenseControllerStatus(name: "Right")]
    /// The optional Bluetooth adapter for the controllers.
    var adapter = SenseAdapterSummary()
    var playing: String?
    /// Nil without the headset (no cameras).
    var passthrough: Bool?
    var predictionMs = 0
    /// Halliday shows on the Mac's screen though the headset is connected, and whether there
    /// is a headset to switch to at all.
    var desktopMode = false
    var canSwitchOutput = false
    var gameAudio = "Ready for a VR game"
    var refreshRates: [Int] = []
    var refreshSwitching = false
}

/// A Windows VR game from any supported Wine application.
struct CompanionGame: Equatable, Identifiable {
    let id: String
    let name: String
    let status: String
    let source: String
    var canPlay = false
    /// Set up for Halliday (Undo is offered), or still to set up; nil: nothing to do yet.
    let setUp: Bool?
}

struct CompanionGameLibrary {
    var games: [CompanionGame]
    var hasGameHub: Bool
    var crossOverInstallations: [CrossOverInstallation]
    var selectedCrossOverPath: String
}

/// A window of the Mac, as the companion lists it.
struct CompanionMacWindow: Equatable, Identifiable {
    let id: UInt32
    let app: String
    let title: String
    let inVR: Bool
    /// Why it can't be brought in as it is (minimized, full screen, another Space), if so.
    let hint: String?
}

/// What a frame costs, from the last few seconds (the log's `[stat]` line).
struct CompanionFrame: Equatable {
    var framesPerSecond = 0.0
    var gpuMs = 0.0, gpuWorstMs = 0.0
    var layers = 0
    var captures = 0, captureMegapixels = 0.0, seconds = 0.0
    var parts: [String] = []
}

@MainActor
final class CompanionModel: ObservableObject {
    @Published var games: [CompanionGame] = []
    @Published var hasGameHub = false
    @Published var crossOverInstallations: [CrossOverInstallation] = []
    @Published var selectedCrossOverPath = ""
    @Published var windowsOpenXRPreview = false
    @Published var windowsOpenXRBackend = WindowsOpenXRSupport.Backend.automatic
    @Published var macWindows: [CompanionMacWindow] = []
    @Published var windowsLoading = false
    @Published var frame = CompanionFrame()
    /// The last minutes' GPU time a frame, oldest first (for the chart).
    @Published var frameHistory: [Double] = []

    var readGames: (() -> CompanionGameLibrary)?
    var onGame: ((String, Bool) -> Void)?
    var onPlayGame: ((String) -> Void)?
    var onChooseCrossOver: ((String) -> Void)?
    var onOpenCrossOver: (() -> Void)?
    var onImportWindowsGame: (() -> Void)?
    var onRefreshGames: (() -> Void)?
    var onWindowsOpenXRPreview: ((Bool) -> Void)?
    var onWindowsOpenXRBackend: ((WindowsOpenXRSupport.Backend) -> Void)?
    var onOpenGameHub: (() -> Void)?
    var readWindows: (() async -> [CompanionMacWindow])?
    var onWindow: ((UInt32, Bool) async -> Void)?
    var readFrame: (() -> CompanionFrame)?

    func refreshWindows() {
        guard !windowsLoading, let readWindows else { return }
        windowsLoading = true
        Task { @MainActor in
            macWindows = await readWindows()
            windowsLoading = false
        }
    }

    func move(_ window: CompanionMacWindow) {
        guard let onWindow else { return }
        Task { @MainActor in
            await onWindow(window.id, !window.inVR)
            refreshWindows()
        }
    }

    @Published var status = CompanionStatus()
    @Published var apps: [QuestApp] = []
    /// Installed extensions; the one waiting for the user's yes; why the last one couldn't be read.
    @Published var extensions: [CompanionExtension] = []
    @Published var pendingExtension: PendingExtension?
    @Published var extensionProblem: String?
    /// A GitHub link being fetched.
    @Published var fetchingExtension = false
    @Published var places: [Environments.Place] = []
    /// Bumped at every refresh, so controls bound to `Settings` follow changes made in VR.
    @Published var tick = 0
    @Published var notice: String?
    /// What the last "Look for the headset" found.
    @Published var headsetSearch: String?

    var readStatus: (() -> CompanionStatus)?
    var onRecenter: (() -> Void)?
    /// The controllers' Bluetooth adapter: look for controllers in pairing mode (or stop), forget a hand's (0 left, 1 right).
    var onAdapterPairing: ((Bool) -> Void)?
    var onAdapterForget: ((Int) -> Void)?
    /// Look for the adapter now, and try again one that failed.
    var onAdapterLook: (() -> Void)?
    var onPassthrough: (() -> Void)?
    var onInstall: ((URL) -> Void)?
    var onRemove: ((QuestApp) -> Void)?
    var onPlay: ((QuestApp) -> Void)?
    var onBackToHeadset: (() -> Void)?
    var onDesktopMode: ((Bool) -> Void)?
    /// Looks for the headset now; says what was found.
    var onLookForHeadset: (() -> String)?
    var onQuit: (() -> Void)?
    var onPrediction: ((Int) -> Void)?
    var onRefreshRate: ((Int) -> Void)?

    /// Everything: what is in memory now, the folders off the main thread.
    func refresh() {
        refreshStatus()
        rescan()
    }

    /// What is in memory (twice a second): the session's state, the frame's figures, the games,
    /// and whether a setting changed. Each value is published only when it changed, and nothing
    /// here reads the disk: every publication re-renders the companion on the main thread, which
    /// also starts the headset's frames. Twice a second, three folder scans and a re-render of
    /// the whole window (`tick` was bumped every time) cost a refresh of the headset each time,
    /// a stutter every half second (found with the `[hitch]` lines).
    func refreshStatus() {
        // Nobody sees it while the headset is worn and the companion isn't in use, and even a
        // re-render for a changed figure (the frame rate, every 2 s) cost the headset a refresh:
        // nothing is published then. It catches up at the next look once the headset is off or
        // the companion is the key window.
        if isQuiet?() == true { return }
        if let s = readStatus?(), s != status { status = s }
        if let g = readGames?() {
            if g.games != games { games = g.games }
            if g.hasGameHub != hasGameHub { hasGameHub = g.hasGameHub }
            if g.crossOverInstallations != crossOverInstallations { crossOverInstallations = g.crossOverInstallations }
            if g.selectedCrossOverPath != selectedCrossOverPath { selectedCrossOverPath = g.selectedCrossOverPath }
        }
        if let f = readFrame?(), f != frame {
            frame = f
            if f.gpuMs > 0 { frameHistory = Array((frameHistory + [f.gpuMs]).suffix(60)) }
        }
        // The settings' controls read `Settings.shared` directly: re-rendered when one changed
        // (here or in VR), not on every look.
        if Settings.shared.revision != settingsSeen {
            settingsSeen = Settings.shared.revision
            tick &+= 1
        }
        if CACurrentMediaTime() - lastScan > 3 { rescan() }
    }

    /// True while nothing should be published (`refreshStatus`).
    var isQuiet: (() -> Bool)?
    private var settingsSeen = -1
    private var scanning = false
    private var lastScan = 0.0

    /// The folders (the apps installed, the extensions, the places), read on a task of its own;
    /// what changed is published on the main thread.
    func rescan() {
        guard !scanning else { return }
        scanning = true
        lastScan = CACurrentMediaTime()
        Task.detached(priority: .utility) { [weak self] in
            let installed = QuestApps.installed()
            let ext = Extensions.installed().map(CompanionExtension.init)
            let files = Environments.files()
            await MainActor.run { [weak self] in
                guard let self else { return }
                self.scanning = false
                if installed != self.apps { self.apps = installed }
                if ext != self.extensions { self.extensions = ext }
                let all = Environments.all(files: files)
                if all != self.places { self.places = all }
            }
        }
    }

    func lookForHeadset() {
        headsetSearch = onLookForHeadset?()
        refresh()
    }

    /// A control's binding to one of Halliday's settings.
    func setting<T>(_ path: ReferenceWritableKeyPath<Settings, T>) -> Binding<T> {
        Binding(get: { Settings.shared[keyPath: path] }, set: { [weak self] in
            Settings.shared[keyPath: path] = $0
            self?.tick &+= 1
        })
    }

    func setGameSpacewarp(_ enabled: Bool) {
        Settings.shared.setGameSpacewarp(enabled)
        tick &+= 1
    }

    func install(_ url: URL) {
        // A link dropped from a browser: an extension on GitHub.
        if !url.isFileURL {
            installFromGitHub(url.absoluteString)
            return
        }
        // A Quest app: an .apk, its data file (.obb), an archive holding an APK (.zip, .xapk) or
        // a folder with an APK in it (SideQuest's bundles unpacked).
        let ext = url.pathExtension.lowercased()
        let fm = FileManager.default
        let holdsAPK = ext != "hallidayext" && ((try? fm.contentsOfDirectory(atPath: url.path)) ?? []).contains { $0.lowercased().hasSuffix(".apk") }
        if QuestApps.isInstallable(url) || holdsAPK {
            notice = "Installing \(url.deletingPathExtension().lastPathComponent)…"
            onInstall?(url)
            return
        }
        // An extension: a .hallidayext folder, a .zip, or any folder holding a manifest.json.
        if ext == "hallidayext" || ext == "zip" || fm.fileExists(atPath: url.appendingPathComponent("manifest.json").path) {
            openExtension(url)
            return
        }
        notice = "\(url.lastPathComponent) is neither an app (.apk, .obb, or a .zip holding them) nor an extension"
    }

    func chooseAPK() {
        let panel = NSOpenPanel()
        panel.allowedContentTypes = ["apk", "obb", "xapk", "zip"].map { UTType(filenameExtension: $0) ?? .data }
        panel.allowsMultipleSelection = true
        panel.message = "Choose apps made for standalone headsets (.apk files), their data files (.obb), or archives holding both (.zip)"
        panel.prompt = "Install"
        guard panel.runModal() == .OK else { return }
        for url in panel.urls { install(url) }
    }
}

@MainActor
final class CompanionWindow: NSObject, NSWindowDelegate {
    let model = CompanionModel()
    let window: NSWindow
    private var timer: Timer?
    /// The companion became the key window: the mouse is the Mac's now.
    var onFocus: (() -> Void)?

    override init() {
        window = NSWindow(contentRect: NSRect(x: 0, y: 0, width: 900, height: 620),
                          styleMask: [.titled, .closable, .miniaturizable, .resizable, .fullSizeContentView], backing: .buffered, defer: true)
        super.init()
        window.title = RuntimePaths.displayName
        window.titlebarAppearsTransparent = true
        window.isReleasedWhenClosed = false
        window.isRestorable = false
        window.appearance = NSAppearance(named: .darkAqua)
        window.minSize = NSSize(width: 760, height: 520)
        window.contentView = NSHostingView(rootView: CompanionView(model: model))
        window.delegate = self
        window.setFrameAutosaveName("HallidayCompanion")
    }

    /// Shows it on the Mac's main screen. `activating`: also makes it the key window (the menu's
    /// command); without, it is only put in view (at launch, the headset keeps the mouse).
    func show(activating: Bool) {
        if !window.isVisible, window.frameAutosaveName.isEmpty || UserDefaults.standard.string(forKey: "NSWindow Frame HallidayCompanion") == nil,
           let screen = NSScreen.screens.first {
            let f = screen.visibleFrame
            window.setFrameOrigin(NSPoint(x: f.midX - window.frame.width / 2, y: f.midY - window.frame.height / 2))
        }
        // Never on the headset's display, where it can't be seen.
        if let screen = window.screen, let main = NSScreen.screens.first, screen != main,
           Headsets.supported.contains(where: { $0.isDisplay(screen) }) {
            let f = main.visibleFrame
            window.setFrameOrigin(NSPoint(x: f.midX - window.frame.width / 2, y: f.midY - window.frame.height / 2))
        }
        model.refresh()
        if activating {
            NSApp.activate(ignoringOtherApps: true)
            window.makeKeyAndOrderFront(nil)
        } else {
            window.orderFrontRegardless()
        }
        if timer == nil {
            let t = Timer(timeInterval: 0.5, repeats: true) { [weak self] _ in
                Task { @MainActor in
                    guard let self, self.window.isVisible, !self.window.isMiniaturized else { return }
                    self.model.refreshStatus()
                }
            }
            RunLoop.main.add(t, forMode: .common)
            timer = t
        }
    }

    func windowDidBecomeKey(_ notification: Notification) { onFocus?() }
}

// MARK: - Views

private enum Section: String, CaseIterable, Identifiable {
    case overview = "Overview", sound = "Sound and display", space = "Space", apps = "Apps", extensions = "Extensions", games = "Games",
         windows = "Mac windows", browser = "Browser", controllers = "Controllers", tracking = "Tracking", performance = "Performance", controls = "Controls"
    var id: String { rawValue }
    var symbol: String {
        switch self {
        case .overview: "visionpro"
        case .sound: "speaker.wave.2"
        case .space: "square.3.layers.3d"
        case .apps: "gamecontroller"
        case .extensions: "puzzlepiece.extension"
        case .browser: "globe"
        case .tracking: "scope"
        case .controllers: "gamecontroller.fill"
        case .games: "desktopcomputer"
        case .windows: "macwindow.on.rectangle"
        case .performance: "speedometer"
        case .controls: "dpad"
        }
    }
}

let companionAccent = Color(red: 0x8A / 255, green: 0xB4 / 255, blue: 1)

@MainActor
func nativeOpenXRSnapshotView() -> some View {
    CompanionView(model: CompanionModel(), initialSection: .games)
}

private struct CompanionView: View {
    @ObservedObject var model: CompanionModel
    /// Debug: --companion-section NAME opens on that section.
    @State private var section: Section? = {
        let a = CommandLine.arguments
        return a.firstIndex(of: "--companion-section").flatMap { $0 + 1 < a.count ? Section(rawValue: a[$0 + 1]) : nil } ?? .overview
    }()
    @State private var dropping = false
    @State private var quitting = false
    @ObservedObject private var setup = Setup.shared

    init(model: CompanionModel, initialSection: Section? = nil) {
        _model = ObservedObject(wrappedValue: model)
        if let initialSection { _section = State(initialValue: initialSection) }
    }

    var body: some View {
        Group {
            if setup.showing { SetupView(model: model) } else { sections }
        }
        .tint(companionAccent)
        .overlay(alignment: .bottom) {
            if let notice = model.notice {
                Text(notice)
                    .padding(.horizontal, 16).padding(.vertical, 10)
                    .background(.regularMaterial, in: Capsule())
                    .padding(.bottom, 18)
                    .task(id: notice) {
                        try? await Task.sleep(nanoseconds: 4_000_000_000)
                        if model.notice == notice { model.notice = nil }
                    }
            }
        }
        .overlay {
            if dropping {
                RoundedRectangle(cornerRadius: 14).strokeBorder(companionAccent, style: StrokeStyle(lineWidth: 3, dash: [10, 6]))
                    .background(companionAccent.opacity(0.08), in: RoundedRectangle(cornerRadius: 14))
                    .overlay(Label("Drop to install", systemImage: "square.and.arrow.down").font(.title2.weight(.semibold)))
                    .padding(10)
                    .allowsHitTesting(false)
            }
        }
        // An .apk or an extension dropped anywhere on the window is installed (an extension after
        // the user has seen what it is).
        .onDrop(of: [.fileURL, .url], isTargeted: $dropping) { providers in
            for provider in providers {
                _ = provider.loadObject(ofClass: URL.self) { url, _ in
                    guard let url else { return }
                    Task { @MainActor in model.install(url) }
                }
            }
            return true
        }
    }

    private var sections: some View {
        NavigationSplitView {
            List(Section.allCases, selection: $section) { s in
                Label(s.rawValue, systemImage: s.symbol).tag(s)
            }
            .navigationSplitViewColumnWidth(min: 190, ideal: 210, max: 240)
            .safeAreaInset(edge: .bottom) {
                VStack(spacing: 8) {
                    if model.status.onHeadset {
                        Button { model.onBackToHeadset?() } label: {
                            Label("Back to the headset", systemImage: "arrow.uturn.backward").frame(maxWidth: .infinity)
                        }
                        .help("Gives the mouse and the keyboard back to Halliday in the headset (Control twice frees them again)")
                    }
                    Button(role: .destructive) { quitting = true } label: {
                        Label("Quit Halliday", systemImage: "power").frame(maxWidth: .infinity)
                    }
                    .help("Closes Halliday: the headset goes dark and the Mac's windows in VR go back to where they were")
                }
                .controlSize(.large)
                .padding(12)
                .confirmationDialog("Quit Halliday?", isPresented: $quitting) {
                    Button("Quit Halliday", role: .destructive) { model.onQuit?() }
                } message: {
                    Text(model.status.playing.map { "\($0) is playing and will be closed. " } ?? "")
                        + Text("The Mac's windows in VR go back to where they were.")
                }
            }
        } detail: {
            ScrollView {
                VStack(alignment: .leading, spacing: 22) {
                    switch section ?? .overview {
                    case .overview: OverviewPane(model: model)
                    case .sound: SoundPane(model: model)
                    case .space: SpacePane(model: model)
                    case .apps: AppsPane(model: model)
                    case .extensions: ExtensionsPane(model: model)
                    case .browser: BrowserPane(model: model)
                    case .tracking: TrackingPane(model: model)
                    case .controllers: ControllersPane(model: model)
                    case .games: GamesPane(model: model)
                    case .windows: MacWindowsPane(model: model)
                    case .performance: PerformancePane(model: model)
                    case .controls: ControlsPane()
                    }
                }
                .padding(28)
                .frame(maxWidth: 680, alignment: .leading)
                .frame(maxWidth: .infinity, alignment: .leading)
            }
            .modifier(TitleBarBacking(page: section ?? .overview))
            .navigationTitle((section ?? .overview).rawValue)
        }
    }
}

/// The page's title sits in the window's title bar, which is clear: a page scrolled under it
/// ran through the title. As in the Mac's own apps, the bar is clear while the page is at its
/// top, and once the page is scrolled a strip of the window's own colour comes in under the
/// title, with a hairline where the page goes under it. Before macOS 15, which can't tell a
/// page how far it is scrolled, the strip is always there.
private struct TitleBarBacking: ViewModifier {
    let page: Section
    @State private var scrolled = false

    /// The strip shows from the first points of scroll (`offset`: how far the page's top is
    /// above its resting place; negative while it bounces at the top).
    static func shows(offset: CGFloat) -> Bool { offset > 2 }

    func body(content: Content) -> some View {
        Group {
            if #available(macOS 15, *) {
                content.onScrollGeometryChange(for: Bool.self) {
                    Self.shows(offset: $0.contentOffset.y + $0.contentInsets.top)
                } action: { _, now in scrolled = now }
            } else {
                content.onAppear { scrolled = true }
            }
        }
        .safeAreaInset(edge: .top, spacing: 0) {
            Divider().opacity(0.6)
                .background(Color(nsColor: .windowBackgroundColor), ignoresSafeAreaEdges: .top)
                .opacity(scrolled ? 1 : 0)
                .animation(.easeOut(duration: 0.18), value: scrolled)
                .allowsHitTesting(false)
        }
        // Another section starts at its top.
        .onChange(of: page) { if #available(macOS 15, *) { scrolled = false } }
    }
}

extension CompanionSnapshot {
    /// Uses the real companion navigation and controls; no visible window or setup changes.
    static func psvr2Tracking(to path: String) {
        let model = CompanionModel()
        render(CompanionView(model: model, initialSection: .tracking), to: path,
               size: CGSize(width: 1060, height: 1000))
    }

    /// The Controls section (`--companion-controls-snapshot OUT.png [WIDTH]`): the drawings, their
    /// legends and the guide, which list nothing of the Mac they are drawn on.
    static func controls(to path: String, width: CGFloat = 1060) {
        render(CompanionView(model: CompanionModel(), initialSection: .controls), to: path,
               size: CGSize(width: width, height: 2300))
    }

    /// The Controllers section (`--companion-controllers-snapshot OUT.png [STATE]`: absent,
    /// unsupported, ready, pairing, failed), with made-up controllers.
    static func controllers(to path: String, state: String = "ready") {
        let model = CompanionModel()
        var left = SenseControllerStatus(name: "Left"), right = SenseControllerStatus(name: "Right")
        left.connected = true; left.battery = 80; right.connected = true; right.battery = 55; right.charging = true
        var adapter = SenseAdapterSummary()
        switch state {
        case "unsupported": adapter.state = .unsupported("0a12:0001"); left.link = .mac; right.link = .mac
        case "failed":
            adapter.state = .failed("it did not answer"); adapter.usb = .init(vendor: 0x2357, product: 0x0604)
            left.link = .mac; right.link = .mac
        case "ready", "pairing":
            adapter.state = .ready; adapter.usb = .init(vendor: 0x2357, product: 0x0604)
            adapter.pairedLeft = true; adapter.pairing = state == "pairing"
            left.link = .adapter; left.reportsPerSecond = 398; left.pairedWithAdapter = true
            right.connected = state == "ready"; right.link = .mac
        default: left.connected = false; right.connected = false
        }
        model.status.adapter = adapter
        model.status.controllerStates = [left, right]
        render(CompanionView(model: model, initialSection: .controllers), to: path,
               size: CGSize(width: 1060, height: 1500))
    }

    static func gameImage(to path: String) {
        let model = CompanionModel()
        model.status.refreshRates = [90, 120]
        model.status.displayHz = 120
        render(CompanionView(model: model, initialSection: .sound), to: path,
               size: CGSize(width: 1060, height: 1200))
    }

}

struct CompanionCard<Content: View>: View {
    let title: String
    @ViewBuilder var content: Content
    var body: some View {
        VStack(alignment: .leading, spacing: 12) {
            Text(title.uppercased()).font(.caption.weight(.semibold)).foregroundStyle(.secondary).kerning(0.6)
            VStack(alignment: .leading, spacing: 14) { content }
                .padding(16)
                .frame(maxWidth: .infinity, alignment: .leading)
                .background(Color.white.opacity(0.05), in: RoundedRectangle(cornerRadius: 14))
                .overlay(RoundedRectangle(cornerRadius: 14).strokeBorder(Color.white.opacity(0.08)))
        }
    }
}

/// A titled slider with its value at the right.
private struct LevelRow: View {
    let title: String
    let value: String
    @Binding var level: Float
    let range: ClosedRange<Float>
    var step: Float = 0.05
    var body: some View {
        VStack(alignment: .leading, spacing: 4) {
            HStack {
                Text(title)
                Spacer()
                Text(value).foregroundStyle(.secondary).monospacedDigit()
            }
            Slider(value: $level, in: range, step: step)
        }
    }
}

private struct FactRow: View {
    let symbol: String
    let title: String
    let value: String
    var good: Bool?
    var body: some View {
        HStack(spacing: 12) {
            Image(systemName: symbol).frame(width: 22).foregroundStyle(good == false ? Color.orange : companionAccent)
            Text(title)
            Spacer()
            Text(value).foregroundStyle(.secondary).monospacedDigit()
        }
    }
}

private struct OverviewPane: View {
    @ObservedObject var model: CompanionModel
    @ObservedObject var permissions = Permissions.shared
    @ObservedObject var updates = Updates.shared
    var body: some View {
        let s = model.status
        if !Setup.shared.done {
            CompanionCard(title: "Setup") {
                HStack(spacing: 14) {
                    HallidayMark().frame(width: 54, height: 54)
                    VStack(alignment: .leading, spacing: 3) {
                        Text("Finish setting up Halliday").font(.headline)
                        Text("Your headset, permissions, your space and the controls: about three minutes.").font(.callout).foregroundStyle(.secondary)
                    }
                    Spacer()
                    Button("Continue setup") { Setup.shared.start() }.controlSize(.large).buttonStyle(.borderedProminent)
                }
            }
        } else if !permissions.allGranted { PermissionsCard(title: "Halliday needs your permission") }
        CompanionCard(title: "Headset") {
            FactRow(symbol: "visionpro", title: Headsets.current.shortName, value: s.headset, good: s.onHeadset)
            if s.displayHz > 0 { FactRow(symbol: "display", title: "Display", value: "\(s.displayHz) Hz") }
            if s.framesPerSecond > 0 {
                FactRow(symbol: "speedometer", title: "Frames shown", value: String(format: "%.0f a second", s.framesPerSecond),
                        good: s.displayHz == 0 || s.framesPerSecond > Double(s.displayHz) * 0.93)
            }
            if s.controllers.isEmpty {
                FactRow(symbol: "gamecontroller", title: "Controllers", value: "None connected", good: nil)
            } else {
                ForEach(s.controllers, id: \.self) { FactRow(symbol: "gamecontroller", title: "Controller", value: $0) }
            }
            if !s.onHeadset, !s.desktopMode {
                HStack(spacing: 10) {
                    Button { model.lookForHeadset() } label: { Label("Look for the headset", systemImage: "arrow.clockwise") }
                    Text("Halliday also notices a headset plugged in by itself.").font(.callout).foregroundStyle(.secondary)
                }
                if let found = model.headsetSearch {
                    Text(found).font(.callout).foregroundStyle(.secondary).fixedSize(horizontal: false, vertical: true)
                }
            }
        }
        if s.canSwitchOutput {
            CompanionCard(title: "Where Halliday shows") {
                Picker("Where Halliday shows", selection: Binding(get: { s.desktopMode }, set: { model.onDesktopMode?($0) })) {
                    Label("In the headset", systemImage: "visionpro").tag(false)
                    Label("On this Mac's screen", systemImage: "desktopcomputer").tag(true)
                }
                .pickerStyle(.segmented)
                .labelsHidden()
                Text(s.desktopMode
                     ? "Halliday is in a window on this Mac: click in it and move the mouse to look around. The headset's display is dark. What you had open is still open."
                     : "Halliday is in the headset. Switch to use it from this Mac's screen without putting the headset on; nothing is closed.")
                    .font(.callout).foregroundStyle(.secondary).fixedSize(horizontal: false, vertical: true)
            }
        }
        CompanionCard(title: "Now") {
            FactRow(symbol: "play.circle", title: "Playing", value: s.playing ?? "Nothing")
            HStack(spacing: 10) {
                Button { model.onRecenter?() } label: { Label("Recenter", systemImage: "scope") }
                if let on = s.passthrough {
                    Button { model.onPassthrough?() } label: { Label(on ? "Passthrough on" : "Passthrough", systemImage: on ? "eye.fill" : "eye") }
                }
            }
            .controlSize(.large)
        }
        if let new = updates.whatsNew { CompanionCard(title: "What's new in Halliday \(new.version)") {
            ReleaseNotesView(markdown: new.notes)
            Button("Got it") { updates.dismissWhatsNew() }.controlSize(.large)
        } }
        if updates.available { CompanionCard(title: "Updates") {
            FactRow(symbol: "app.badge", title: "Halliday", value: "Version \(updates.version)")
            Toggle(isOn: Binding(get: { updates.automatic }, set: { updates.setAutomatic($0) })) {
                VStack(alignment: .leading, spacing: 3) {
                    Text("Check for updates automatically")
                    Text("Once a day, from GitHub. Nothing about you or this Mac is sent, and nothing installs without your yes.")
                        .font(.callout).foregroundStyle(.secondary).fixedSize(horizontal: false, vertical: true)
                }
            }
            .toggleStyle(.switch)
            if let found = updates.waiting {
                HStack(spacing: 10) {
                    Label("Halliday \(found) is ready to install", systemImage: "arrow.down.circle.fill").foregroundStyle(companionAccent)
                    Spacer()
                    Button("Install…") { updates.checkNow() }.controlSize(.large).buttonStyle(.borderedProminent)
                }
                if let notes = updates.waitingNotes { ReleaseNotesView(markdown: notes) }
            } else {
                Button { updates.checkNow() } label: { Label("Check for updates", systemImage: "arrow.triangle.2.circlepath") }
                    .controlSize(.large)
            }
        } }
        LogsCard()
        Text("Halliday keeps running in the headset with this window closed: click Halliday in the Dock (or Window > Companion) to open it again. Drop an .apk file (or its .obb, or a .zip holding them) anywhere here to install it.")
            .font(.callout).foregroundStyle(.secondary)
    }
}

/// What Halliday's logs keep (`LogPrivacy`): whether they are written at all, and whether apps
/// are named in them or only by pseudonym.
private struct LogsCard: View {
    @State private var keep = LogPrivacy.logsOn
    @State private var pseudonyms = LogPrivacy.pseudonyms
    @State private var confirmingOff = false
    var body: some View {
        CompanionCard(title: "Logs") {
            Toggle(isOn: Binding(get: { keep }, set: { on in if on { keep = true; LogPrivacy.setLogsOn(true) } else { confirmingOff = true } })) {
                VStack(alignment: .leading, spacing: 3) {
                    Text("Keep logs")
                    Text("What Halliday and the apps it runs do, written on this Mac only, for finding out what went wrong. Nothing is sent anywhere.")
                        .font(.callout).foregroundStyle(.secondary).fixedSize(horizontal: false, vertical: true)
                }
            }
            .toggleStyle(.switch)
            Toggle(isOn: Binding(get: { pseudonyms }, set: { pseudonyms = $0; LogPrivacy.setPseudonyms($0) })) {
                VStack(alignment: .leading, spacing: 3) {
                    Text("Hide app names in logs")
                    Text("Apps are Game 1, Game 2… in the order they were installed (Apps shows which is which), so a log can be shared without saying what you play.")
                        .font(.callout).foregroundStyle(.secondary).fixedSize(horizontal: false, vertical: true)
                }
            }
            .toggleStyle(.switch)
            .disabled(!keep)
            if keep {
                Button { NSWorkspace.shared.activateFileViewerSelecting([LogPrivacy.halliday]) } label: { Label("Show the log", systemImage: "doc.text.magnifyingglass") }
            }
        }
        .confirmationDialog("Stop keeping logs?", isPresented: $confirmingOff) {
            Button("Stop and delete them", role: .destructive) { keep = false; LogPrivacy.setLogsOn(false) }
        } message: {
            Text("Halliday's log and the logs of the apps' last runs are deleted, and nothing is written until you turn this on again. Without them, a problem is harder to find.")
        }
    }
}

private struct SoundPane: View {
    @ObservedObject var model: CompanionModel
    var body: some View {
        let s = Settings.shared
        CompanionCard(title: "Field of view") {
            Toggle("FOV crop", isOn: model.setting(\.gameCropEnabled)).toggleStyle(.switch)
            LevelRow(title: "Horizontal FOV", value: "\(Int((s.gameCropHorizontal * 100).rounded()))%",
                     level: model.setting(\.gameCropHorizontal), range: Settings.gameCropRange, step: 0.01)
                .disabled(!s.gameCropEnabled).accessibilityIdentifier("game.cropHorizontal")
            LevelRow(title: "Vertical FOV", value: "\(Int((s.gameCropVertical * 100).rounded()))%",
                     level: model.setting(\.gameCropVertical), range: Settings.gameCropRange, step: 0.01)
                .disabled(!s.gameCropEnabled).accessibilityIdentifier("game.cropVertical")
            Text("100% keeps the full field. Lower values remove the outer sides and top/bottom at the same pixel density; the inner eye edges are preserved. Restart the game to apply FOV changes.")
                .font(.callout).foregroundStyle(.secondary).fixedSize(horizontal: false, vertical: true)
        }
        CompanionCard(title: "Game image") {
            Toggle("Performance HUD", isOn: model.setting(\.gamePerformanceHUD)).toggleStyle(.switch)
                .accessibilityIdentifier("game.performanceHUD")
            Text("Shows game FPS, display FPS, pose-to-display time and a frame-time history below your view. Applies live.")
                .font(.callout).foregroundStyle(.secondary).fixedSize(horizontal: false, vertical: true)
            Toggle("FSR 1", isOn: model.setting(\.gameFSREnabled)).toggleStyle(.switch)
            Text("Reconstructs a lower-resolution game image before showing it in the headset.")
                .font(.callout).foregroundStyle(.secondary).fixedSize(horizontal: false, vertical: true)
            LevelRow(title: "Game render scale", value: "\(s.gameRenderPercent)%",
                     level: Binding(get: { Float(s.gameRenderPercent) }, set: { model.setting(\.gameRenderPercent).wrappedValue = Int($0.rounded()) }),
                     range: Float(Settings.gameRenderPercentRange.lowerBound)...Float(Settings.gameRenderPercentRange.upperBound), step: 5)
            let geometry = gameImageSettingsGeometry(s)
            Text("\(geometry.renderSize.width)×\(geometry.renderSize.height) → \(geometry.imageTarget.width)×\(geometry.imageTarget.height) per eye")
                .font(.callout).foregroundStyle(.secondary).monospacedDigit()
            Text("Lower is faster; higher keeps more detail. Restart the game to apply render scale.")
                .font(.callout).foregroundStyle(.secondary).fixedSize(horizontal: false, vertical: true)
            Picker("Half frame rate", selection: model.setting(\.gameHalfFrameRateMode)) {
                ForEach(GameHalfFrameRateMode.allCases) { mode in Text(mode.title).tag(mode) }
            }.pickerStyle(.segmented)
                .accessibilityIdentifier("game.halfFrameRate")
            Text("Half: 60 game FPS at 120 Hz, or 45 at 90 Hz. Auto switches when the game cannot sustain full rate and checks for recovery. Applies live with Halliday; tracking and display stay at full rate.")
                .font(.callout).foregroundStyle(.secondary).fixedSize(horizontal: false, vertical: true)
            Toggle("Spacewarp 2×", isOn: Binding(get: { s.gameSpacewarpEnabled }, set: { model.setGameSpacewarp($0) }))
                .toggleStyle(.switch).accessibilityIdentifier("game.spacewarp")
            Text("Adds intermediate frames while half rate is active: 60 + 60 at 120 Hz, or 45 + 45 at 90 Hz. Auto uses it only when needed; Off shows real frames. Enabling Spacewarp from Off selects Half.")
                .font(.callout).foregroundStyle(.secondary).fixedSize(horizontal: false, vertical: true)
            Toggle("RCAS sharpening", isOn: model.setting(\.gameSharpeningEnabled)).toggleStyle(.switch)
            LevelRow(title: "Sharpness", value: "\(Int((s.gameSharpness * 100).rounded()))%",
                     level: model.setting(\.gameSharpness), range: Settings.gameSharpnessRange, step: 0.05)
            Text("Sharpening works with FSR on or off. FSR and sharpening changes apply immediately.")
                .font(.callout).foregroundStyle(.secondary).fixedSize(horizontal: false, vertical: true)
            Text("At 100% with FSR, Spacewarp and sharpening off, the game image is shown unchanged.")
                .font(.callout).foregroundStyle(.secondary).fixedSize(horizontal: false, vertical: true)
        }
        CompanionCard(title: "Sound") {
            LevelRow(title: "Volume", value: s.volume < 0.01 ? "Off" : "\(Int((s.volume * 100).rounded()))%", level: model.setting(\.volume), range: 0...1)
            Text("Videos, apps, relayed game audio and Halliday's own sounds play at this level.").font(.callout).foregroundStyle(.secondary)
            LevelRow(title: "Interface sounds", value: s.soundVolume < 0.01 ? "Off" : "\(Int((s.soundVolume * 100).rounded()))%",
                     level: model.setting(\.soundVolume), range: 0...1, step: 0.1)
            Toggle("Game audio in PS VR2", isOn: model.setting(\.gameSystemAudio)).toggleStyle(.switch)
                .accessibilityIdentifier("game.systemAudio")
            Text(model.status.gameAudio).font(.callout).foregroundStyle(.secondary)
            Text("Sends Mac audio to the headset while a VR game is running. Uses Screen & System Audio Recording permission.")
                .font(.caption).foregroundStyle(.secondary).fixedSize(horizontal: false, vertical: true)
        }
        CompanionCard(title: "Display") {
            HStack {
                Text("Refresh rate")
                Spacer()
                HStack(spacing: 8) {
                    ForEach([90, 120], id: \.self) { hz in
                        let selected = model.status.displayHz == hz
                        let available = model.status.refreshRates.contains(hz)
                        Button { model.onRefreshRate?(hz) } label: {
                            HStack(spacing: 5) {
                                Image(systemName: selected ? "checkmark.circle.fill" : "circle")
                                Text("\(hz) Hz").fontWeight(selected ? .semibold : .regular)
                            }
                            .padding(.horizontal, 12).padding(.vertical, 8)
                            .foregroundStyle(selected ? Color.white : Color.primary)
                            .background(selected ? companionAccent : Color.white.opacity(0.08), in: RoundedRectangle(cornerRadius: 10))
                        }
                        .buttonStyle(.plain)
                        .disabled(model.status.refreshSwitching || !available)
                        .opacity(selected || available ? 1 : 0.4)
                        .accessibilityLabel("\(hz) Hz")
                        .accessibilityValue(selected ? "Selected" : "Not selected")
                        .accessibilityIdentifier("display.refreshRate.\(hz)")
                    }
                }
                .accessibilityIdentifier("display.refreshRate")
            }
            Text(model.status.refreshSwitching ? "Switching the headset display…" : "Applies during the session. Half frame rate follows: 60 FPS at 120 Hz, 45 at 90 Hz.")
                .font(.callout).foregroundStyle(.secondary).fixedSize(horizontal: false, vertical: true)
            LevelRow(title: "Headset brightness", value: "\(Int((s.brightness * 100).rounded()))%", level: model.setting(\.brightness),
                     range: Settings.brightnessRange)
            LevelRow(title: "Dimming around the panels", value: "\(Int((s.dimming * 100).rounded()))%", level: model.setting(\.dimming),
                     range: Settings.dimmingRange)
        }
    }
}

private struct SpacePane: View {
    @ObservedObject var model: CompanionModel
    var body: some View {
        let s = Settings.shared
        CompanionCard(title: "You") {
            Picker("Mode", selection: model.setting(\.mode)) {
                ForEach(Settings.Mode.allCases, id: \.self) { Text($0.label).tag($0) }
            }
            .pickerStyle(.segmented)
            LevelRow(title: "Panel distance", value: String(format: "%.1f m", s.panelDistance), level: model.setting(\.panelDistance),
                     range: Settings.panelDistanceRange, step: 0.1)
            LevelRow(title: "Pointer speed", value: String(format: "%.1f×", s.pointerSpeed), level: model.setting(\.pointerSpeed),
                     range: Settings.pointerSpeedRange, step: 0.1)
            Toggle("Reduce motion", isOn: model.setting(\.reduceMotion))
            Text("Interface animations only; game frame rate is unchanged.")
                .font(.caption).foregroundStyle(.secondary)
            Toggle("Open the keyboard when a text field is chosen", isOn: model.setting(\.keyboardAuto))
            Toggle("Type with the Mac's keyboard in the headset", isOn: model.setting(\.macKeyboardInHeadset))
                .help("Choose a text field in the headset (the address bar, a page, Notes, the search) and type on the Mac's own keyboard. Halliday becomes the active app while you do. Off, the Mac's keys stay with the app that has them.")
            Toggle("Remember the windows' layout for each set of apps", isOn: model.setting(\.rememberLayouts))
        }
        CompanionCard(title: "Place") {
            LazyVGrid(columns: [GridItem(.adaptive(minimum: 132), spacing: 12)], spacing: 12) {
                ForEach(model.places, id: \.id) { place in
                    let chosen = s.environment == place.id
                    Button { model.setting(\.environment).wrappedValue = place.id } label: {
                        VStack(alignment: .leading, spacing: 6) {
                            RoundedRectangle(cornerRadius: 10)
                                .fill(LinearGradient(colors: [Color(nsColor: place.swatch.0), Color(nsColor: place.swatch.1)], startPoint: .top, endPoint: .bottom))
                                .frame(height: 64)
                                .overlay(RoundedRectangle(cornerRadius: 10).strokeBorder(chosen ? companionAccent : Color.white.opacity(0.1), lineWidth: chosen ? 2.5 : 1))
                            Text(place.name).font(.callout).foregroundStyle(chosen ? Color.primary : Color.secondary)
                        }
                    }
                    .buttonStyle(.plain)
                }
            }
            Button("Open the places folder") { NSWorkspace.shared.open(Environments.folder) }
                .help("2:1 pictures and 3D scenes put here show up as places")
        }
    }
}

private struct AppsPane: View {
    @ObservedObject var model: CompanionModel
    @State private var removing: QuestApp?
    @State private var editing: QuestApp?
    var body: some View {
        CompanionCard(title: "Install") {
            HStack(spacing: 14) {
                Image(systemName: "square.and.arrow.down").font(.system(size: 26)).foregroundStyle(companionAccent)
                VStack(alignment: .leading, spacing: 3) {
                    Text("Apps made for standalone headsets").font(.headline)
                    Text("Choose .apk files, or drop them on this window, with their data files (.obb) when they have them, or a .zip holding both. They show in Games in the headset.").font(.callout).foregroundStyle(.secondary)
                }
                Spacer()
                Button("Choose files…") { model.chooseAPK() }.controlSize(.large)
            }
        }
        CompanionCard(title: model.apps.isEmpty ? "Installed" : "Installed · \(model.apps.count)") {
            if model.apps.isEmpty {
                Text("Nothing installed yet.").foregroundStyle(.secondary)
            }
            ForEach(model.apps, id: \.package) { app in
                HStack(spacing: 12) {
                    Image(systemName: "app.fill").font(.system(size: 26)).foregroundStyle(companionAccent.opacity(0.8))
                    VStack(alignment: .leading, spacing: 2) {
                        Text(app.name)
                        Text(app.canStart ? "Version \(app.version.isEmpty ? "unknown" : app.version) · \(app.engine)" : "Halliday can't start this kind of app yet")
                            .font(.callout).foregroundStyle(app.canStart ? Color.secondary : Color.orange)
                        if !app.alias.isEmpty, LogPrivacy.pseudonyms {
                            Text("\(app.alias) in logs").font(.callout).foregroundStyle(.secondary)
                        }
                        if app.dataFiles > 0 {
                            Text("Data \(ByteCountFormatter.string(fromByteCount: app.dataBytes, countStyle: .file))").font(.callout).foregroundStyle(.secondary)
                        } else if app.needsData {
                            Text("Needs its data file (.obb): drop it on this window").font(.callout).foregroundStyle(Color.orange)
                        }
                    }
                    Spacer()
                    Toggle("Internet", isOn: Binding(get: { app.online }, set: { on in
                        app.setNetwork(on)
                        model.rescan()
                    }))
                    .toggleStyle(.switch)
                    .help("Its own sign-in and downloads, as on a headset. Off, it plays offline. Meta's own services stay out of reach either way: there is no Meta account here.")
                    if app.canStart, model.status.onHeadset { Button("Play") { model.onPlay?(app) } }
                    Button("Settings…") { editing = app }
                    Button("Show files") { NSWorkspace.shared.open(app.folder) }
                    Button("Remove", role: .destructive) { removing = app }
                }
                if app != model.apps.last { Divider() }
            }
        }
        .confirmationDialog("Remove \(removing?.name ?? "this app")?", isPresented: Binding(get: { removing != nil }, set: { if !$0 { removing = nil } })) {
            Button("Remove", role: .destructive) {
                if let app = removing { model.onRemove?(app) }
                removing = nil
            }
        } message: {
            Text("The app and what it saved in Halliday are deleted.")
        }
        Text("Windows VR games are listed in Games.").font(.callout).foregroundStyle(.secondary)
            .sheet(item: Binding(get: { editing.map(EditedApp.init) }, set: { if $0 == nil { editing = nil } })) { edited in
                AppSettingsSheet(app: edited.app) { editing = nil }
            }
    }
}

private struct BrowserPane: View {
    @ObservedObject var model: CompanionModel
    var body: some View {
        CompanionCard(title: "Pages") {
            Toggle("Pages see an Apple Vision Pro (VR sites offer their VR features)", isOn: model.setting(\.visionIdentity))
            VStack(alignment: .leading, spacing: 4) {
                Text("Home page")
                TextField("Halliday's start page", text: model.setting(\.homePage)).textFieldStyle(.roundedBorder)
            }
        }
        CompanionCard(title: "Pages in VR") {
            Picker("Picture size for each eye", selection: model.setting(\.vrPageEye)) {
                ForEach(Settings.vrPageSizes, id: \.self) { Text("\($0) pixels").tag($0) }
            }
            Text("Larger is sharper and costs the page more: lower it if a VR page stutters.").font(.callout).foregroundStyle(.secondary)
        }
    }
}

/// The controllers and their optional Bluetooth adapter, in one place: what is connected and
/// through which radio, whether Halliday recognizes the adapter plugged in, how to pair with
/// it and how to go back. The wording is `SenseAdapterGuide`'s (tested).
private struct ControllersPane: View {
    @ObservedObject var model: CompanionModel
    var body: some View {
        let adapter = model.status.adapter
        CompanionCard(title: "Controllers") {
            ForEach(model.status.controllerStates, id: \.name) { c in
                HStack(alignment: .firstTextBaseline, spacing: 12) {
                    Image(systemName: "gamecontroller").frame(width: 22).foregroundStyle(c.connected ? companionAccent : Color.secondary)
                    VStack(alignment: .leading, spacing: 2) {
                        Text("\(c.name) controller")
                        if let line = c.linkLine { Text(line).font(.callout).foregroundStyle(.secondary).monospacedDigit() }
                    }
                    Spacer()
                    Text(c.value).foregroundStyle(.secondary).monospacedDigit()
                }
            }
            if !model.status.controllerStates.contains(where: \.connected) {
                Text("Press PS on a controller to wake it. One never used with this Mac has to be paired first, below.")
                    .font(.callout).foregroundStyle(.secondary)
            }
            Divider()
            Text("Hold PS to recenter. In a game, tap PS to open or close Halliday; “Calibrate pointer” is in the game panel.")
                .font(.callout).foregroundStyle(.secondary)
            Button { model.onRecenter?() } label: { Label("Recenter", systemImage: "scope") }
        }
        CompanionCard(title: "Bluetooth adapter · optional") {
            Text(SenseAdapterGuide.whatItIs).font(.callout).foregroundStyle(.secondary)
            Divider()
            FactRow(symbol: "dot.radiowaves.left.and.right", title: "Status", value: adapter.value, good: adapter.good)
            FactRow(symbol: "cable.connector", title: "Plugged in", value: adapter.model, good: adapter.recognized)
            FactRow(symbol: adapter.recognized == false ? "xmark.circle" : "checkmark.circle", title: "Recognized by Halliday",
                    value: adapter.recognized.map { $0 ? "Yes" : "No" } ?? "Nothing to recognize", good: adapter.recognized)
            if let advice = adapter.advice {
                Text(advice).font(.callout).foregroundStyle(adapter.good == false ? Color.orange : Color.secondary)
            }
            if adapter.state != .ready {
                HStack(spacing: 10) {
                    Button { model.onAdapterLook?() } label: { Label("Look again", systemImage: "arrow.clockwise") }
                    Text(SenseAdapterGuide.looksByItself).font(.caption).foregroundStyle(.secondary)
                }
            }
            Divider()
            Label(SenseAdapterGuide.whatToBuy, systemImage: "cart").font(.callout).foregroundStyle(.secondary)
        }
        CompanionCard(title: "Pair a controller with the adapter") {
            VStack(alignment: .leading, spacing: 6) {
                ForEach(Array(SenseAdapterGuide.pairingSteps.enumerated()), id: \.offset) { i, step in
                    HStack(alignment: .firstTextBaseline, spacing: 8) {
                        Text("\(i + 1).").foregroundStyle(companionAccent).monospacedDigit().frame(width: 18, alignment: .trailing)
                        Text(step)
                    }
                }
            }
            .font(.callout).foregroundStyle(.secondary)
            if adapter.pairing {
                HStack(spacing: 10) {
                    ProgressView().controlSize(.small)
                    Text("Looking for a controller in pairing mode…")
                    Spacer()
                    Button { model.onAdapterPairing?(false) } label: { Label("Stop looking", systemImage: "xmark") }
                }
            } else {
                Button { model.onAdapterPairing?(true) } label: { Label("Pair a controller", systemImage: "plus") }
                    .disabled(!adapter.canPair)
                if !adapter.canPair {
                    Text("Available once the adapter is plugged in and ready.").font(.caption).foregroundStyle(.secondary)
                }
            }
            Divider()
            ForEach([("Left", adapter.pairedLeft, 0), ("Right", adapter.pairedRight, 1)], id: \.2) { name, paired, hand in
                HStack(spacing: 12) {
                    Image(systemName: paired ? "link" : "link.badge.plus").frame(width: 22).foregroundStyle(paired ? companionAccent : Color.secondary)
                    Text("\(name) controller")
                    Spacer()
                    Text(paired ? "Paired with the adapter" : "Not paired with the adapter").foregroundStyle(.secondary)
                    if paired { Button("Forget") { model.onAdapterForget?(hand) } }
                }
            }
            Text(SenseAdapterGuide.backToTheMac).font(.callout).foregroundStyle(.secondary)
        }
        CompanionCard(title: "Without the adapter") {
            Text("Pair each controller with the Mac itself: in System Settings → Bluetooth, hold Create and PS (left) or Options and PS (right) until its light blinks fast, then choose it in the list. Everything in Halliday works this way too.")
                .font(.callout).foregroundStyle(.secondary)
            Button {
                if let url = URL(string: "x-apple.systempreferences:com.apple.BluetoothSettings") { NSWorkspace.shared.open(url) }
            } label: { Label("Open Bluetooth settings", systemImage: "gearshape") }
        }
    }
}

private struct TrackingPane: View {
    @ObservedObject var model: CompanionModel
    var body: some View {
        CompanionCard(title: "PS VR2 tracking") {
            Toggle("LED sync feedback", isOn: model.setting(\.senseLEDFeedback)).toggleStyle(.switch)
            Toggle("Controller motion compensation", isOn: model.setting(\.senseMotionCompensation)).toggleStyle(.switch)
            Text("Fills in a controller's motion between its Bluetooth reports and follows the cameras at once after a fast swing.")
                .font(.caption).foregroundStyle(.secondary)
        }
        let ms = model.status.predictionMs
        CompanionCard(title: "Prediction") {
            Stepper(value: Binding(get: { ms }, set: { model.onPrediction?($0) }), in: -10...20, step: 2) {
                HStack {
                    Text("Extra prediction")
                    Spacer()
                    Text(String(format: "%+d ms", ms)).foregroundStyle(.secondary).monospacedDigit()
                }
            }
            Text("How much further ahead than measured Halliday predicts the head. 0 is where things stay put best; change it while nodding quickly and watching a panel. It goes back to 0 when Halliday starts.")
                .font(.callout).foregroundStyle(.secondary)
        }
        Text("The controllers, their pairing and the optional Bluetooth adapter are in Controllers.")
            .font(.callout).foregroundStyle(.secondary)
    }
}

// MARK: - Second round: an app's own settings, Windows games, Mac windows, performance, controls

private struct EditedApp: Identifiable {
    let app: QuestApp
    var id: String { app.package }
}

/// An app's `settings.json`: what this one app needs that others don't (see `QuestApp.settings`).
private struct AppSettingsSheet: View {
    let app: QuestApp
    let done: () -> Void
    @State private var text = ""
    @State private var problem: String?
    private var file: URL { app.folder.appendingPathComponent("settings.json") }

    var body: some View {
        VStack(alignment: .leading, spacing: 14) {
            Text("Settings for \(app.name)").font(.title3.weight(.semibold))
            Text("Only what this app needs that others don't. \"network\": false keeps it off the internet (it is online otherwise, as on a headset); \"runner\" holds settings for the player itself, each a name and a value in quotes.")
                .font(.callout).foregroundStyle(.secondary).fixedSize(horizontal: false, vertical: true)
            TextEditor(text: $text)
                .font(.system(.body, design: .monospaced))
                .frame(minHeight: 200)
                .overlay(RoundedRectangle(cornerRadius: 8).strokeBorder(Color.white.opacity(0.12)))
            if let problem { Text(problem).font(.callout).foregroundStyle(.orange) }
            HStack {
                Button("Start over") { text = "{\n  \"runner\": {}\n}\n"; problem = nil }
                Spacer()
                Button("Cancel", role: .cancel) { done() }
                Button("Save") { save() }.keyboardShortcut(.defaultAction)
            }
        }
        .padding(22)
        .frame(width: 520)
        .onAppear { text = (try? String(contentsOf: file, encoding: .utf8)) ?? "{\n  \"runner\": {}\n}\n" }
    }

    private func save() {
        guard let data = text.data(using: .utf8), let object = try? JSONSerialization.jsonObject(with: data), let d = object as? [String: Any] else {
            problem = "This isn't valid: it has to be one { … } with names in quotes."
            return
        }
        if let runner = d["runner"], !(runner is [String: String]) {
            problem = "\"runner\" has to hold names and values that are both in quotes."
            return
        }
        if let network = d["network"], !(network is Bool) {
            problem = "\"network\" has to be true or false."
            return
        }
        do {
            try text.write(to: file, atomically: true, encoding: .utf8)
            done()
        } catch {
            problem = "Couldn't save: \(error.localizedDescription)"
        }
    }
}

private struct GamesPane: View {
    @ObservedObject var model: CompanionModel
    var body: some View {
        CompanionCard(title: "Windows VR") {
            HStack(spacing: 14) {
                Image(systemName: "desktopcomputer").font(.system(size: 26)).foregroundStyle(companionAccent)
                VStack(alignment: .leading, spacing: 3) {
                    Text("GameHub and CrossOver").font(.headline)
                    Text("Set up once per bottle, then launch games from Steam or CrossOver as usual. Undo restores the bottle's previous VR settings.")
                        .font(.callout).foregroundStyle(.secondary)
                }
                Spacer()
                if model.hasGameHub { Button("Open GameHub") { model.onOpenGameHub?() }.controlSize(.large) }
            }
            if !model.crossOverInstallations.isEmpty {
                Picker("CrossOver version", selection: Binding(get: { model.selectedCrossOverPath }, set: { model.onChooseCrossOver?($0) })) {
                    ForEach(model.crossOverInstallations, id: \.id) { installation in
                        Text(installation.name).tag(installation.applicationURL.path)
                    }
                }
                HStack {
                    Button("Open CrossOver") { model.onOpenCrossOver?() }
                    Button("Add Windows game…") { model.onImportWindowsGame?() }
                    Spacer()
                    Text("Use the version that normally opens this bottle.").font(.caption).foregroundStyle(.secondary)
                }
                Toggle("Windows OpenXR (experimental)", isOn: Binding(get: { model.windowsOpenXRPreview }, set: { model.onWindowsOpenXRPreview?($0) }))
                Picker("OpenXR runtime", selection: Binding(get: { model.windowsOpenXRBackend }, set: { model.onWindowsOpenXRBackend?($0) })) {
                    ForEach(WindowsOpenXRSupport.Backend.allCases) { backend in
                        Text(backend.title).tag(backend)
                    }
                }.disabled(!model.windowsOpenXRPreview)
                Text("Automatic headset selects Halliday for PS VR2 and preserves the bottle's original runtime as an optional alternative. The choice stays fixed while a game runs.")
                    .font(.caption).foregroundStyle(.secondary)
            }
        }
        CompanionCard(title: "Native OpenXR") {
            Text(NativeOpenXRSupport.bundledFolder(for: .halliday) == nil
                ? "The native runtime is not included in this build."
                : "The source-built native OpenXR runtime is included for compatible Metal and Vulkan clients.")
                .font(.caption).foregroundStyle(.secondary)
        }
        CompanionCard(title: model.games.isEmpty ? "Games" : "Games · \(model.games.count)") {
            HStack {
                Text("Installed games").font(.headline)
                Spacer()
                Button("Refresh") { model.onRefreshGames?() }
            }
            if model.games.isEmpty {
                Text("No VR games found. Refresh after installing a game, or add its executable manually.").foregroundStyle(.secondary)
            }
            ForEach(model.games) { game in
                HStack(spacing: 12) {
                    Image(systemName: "gamecontroller.fill").font(.system(size: 20)).foregroundStyle(companionAccent.opacity(0.8)).frame(width: 28)
                    VStack(alignment: .leading, spacing: 2) {
                        Text(game.name)
                        Text(game.source).font(.caption).foregroundStyle(.secondary)
                        Text(game.status).font(.callout).foregroundStyle(.secondary)
                    }
                    Spacer()
                    if game.canPlay { Button("Play") { model.onPlayGame?(game.id) } }
                    if let setUp = game.setUp {
                        Button(setUp ? "Undo set-up" : "Set up for Halliday") { model.onGame?(game.id, !setUp) }
                    }
                }
                if game != model.games.last { Divider() }
            }
        }
    }
}

private struct MacWindowsPane: View {
    @ObservedObject var model: CompanionModel
    var body: some View {
        CompanionCard(title: "Windows") {
            HStack {
                Text("Bring a window of the Mac into VR, or send it back to where it was.").font(.callout).foregroundStyle(.secondary)
                Spacer()
                if model.windowsLoading { ProgressView().controlSize(.small) }
                Button("Refresh") { model.refreshWindows() }
            }
            if model.macWindows.isEmpty, !model.windowsLoading {
                Text("No windows found. Halliday needs the Screen Recording permission to list them.").foregroundStyle(.secondary)
            }
            ForEach(model.macWindows) { w in
                HStack(spacing: 12) {
                    Image(systemName: w.inVR ? "visionpro" : "macwindow").foregroundStyle(w.inVR ? companionAccent : Color.secondary).frame(width: 24)
                    VStack(alignment: .leading, spacing: 2) {
                        Text(w.title.isEmpty ? w.app : w.title).lineLimit(1)
                        Text(w.hint.map { "\(w.app) · \($0)" } ?? w.app).font(.callout).foregroundStyle(.secondary)
                    }
                    Spacer()
                    Button(w.inVR ? "Send back" : "Bring into VR") { model.move(w) }
                }
                if w != model.macWindows.last { Divider() }
            }
        }
        .onAppear { model.refreshWindows() }
        Text("A window that keeps changing (a video, a busy terminal) costs the headset frames: see Performance.").font(.callout).foregroundStyle(.secondary)
    }
}

private struct PerformancePane: View {
    @ObservedObject var model: CompanionModel
    var body: some View {
        let f = model.frame
        let hz = Double(max(model.status.displayHz, 1))
        let budget = model.status.displayHz > 0 ? 1000 / hz : 8.33
        CompanionCard(title: "A frame") {
            if f.gpuMs <= 0 {
                Text("Nothing measured yet: the figures arrive every few seconds while Halliday draws.").foregroundStyle(.secondary)
            } else {
                FactRow(symbol: "speedometer", title: "Frames shown", value: String(format: "%.0f a second", f.framesPerSecond),
                        good: model.status.displayHz == 0 || f.framesPerSecond > hz * 0.93)
                FactRow(symbol: "cpu", title: "GPU time a frame", value: String(format: "%.1f ms (worst %.1f) of %.1f", f.gpuMs, f.gpuWorstMs, budget),
                        good: f.gpuMs < budget * 0.9)
                FrameChart(values: model.frameHistory, budget: budget).frame(height: 90)
                Text("The line is the time the display allows a frame. Above it, every other frame is shown twice and edges double as the head moves.")
                    .font(.callout).foregroundStyle(.secondary)
            }
        }
        CompanionCard(title: "What it is made of") {
            FactRow(symbol: "square.stack.3d.up", title: "Panels and windows drawn", value: "\(f.layers)")
            FactRow(symbol: "macwindow.on.rectangle", title: "Window pictures copied",
                    value: f.captures == 0 ? "None" : String(format: "%.0f a second · %.0f megapixels a second", Double(f.captures) / max(f.seconds, 1), f.captureMegapixels / max(f.seconds, 1)),
                    good: f.captures == 0 ? nil : f.captureMegapixels / max(f.seconds, 1) < 600)
            FactRow(symbol: "sparkles", title: "Also on", value: f.parts.isEmpty ? "Nothing" : f.parts.joined(separator: ", "))
        }
    }
}

/// The last minutes' GPU time a frame as bars, against the display's budget.
private struct FrameChart: View {
    let values: [Double]
    let budget: Double
    var body: some View {
        GeometryReader { geo in
            let top = max(budget * 2, (values.max() ?? 0) * 1.1)
            let barWidth = geo.size.width / 60
            ZStack(alignment: .bottomLeading) {
                HStack(alignment: .bottom, spacing: 0) {
                    ForEach(Array(values.enumerated()), id: \.offset) { _, v in
                        Rectangle().fill(v > budget ? Color.orange : companionAccent)
                            .frame(width: max(barWidth - 1.5, 1), height: max(2, geo.size.height * v / top))
                            .padding(.trailing, 1.5)
                    }
                }
                Rectangle().fill(Color.white.opacity(0.45)).frame(height: 1)
                    .offset(y: -geo.size.height * budget / top)
            }
            .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .bottomLeading)
        }
    }
}

private struct ControlsPane: View {
    var body: some View {
        CompanionCard(title: "\(Headsets.current.shortName) and its controllers") {
            // A drawing with its legend beside it (under it in a narrow window), the headset's
            // then the controllers'. The legends are rows in a stack that takes the width
            // left: in a grid beside the drawings their wrapped lines were not counted, and
            // they ran out of the card.
            drawing(legend: [("A", "Cameras", "track the head and see the controllers; the bottom pair is passthrough"),
                             ("B", "Lens dial, on top", "the distance between the lenses"),
                             ("C", "Fn, underneath", "tap: passthrough · hold: recenter"),
                             ("D", "Power, underneath", "on and off"),
                             ("E", "Cable", "to Sony's PC adapter")]) {
                HeadsetSchematic().frame(width: 290, height: 164)
            }
            Divider().opacity(0.5)
            drawing(legend: [("1", "Trigger", "click; hold to drag"), ("2", "Grip (L1 · R1)", "secondary click"), ("3", "Stick", "scroll"),
                             ("4", "PS", "hold: recenter · in a game, tap: Halliday's menu"),
                             ("5", "Square · Cross", "a video's bar, hide or show · in a game: X / A"),
                             ("6", "Triangle · Circle", "in a game: Y / B"), ("7", "Create · Options", "in a game: its system button")]) {
                HStack(spacing: 0) {
                    SenseSchematic(mirrored: true).frame(width: 145, height: 164)
                    SenseSchematic().frame(width: 145, height: 164)
                }
            }
            Text("Drawn for orientation, not to scale.").font(.caption).foregroundStyle(.secondary)
        }
        ForEach(ControlsGuide.topics, id: \.id) { topic in
            CompanionCard(title: topic.name) {
                Text(topic.note).font(.callout).foregroundStyle(.secondary).fixedSize(horizontal: false, vertical: true)
                Grid(alignment: .leading, horizontalSpacing: 16, verticalSpacing: 10) {
                    ForEach(topic.entries, id: \.input) { entry in
                        GridRow {
                            Text(entry.input).font(.callout.weight(.semibold))
                                .padding(.horizontal, 10).padding(.vertical, 4)
                                .background(Color.white.opacity(0.09), in: RoundedRectangle(cornerRadius: 7))
                            Text(entry.does).fixedSize(horizontal: false, vertical: true)
                        }
                    }
                }
            }
        }
        Text("The same list is in the headset: Apps, then Controls, or the / key.").font(.callout).foregroundStyle(.secondary)
    }

    /// Side by side while the legend keeps a readable width, else the legend under the drawing.
    private func drawing<D: View>(legend rows: [(String, String, String)], @ViewBuilder _ picture: () -> D) -> some View {
        let picture = picture()
        return ViewThatFits(in: .horizontal) {
            HStack(alignment: .center, spacing: 22) {
                picture
                legend(rows).frame(minWidth: 250, idealWidth: 250, maxWidth: .infinity, alignment: .leading)
            }
            VStack(alignment: .center, spacing: 14) {
                picture
                legend(rows)
            }
        }
    }

    private func legend(_ rows: [(String, String, String)]) -> some View {
        VStack(alignment: .leading, spacing: 7) {
            ForEach(rows, id: \.0) { r in
                HStack(alignment: .firstTextBaseline, spacing: 8) {
                    Text(r.0).font(.system(size: 11, weight: .bold)).foregroundStyle(Color(red: 0.05, green: 0.08, blue: 0.14))
                        .frame(width: 20, height: 20).background(companionAccent, in: Circle())
                    (Text(r.1).bold() + Text(": " + r.2)).font(.callout)
                        .fixedSize(horizontal: false, vertical: true)
                        .frame(maxWidth: .infinity, alignment: .leading)
                }
            }
        }
        .frame(maxWidth: .infinity, alignment: .leading)
    }
}

/// A release's notes, written in Markdown for the update feed (`make appcast NOTES=FILE`): headings
/// in bold, list items with a bullet, the rest of each line as inline Markdown (bold, italics,
/// code, links). Enough for release notes; nothing in them is fetched (a link only opens when
/// clicked, in the browser).
struct ReleaseNotesView: View {
    let markdown: String

    private enum Line { case heading(String), item(String), text(String), gap }

    private var lines: [Line] {
        var out: [Line] = []
        for raw in markdown.components(separatedBy: .newlines) {
            let line = raw.trimmingCharacters(in: .whitespaces)
            if line.isEmpty {
                if case .gap? = out.last {} else if !out.isEmpty { out.append(.gap) }
            } else if line.hasPrefix("#") {
                out.append(.heading(String(line.drop(while: { $0 == "#" })).trimmingCharacters(in: .whitespaces)))
            } else if line.hasPrefix("- ") || line.hasPrefix("* ") {
                out.append(.item(String(line.dropFirst(2))))
            } else {
                out.append(.text(line))
            }
        }
        return out
    }

    private func inline(_ text: String) -> Text {
        let options = AttributedString.MarkdownParsingOptions(interpretedSyntax: .inlineOnlyPreservingWhitespace)
        return Text((try? AttributedString(markdown: text, options: options)) ?? AttributedString(text))
    }

    var body: some View {
        VStack(alignment: .leading, spacing: 4) {
            ForEach(Array(lines.enumerated()), id: \.offset) { _, line in
                switch line {
                case .heading(let text): inline(text).font(.headline).padding(.top, 2)
                case .item(let text):
                    HStack(alignment: .firstTextBaseline, spacing: 6) { Text("•"); inline(text) }
                case .text(let text): inline(text)
                case .gap: Spacer().frame(height: 4)
                }
            }
        }
        .frame(maxWidth: .infinity, alignment: .leading)
        .fixedSize(horizontal: false, vertical: true)
        .textSelection(.enabled)
    }
}
