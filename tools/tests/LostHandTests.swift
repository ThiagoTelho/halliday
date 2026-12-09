import Foundation
import simd

// A hand the cameras lost is carried where it most likely went, not put at a fixed spot in
// front of the body: asked for on 2026-12-08, after a hand reaching behind the back was shown
// in front of the chest.
@MainActor @main struct LostHandTests {
    static var failures = 0
    static func check(_ ok: Bool, _ what: String) {
        if !ok { failures += 1; print("FAIL: \(what)") }
    }
    static func near(_ a: SIMD3<Float>, _ b: SIMD3<Float>, _ within: Float = 0.002) -> Bool { simd_distance(a, b) < within }

    static func main() {
        typealias G = LostHandGuess
        let level = simd_quatf(ix: 0, iy: 0, iz: 0, r: 1)
        let head = SIMD3<Float>(0, 1.6, 0)
        let seen = SIMD3<Float>(0.25, 1.2, -0.40)
        let ms: Int64 = 1_000_000

        // Never seen: nothing to go on, the caller keeps its own stand-in.
        var g = G()
        check(g.place(tracked: nil, fixNs: nil, atNs: 0, aim: level, head: head) == nil, "never seen: no guess")

        // Seen: the tracked place as it is.
        let first = g.place(tracked: seen, fixNs: 1000 * ms, atNs: 1090 * ms, aim: level, head: head)
        check(first == .init(position: seen, seen: true), "seen: the tracked place, untouched")

        // Lost, nothing moved: it stays where it was last seen (not in front of the body).
        let held = g.place(tracked: nil, fixNs: 1000 * ms, atNs: 3000 * ms, aim: level, head: head)
        check(held.map { near($0.position, seen) } == true && held?.seen == false, "lost and still: where it was last seen, marked a guess")

        // Lost, the controller turned 90° to point up: the hand rose about the elbow.
        let up = simd_quatf(angle: .pi / 2, axis: [1, 0, 0])
        let raised = g.place(tracked: nil, fixNs: 1000 * ms, atNs: 3100 * ms, aim: up, head: head)!.position
        check(near(raised, seen + SIMD3(0, 0.30, 0.30)), "turned to point up: up and back by the forearm")

        // Turned right round about the vertical (reaching behind): the hand is behind where it was.
        let back = simd_quatf(angle: .pi, axis: [0, 1, 0])
        let behind = G.guess(from: g.anchor!, aim: back, head: head)
        check(behind.z > seen.z + 0.5, "pointing backwards: the hand went back, not in front")

        // The body moved: the hand went with it.
        let walked = g.place(tracked: nil, fixNs: 1000 * ms, atNs: 3200 * ms, aim: level, head: head + SIMD3(0.5, 0, 0))!.position
        check(near(walked, seen + SIMD3(0.5, 0, 0)), "the head moved half a meter: so did the hand")

        // Never farther than an arm can be.
        let far = G.guess(from: .init(fixNs: 0, place: head + SIMD3(0, 0, -0.9), aim: level, head: head),
                          aim: back, head: head)
        check(simd_distance(far, head) <= G.reach + 0.001, "kept within reach of the body")

        // Between the filter's own carrying and its end, the place goes over to the guess
        // without a step.
        var b = G()
        _ = b.place(tracked: seen, fixNs: 0, atNs: 90 * ms, aim: level, head: head)
        let drifting = seen + SIMD3(0.10, 0, 0)
        let early = b.place(tracked: drifting, fixNs: 0, atNs: 250 * ms, aim: level, head: head)!
        check(near(early.position, drifting) && early.seen, "a quarter of a second after the fix: the fused place whole")
        let mid = b.place(tracked: drifting, fixNs: 0, atNs: 425 * ms, aim: level, head: head)!
        check(near(mid.position, seen + SIMD3(0.05, 0, 0)), "half way: half way")
        let late = b.place(tracked: drifting, fixNs: 0, atNs: 599 * ms, aim: level, head: head)!
        let after = b.place(tracked: nil, fixNs: 0, atNs: 608 * ms, aim: level, head: head)!
        check(simd_distance(late.position, after.position) < 0.002, "no step where the fused place ends")

        // An old place never becomes the anchor (the filter's coasting is not a sighting).
        var c = G()
        _ = c.place(tracked: seen, fixNs: 0, atNs: 90 * ms, aim: level, head: head)
        _ = c.place(tracked: drifting, fixNs: 0, atNs: 500 * ms, aim: up, head: head)
        check(c.anchor?.place == seen, "the anchor is the place at the fix, not a carried one")

        // Found again far from the guess: glided to, not jumped.
        var d = G()
        _ = d.place(tracked: seen, fixNs: 0, atNs: 90 * ms, aim: level, head: head)
        let guessed = d.place(tracked: nil, fixNs: 0, atNs: 2000 * ms, aim: level, head: head)!.position
        let found = seen + SIMD3(0.30, 0, 0)
        let back1 = d.place(tracked: found, fixNs: 2000 * ms, atNs: 2008 * ms, aim: level, head: head)!
        check(back1.seen && simd_distance(back1.position, guessed) < 0.06, "found again: starts near the guess")
        var back2 = back1
        for step in 1...60 {
            let at = (2008 + Int64(step) * 8) * ms
            back2 = d.place(tracked: found, fixNs: at - 90 * ms, atNs: at, aim: level, head: head)!
        }
        check(near(back2.position, found), "and is at the real place a moment later")

        // Forgotten (the cameras' geometry changed, a recenter): no guess from the old room.
        d.forget()
        check(d.place(tracked: nil, fixNs: nil, atNs: 5000 * ms, aim: level, head: head) == nil, "forgotten: no guess")

        // The app asks it for a game's hands and for the beam's start.
        let app = (try? String(contentsOfFile: CommandLine.arguments.dropFirst().first ?? "", encoding: .utf8)) ?? ""
        check(app.components(separatedBy: "handPlaceOrGuess(hand, atNs: predicted.targetHostNs").count == 3,
              "AppDelegate asks the guess for the game's hand and for the pointer's")
        check(!app.contains("position: seenPlace ?? guess,\n                        orientation") || app.contains("let placed = handPlaceOrGuess"),
              "the game's hand comes from the guess")

        if failures > 0 { print("\(failures) failed"); exit(1) }
        print("lost hand: ok")
    }
}
