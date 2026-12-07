@main struct ControllerPointerPolicyTests {
    static func main() {
        for physical in [false, true] {
            for controllers in [false, true] {
                for game in [false, true] {
                    let policy = ControllerPointerPolicy(physicalHeadset: physical,
                        realControllersAvailable: controllers, gamePresenting: game)
                    precondition(!policy.capturesMouse(for: .sense))
                    precondition(policy.capturesMouse(for: .desktopMouse) == !game)
                    precondition(policy.allowsCapture(.explicitDesktopMouse) == !game)
                    precondition(policy.allowsNativeControllerEvents == !game)
                    precondition(policy.activationCapture(explicitPending: true)
                        == (game ? nil : .explicitDesktopMouse))
                    let automatic = !game && (!physical || !controllers)
                    precondition(policy.allowsAutomaticReclaim == automatic)
                    precondition(policy.allowsCapture(.automatic) == automatic)
                    precondition(policy.activationCapture(explicitPending: false)
                        == (automatic ? .automatic : nil))
                }
            }
        }

        // Both gameplay and the local dashboard keep the producer presenting.
        // A late explicit preview capture cannot reacquire the OS mouse in either.
        for _ in ["gameplay", "paused dashboard"] {
            let context = ControllerPointerPolicy(physicalHeadset: true,
                realControllersAvailable: true, gamePresenting: true)
            precondition(!context.allowsNativeControllerEvents)
            precondition(context.activationCapture(explicitPending: true) == nil)
            precondition(!ControllerPointerPolicy.shouldParkCursor(locked: false,
                macWindowInteraction: false, inUnavailableDisplay: true, gamePresenting: true))
        }
        precondition(ControllerPointerPolicy.shouldParkCursor(locked: false,
            macWindowInteraction: false, inUnavailableDisplay: true))
        precondition(!ControllerPointerPolicy.shouldParkCursor(locked: true,
            macWindowInteraction: false, inUnavailableDisplay: true))
        precondition(!ControllerPointerPolicy.shouldParkCursor(locked: false,
            macWindowInteraction: true, inUnavailableDisplay: true))
        precondition(!ControllerPointerPolicy.shouldParkCursor(locked: false,
            macWindowInteraction: false, inUnavailableDisplay: false))

        // Issue #22: the headset's window lets clicks through, except while the Mac's mouse is
        // locked to Halliday. Let through then, the first click of a mouse or trackpad landed
        // on the desktop under the window and took the mouse out of VR.
        precondition(!ControllerPointerPolicy.windowPassesClicks(headsetWindow: true,
            macWindowInteraction: false, pointerLocked: true))
        precondition(ControllerPointerPolicy.windowPassesClicks(headsetWindow: true,
            macWindowInteraction: false, pointerLocked: false))
        // The preview window takes clicks (the first captures the mouse), locked or not.
        for locked in [false, true] {
            precondition(!ControllerPointerPolicy.windowPassesClicks(headsetWindow: false,
                macWindowInteraction: false, pointerLocked: locked))
            // While a Mac window is in use the tap's events go to the real windows.
            for headset in [false, true] {
                precondition(ControllerPointerPolicy.windowPassesClicks(headsetWindow: headset,
                    macWindowInteraction: true, pointerLocked: locked))
            }
        }
        // A presenting game never has the lock (`allowsCapture`), so its window keeps its focus.
        for physical in [false, true] {
            for controllers in [false, true] {
                let game = ControllerPointerPolicy(physicalHeadset: physical,
                    realControllersAvailable: controllers, gamePresenting: true)
                precondition(!game.allowsCapture(.automatic) && !game.allowsCapture(.explicitDesktopMouse))
            }
        }

        // A pending down canceled by entering the game must not create either
        // a late click or an unmatched cleanup up, even after returning Home.
        var queue = NativeMouseEventSequence()
        queue.begin()
        let pendingDown = queue.generation
        precondition(queue.accepts(pendingDown))
        precondition(queue.end().isEmpty)
        precondition(!queue.accepts(pendingDown))
        queue.begin()
        precondition(!queue.accepts(pendingDown))
        let next = queue.generation
        queue.posted(.left, isDown: true)
        queue.posted(.right, isDown: true)
        precondition(Set(queue.end()) == Set([.left, .right]))
        precondition(!queue.accepts(next))
        precondition(queue.end().isEmpty)

        // A delivered up balances its own down; the transition releases only
        // the other held button once. Starting an existing interaction is stable.
        queue.begin()
        let stable = queue.generation
        queue.begin()
        precondition(queue.generation == stable)
        queue.posted(.left, isDown: true)
        queue.posted(.right, isDown: true)
        queue.posted(.left, isDown: false)
        precondition(queue.end() == [.right])
        precondition(queue.end().isEmpty)
        // Worn session, 2026-12-07: on the headset with Sense controllers connected, a click
        // of the mouse on empty space after using the browser sent the cursor to the Mac's
        // desktop and no key reached Halliday again. Ended by the person's own mouse or
        // keyboard, a window's interaction gives both back to Halliday, as the mouse's own.
        let held = ControllerPointerPolicy(physicalHeadset: true, realControllersAvailable: true, gamePresenting: false)
        precondition(held.reclaim(after: .desktopInput) == .explicitDesktopMouse)
        precondition(held.allowsCapture(held.reclaim(after: .desktopInput)!))
        precondition(held.reclaim(after: .other) == nil, "nothing takes the mouse from held controllers unasked")
        let bare = ControllerPointerPolicy(physicalHeadset: true, realControllersAvailable: false, gamePresenting: false)
        precondition(bare.reclaim(after: .other) == .automatic)
        for physical in [false, true] { for controllers in [false, true] {
            let playing = ControllerPointerPolicy(physicalHeadset: physical, realControllersAvailable: controllers, gamePresenting: true)
            precondition(playing.reclaim(after: .desktopInput) == nil && playing.reclaim(after: .other) == nil)
        } }
        print("PASS: game/dashboard block OS capture, activation and cursor parking in all 8 contexts; pending native events cancel by epoch; only delivered downs receive one balanced cleanup release; Home/explicit desktop fallback remains available")
    }
}
