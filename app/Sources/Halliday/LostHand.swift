import simd

/// Where a hand is while the cameras don't see it: the best guess, not a fixed spot in front
/// of the body (a hand reaching behind the back was drawn in front of the chest).
///
/// The controller still says how it is turned, and a hand out of sight mostly turns about the
/// elbow: so the hand is carried from where the cameras last saw it around a point a forearm
/// behind the controller, by how far the controller has turned since, and along with the head
/// as the body moves. Measured on captures of play, hiding the cameras' fixes for 0.6 to 4 s
/// from hands still in view: 18 to 20 cm from where the hand really was (median; 40 at the
/// 90th percentile), against 30 to 38 held where it was last seen and 46 for the fixed spot
/// in front; at the first fix after real losses, 8 to 22 against 23 to 32 for the fixed spot.
/// Anchored at the newest fix: anchored where the filter's own carrying ends, 0.6 s later,
/// it was no better than holding still. No lever between 25 and 36 cm was much better than
/// another; no captured loss had the hand behind the back for long, which is still unmeasured.
///
/// Pure: the app gives it each frame what it knows (`AppDelegate.updateSense`).
struct LostHandGuess {
    /// From the controller to the point it turns about, in the frame a game is given the
    /// controller in (it points along -z): 30 cm behind it, towards the elbow.
    static let lever = SIMD3<Float>(0, 0, 0.30)
    /// The fused place is trusted whole this long after a fix (`PlaceTuning::coast`: the
    /// accelerometer carries it), then gives way to the guess until it ends (`unseen`).
    static let blendFromNs: Int64 = 250_000_000
    static let blendToNs: Int64 = 600_000_000
    /// No hand is farther from the eyes than an arm and a shoulder.
    static let reach: Float = 0.95
    /// A hand found again glides from the guess to where it is, over about this long. (0.05
    /// at first: worn, a hand coming back made a small jump at the edge of view. In two
    /// sessions' captures the guess was 15 to 27 cm (median; 3 to 58) from the first fix
    /// after a loss, as the benchmark says of it, and the first frames after moved 8 to 13 cm
    /// each. Carrying the hand on along the speed it left with was tried on those captures and
    /// was worse, 22 to 38 cm where this gives 16: a hand that leaves fast soon turns back.)
    static let glide: Float = 0.08

    struct Anchor: Equatable {
        var fixNs: Int64
        var place: SIMD3<Float>
        var aim: simd_quatf
        var head: SIMD3<Float>

        static func == (a: Anchor, b: Anchor) -> Bool {
            a.fixNs == b.fixNs && a.place == b.place && a.aim.vector == b.aim.vector && a.head == b.head
        }
    }

    struct Place: Equatable {
        var position: SIMD3<Float>
        /// False once the place is the guess alone.
        var seen: Bool
    }

    private(set) var anchor: Anchor?
    private var offset = SIMD3<Float>.zero
    private var last: (position: SIMD3<Float>, ns: Int64, guessed: Bool)?

    /// The hand's place for the moment `atNs`. `tracked`: the fused place for that moment,
    /// nil once the cameras' last fix is too old; `fixNs`: that fix's exposure; `aim`: the
    /// controller's orientation in the room at that moment; `head`: the head's position.
    /// Nil until the cameras have seen the hand once.
    mutating func place(tracked: SIMD3<Float>?, fixNs: Int64?, atNs: Int64, aim: simd_quatf,
                        head: SIMD3<Float>) -> Place? {
        if let tracked, let fixNs, anchor?.fixNs != fixNs, atNs - fixNs < Self.blendFromNs {
            anchor = Anchor(fixNs: fixNs, place: tracked, aim: aim, head: head)
        }
        guard let anchor else {
            last = nil
            return tracked.map { Place(position: $0, seen: true) }
        }
        let guess = Self.guess(from: anchor, aim: aim, head: head)
        let age = atNs - anchor.fixNs
        var position = guess
        var guessed = true
        if let tracked {
            let u = Float(max(0, min(1, Double(age - Self.blendFromNs) / Double(Self.blendToNs - Self.blendFromNs))))
            let weight = u * u * (3 - 2 * u)
            position = tracked + (guess - tracked) * weight
            guessed = false
        }
        // Found again after a guess: glided from where the guess had it, not jumped.
        if let last {
            if last.guessed, !guessed, simd_distance(last.position, position) < 1.5 {
                offset = last.position - position
            }
            let dt = Float(max(0, min(100_000_000, atNs - last.ns))) * 1e-9
            offset *= exp(-dt / Self.glide)
            if simd_length(offset) < 0.001 || guessed { offset = .zero }
        }
        last = (position, atNs, guessed)
        return Place(position: position + offset, seen: !guessed)
    }

    /// The cameras' geometry changed, or the controller left: nothing is known of the hand.
    mutating func forget() {
        anchor = nil
        last = nil
        offset = .zero
    }

    /// The hand carried from its anchor: turned about the elbow with the controller, moved
    /// with the head, and kept within reach.
    static func guess(from anchor: Anchor, aim: simd_quatf, head: SIMD3<Float>) -> SIMD3<Float> {
        let place = anchor.place + anchor.aim.act(lever) - aim.act(lever) + (head - anchor.head)
        let fromHead = place - head
        let distance = simd_length(fromHead)
        return distance > reach ? head + fromHead * (reach / distance) : place
    }
}
