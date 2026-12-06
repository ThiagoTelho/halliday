import CoreGraphics

/// Controller rays and desktop input have independent ownership. A real VR
/// menu can be operated without activating its Mac app or capturing the mouse.
struct ControllerPointerPolicy {
    enum ClickSource { case desktopMouse, sense }
    enum CaptureIntent { case automatic, explicitDesktopMouse }

    let physicalHeadset: Bool
    let realControllersAvailable: Bool
    let gamePresenting: Bool

    var allowsAutomaticReclaim: Bool {
        !gamePresenting && (!physicalHeadset || !realControllersAvailable)
    }

    /// Includes Halliday's dashboard over a running game. Its panels consume
    /// the controller ray locally; they are never a Mac mouse interaction.
    var allowsNativeControllerEvents: Bool { !gamePresenting }

    func allowsCapture(_ intent: CaptureIntent) -> Bool {
        !gamePresenting && (intent == .explicitDesktopMouse || allowsAutomaticReclaim)
    }

    func capturesMouse(for source: ClickSource) -> Bool { !gamePresenting && source == .desktopMouse }

    /// AppKit may deliver activation after the explicit preview click. That
    /// one pending request survives the callback without permitting later
    /// automatic controller/game focus reclamation.
    func activationCapture(explicitPending: Bool) -> CaptureIntent? {
        if explicitPending && !gamePresenting { return .explicitDesktopMouse }
        return allowsAutomaticReclaim ? .automatic : nil
    }

    static func shouldParkCursor(locked: Bool, macWindowInteraction: Bool, inUnavailableDisplay: Bool,
                                 gamePresenting: Bool = false) -> Bool {
        !gamePresenting && !locked && !macWindowInteraction && inUnavailableDisplay
    }
}

/// The hand that started a left-button gesture owns it through release.
struct SenseTriggerCapture<Hand: Equatable> {
    private(set) var hand: Hand?

    var allowsMouseRelease: Bool { hand == nil }

    mutating func begin(_ hand: Hand) -> Bool {
        guard self.hand == nil else { return false }
        self.hand = hand
        return true
    }

    mutating func end(_ hand: Hand) -> Bool {
        guard self.hand == hand else { return false }
        self.hand = nil
        return true
    }
}

/// The matching Quartz events of one synthetic press, with movement measured
/// in desktop points from the last event in this gesture.
struct ControllerMouseGesture {
    let number: Int64
    private(set) var point: CGPoint

    init(number: Int64, point: CGPoint) {
        self.number = number
        self.point = point
    }

    func event(_ type: CGEventType, at location: CGPoint? = nil) -> CGEvent? {
        let button: CGMouseButton = type == .rightMouseDown || type == .rightMouseUp ? .right : .left
        let event = CGEvent(mouseEventSource: nil, mouseType: type,
                            mouseCursorPosition: location ?? point, mouseButton: button)
        event?.setIntegerValueField(.mouseEventNumber, value: number)
        event?.setIntegerValueField(.mouseEventClickState, value: 1)
        return event
    }

    mutating func drag(to location: CGPoint) -> CGEvent? {
        let dx = Int64((location.x - point.x).rounded())
        let dy = Int64((location.y - point.y).rounded())
        guard dx != 0 || dy != 0, let event = event(.leftMouseDragged, at: location) else { return nil }
        event.setIntegerValueField(.mouseEventDeltaX, value: dx)
        event.setIntegerValueField(.mouseEventDeltaY, value: dy)
        point = location
        return event
    }
}

/// Lifetime of synthetic desktop events, separate from VR panel button state.
/// A delayed press from a previous ownership epoch must never arrive in a game
/// or a newly focused app. Only buttons whose downs were posted need cleanup.
struct NativeMouseEventSequence {
    enum Button: CaseIterable, Hashable { case left, right }
    private(set) var generation: UInt64 = 0
    private(set) var active = false
    private var down: Set<Button> = []

    mutating func begin() {
        guard !active else { return }
        generation &+= 1
        active = true
        down.removeAll()
    }

    func accepts(_ token: UInt64) -> Bool { active && token == generation }

    mutating func posted(_ button: Button, isDown: Bool) {
        if isDown { down.insert(button) } else { down.remove(button) }
    }

    mutating func end() -> [Button] {
        let releases = Button.allCases.filter { down.contains($0) }
        active = false
        generation &+= 1
        down.removeAll()
        return releases
    }
}
