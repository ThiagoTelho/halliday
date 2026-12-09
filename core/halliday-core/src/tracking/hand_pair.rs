//! Transactional two-controller association over one immutable exposure.
//! No change to Sense geometry, sensor orientation or the accepted game mount.

use super::super::stereo::{
    MODE4_SCALE, PSVR2_BOTTOM, PSVR2_BOTTOM_PLACE, PSVR2_TOP, PSVR2_TOP_FISHEYE,
};
use super::*;
use std::collections::BTreeSet;

type Claims = BTreeSet<(usize, usize)>; // exact (view, original source-spot index)

#[derive(Clone, Copy, Debug, Default)]
pub struct PairDiagnostics {
    pub exposures: u64,
    pub disjoint_fast_path: u64,
    pub conflicting_exposures: u64,
    pub ambiguous_exposures: u64,
    pub temporal_rejections: [u64; 2],
}

/// The part of the lean a fix finds that goes into the orientation the next exposures are
/// fitted from. A controller's own orientation leans away from the truth while it is swung
/// (nothing holds "up" then), by 5 to 10 degrees at the median and over 30 at worst in play;
/// the solver holds the lean it is given and may not go past [`MAX_TILT`], so it was fitting
/// from a wrong shape just when the hand moved most. Taken a part at a time, the lean left to
/// find stays a degree or so (8 at worst), and a hand in play was found 85 to 96 % of the time
/// instead of 81 to 92 (2026-12-08, three captures). What a fix reports is still the whole
/// correction to the controller's own orientation.
pub const LEAN_FEEDBACK: f64 = 0.3;
/// … from fixes of at least this many sightings (the lean is only solved with as many).
const LEAN_FEEDBACK_SIGHTINGS: usize = 8;

/// A turn as a lean (a rotation about a level axis: its x and z) after a heading (about up).
fn lean_and_heading(q: Quat) -> ([f32; 2], f32) {
    let q = q.normalized();
    let n = (q.w * q.w + q.y * q.y).sqrt();
    if n < 1e-6 {
        // Half a turn about a level axis: no heading to speak of.
        return (
            [std::f32::consts::PI * q.x, std::f32::consts::PI * q.z],
            0.0,
        );
    }
    let twist = Quat {
        w: q.w / n,
        x: 0.0,
        y: q.y / n,
        z: 0.0,
    };
    let mut swing = q * twist.conjugate();
    if swing.w < 0.0 {
        swing = Quat {
            w: -swing.w,
            x: -swing.x,
            y: -swing.y,
            z: -swing.z,
        };
    }
    let half = (swing.x * swing.x + swing.y * swing.y + swing.z * swing.z).sqrt();
    let scale = if half < 1e-6 {
        2.0
    } else {
        2.0 * half.atan2(swing.w) / half
    };
    let mut heading = 2.0 * twist.y.atan2(twist.w);
    if heading > std::f32::consts::PI {
        heading -= std::f32::consts::TAU;
    } else if heading < -std::f32::consts::PI {
        heading += std::f32::consts::TAU;
    }
    ([swing.x * scale, swing.z * scale], heading)
}

/// For measuring: why a controller got no fix at the newest exposure.
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub enum Why {
    #[default]
    Found,
    /// No report of the controller's orientation for this exposure.
    NoOrientation,
    /// No search ended with a fit at all; the points the bottom pair agreed on.
    NoCandidate { points: usize },
    /// The best fit was not good enough: LEDs, pixels left over, the heading's jump (degrees),
    /// the distance (meters).
    Refused {
        leds: usize,
        rms: f64,
        jump: f64,
        reach: f64,
    },
    /// A weak fit while the other controller's orientation was missing.
    WeakAlone,
    /// A fit waiting for a second exposure: a strong one is pending and this one is not.
    AwaitStrong,
    /// A fit waiting for a second exposure after a loss, a first sighting or a heading jump.
    AwaitAcquire { leds: usize, lost: u32, jump: f64 },
    /// A fit waiting for a second exposure because it is far from where the hand was going:
    /// how far (meters), after how long (seconds), with how many LEDs.
    AwaitJump { off: f64, dt: f64, leds: usize },
    /// Both controllers' fits wanted the same LEDs and neither was clearly the better.
    Ambiguous,
}

/// What [`PairedHandTracker::unheld`] found for one controller.
#[derive(Clone, Copy, Debug)]
pub struct Unheld {
    /// In the camera's frame, meters.
    pub position: V3,
    pub sightings: usize,
    /// Sightings in the left and the right picture.
    pub in_view: [usize; 2],
    pub rms: f64,
    /// Its heading against the one the tracker holds, radians.
    pub heading_off: f64,
    pub tilt: [f64; 2],
    pub strong: bool,
    /// Started from one camera's picture, not from points both agree on.
    pub alone: bool,
    /// Points the two pictures agreed on in this exposure.
    pub points: usize,
    /// Exposures since the tracker's last fix of this controller, and whether it ever had one.
    pub lost: u32,
    pub settled: bool,
    /// How far it is from the tracker's last fix, meters.
    pub moved: Option<f64>,
}

#[derive(Clone)]
struct Candidate {
    tracker: HandTracker,
    solution: Option<Solution>,
}

impl Candidate {
    fn claims(&self) -> Claims {
        self.solution
            .as_ref()
            .map(|s| s.sightings.iter().map(|v| (v.view, v.spot)).collect())
            .unwrap_or_default()
    }
    fn quality(&self) -> f64 {
        self.solution
            .as_ref()
            .map_or(0., |s| s.sightings.len() as f64 / (1. + s.rms * s.rms))
    }
}

#[derive(Clone, Copy)]
struct Accepted {
    time: u64,
    position: V3,
    velocity: V3,
}

#[derive(Clone, Copy)]
struct Pending {
    time: u64,
    counter: u64,
    position: V3,
    heading: f64,
    /// Separate provisional hypothesis, never the committed solver heading/pose.
    stereo_tilt: Option<[f64; 2]>,
}

/// One camera exposure cannot assign the same actual blob to both controllers.
/// Individual fits run on clones. Only a selected, temporally accepted result
/// can update last position, heading or tilt; a rejected fit never reaches the
/// controller's inertial position filter.
#[derive(Clone)]
pub struct PairedHandTracker {
    trackers: [HandTracker; 2],
    accepted: [Option<Accepted>; 2],
    pending: [Option<Pending>; 2],
    last_frame: Option<u64>,
    fisheyes: bool,
    /// Camera mode 4: all four cameras' whole fisheye pictures at half size.
    four_fisheyes: bool,
    alignment: V3,
    diagnostics: PairDiagnostics,
    /// The newest fix's sightings, per controller: view, LED, the spot's place in the picture.
    sightings: [Vec<(usize, usize, [f64; 2])>; 2],
    why: [Why; 2],
    /// The turn each controller's orientation is given before it is fitted: the lean the
    /// fixes so far found of it (see [`LEAN_FEEDBACK`]).
    taken: [Quat; 2],
    lean_feedback: f64,
}

impl Default for PairedHandTracker {
    fn default() -> Self {
        Self::new()
    }
}

impl PairedHandTracker {
    pub fn new() -> Self {
        let mut trackers = [HandTracker::new(Hand::Left), HandTracker::new(Hand::Right)];
        for tracker in &mut trackers {
            tracker.paired_confirmation = true;
        }
        Self {
            trackers,
            accepted: [None; 2],
            pending: [None; 2],
            last_frame: None,
            fisheyes: false,
            four_fisheyes: false,
            alignment: [0.; 3],
            diagnostics: PairDiagnostics::default(),
            sightings: Default::default(),
            why: [Why::Found; 2],
            taken: [Quat::IDENTITY; 2],
            lean_feedback: LEAN_FEEDBACK,
        }
    }
    fn configure(&mut self, fisheyes: bool, alignment: V3) {
        let (four, feedback) = (self.four_fisheyes, self.lean_feedback);
        *self = Self::new();
        self.four_fisheyes = four;
        self.lean_feedback = feedback;
        self.fisheyes = fisheyes;
        self.alignment = alignment;
        for tracker in &mut self.trackers {
            tracker.set_bottom_fisheyes(fisheyes);
            assert!(tracker.set_bottom_fisheye_alignment(alignment));
        }
    }
    pub fn set_bottom_fisheyes(&mut self, on: bool) {
        if self.fisheyes != on {
            self.configure(on, self.alignment);
        }
    }
    /// How much of the lean a fix finds is taken into the orientation the next exposures are
    /// fitted from (0 to 1; [`LEAN_FEEDBACK`] unless set, 0 for none). A change starts the
    /// tracking over.
    pub fn set_lean_feedback(&mut self, part: f64) {
        let part = part.clamp(0.0, 1.0);
        if self.lean_feedback != part {
            self.configure(self.fisheyes, self.alignment);
            self.lean_feedback = part;
        }
    }

    /// Camera mode 4, the headset's own mode for tracking controllers: the bottom pair's
    /// fisheyes and the two top cameras', each picture half the size of mode 0x10's. A change
    /// starts the tracking over.
    pub fn set_four_fisheyes(&mut self, on: bool) {
        if self.four_fisheyes != on {
            self.four_fisheyes = on;
            self.configure(on || self.fisheyes, self.alignment);
        }
    }

    fn top_cameras(&self) -> [Camera; 2] {
        if self.four_fisheyes {
            PSVR2_TOP_FISHEYE
        } else {
            PSVR2_TOP
        }
    }

    pub fn set_bottom_fisheye_alignment(&mut self, rotation: V3) -> bool {
        if !rotation.iter().all(|v| v.is_finite())
            || dot(rotation, rotation) > 5f64.to_radians().powi(2)
        {
            return false;
        }
        if self.alignment != rotation {
            self.configure(self.fisheyes, rotation);
        }
        true
    }
    pub fn diagnostics(&self) -> PairDiagnostics {
        self.diagnostics
    }

    /// The LEDs the newest fix of a controller was made from: the view (0 and 1 the bottom
    /// pair), the LED's number, and its spot's place in that picture. For fitting the cameras.
    pub fn sightings(&self, hand: usize) -> &[(usize, usize, [f64; 2])] {
        &self.sightings[hand]
    }

    /// For measuring: why each controller got no fix at the newest exposure.
    pub fn why(&self) -> [Why; 2] {
        self.why
    }

    /// For measuring, never for tracking: the best fit of each controller to one exposure's
    /// spots with nothing held back (every heading tried, from the pair's vote and from each
    /// camera alone, no memory of where the controller was), beside what the tracker holds.
    /// Tells a controller that could not be seen from one the tracker failed to take.
    pub fn unheld(&self, frame: &Frame) -> [Option<Unheld>; 2] {
        let head = frame.head.unwrap_or(Quat::IDENTITY);
        let world = PSVR2_BOTTOM.camera_from_world(head);
        let seen = Seen::new(
            &PSVR2_BOTTOM,
            &frame.left,
            &frame.right,
            &[],
            self.trackers[0].bottom.as_ref(),
        );
        std::array::from_fn(|hand| {
            let tracker = &self.trackers[hand];
            let imu = from_quat(frame.hands[hand]?);
            let mut best: Option<(Solution, bool)> = None;
            let mut take = |s: Option<Solution>, alone: bool| {
                if let Some(s) = s
                    && s.rms < MAX_RMS
                    && best.as_ref().is_none_or(|(b, _)| {
                        (s.sightings.len(), -s.rms) > (b.sightings.len(), -b.rms)
                    })
                {
                    best = Some((s, alone));
                }
            };
            for step in 0..60 {
                let heading = tracker.heading + f64::from(step) * 6f64.to_radians();
                take(
                    tracker.fit(
                        &seen,
                        &world,
                        &imu,
                        heading,
                        Search {
                            start: None,
                            radii: &RADII_SEARCH,
                            hold: 0.0,
                        },
                    ),
                    false,
                );
                let rotation = mul(&mul(&world, &turn_y(heading)), &imu);
                let shape = Shape::new(&tracker.leds, &rotation);
                for (camera, spots) in seen.cameras.iter().zip(&seen.spots) {
                    if let Some(start) = vote_alone(camera, spots, &shape) {
                        take(
                            tracker.fit(
                                &seen,
                                &world,
                                &imu,
                                heading,
                                Search {
                                    start: Some(start),
                                    radii: &RADII_SEARCH,
                                    hold: 0.0,
                                },
                            ),
                            true,
                        );
                    }
                }
            }
            let (s, alone) = best?;
            let turn = (s.heading - tracker.heading + std::f64::consts::PI)
                .rem_euclid(std::f64::consts::TAU)
                - std::f64::consts::PI;
            Some(Unheld {
                position: s.position,
                sightings: s.sightings.len(),
                in_view: [0, 1].map(|v| s.sightings.iter().filter(|x| x.view == v).count()),
                rms: s.rms,
                heading_off: turn,
                tilt: s.tilt,
                strong: s.strong_stereo(),
                alone,
                points: seen.points.len(),
                lost: tracker.lost,
                settled: tracker.settled,
                moved: tracker.last.map(|last| {
                    let d = sub(s.position, last);
                    dot(d, d).sqrt()
                }),
            })
        })
    }

    fn propose(&self, hand: usize, frame: &Frame, seen: &Seen, world: &M3) -> Candidate {
        let mut tracker = self.trackers[hand].clone();
        tracker.required_sightings = if frame.hands[1 - hand].is_none() {
            SCAN_SIGHTINGS
        } else {
            MIN_SIGHTINGS
        };
        if let (Some(q), Some(pending)) = (frame.hands[hand], self.pending[hand]) {
            if let Some(tilt) = pending.stereo_tilt
                && frame.t_ns > pending.time
                && frame.t_ns - pending.time < 100_000_000
            {
                let mut trial = tracker.clone();
                trial.heading = pending.heading;
                trial.tilt = tilt;
                trial.last = Some(Self::camera_position(frame, pending.position));
                trial.lost = 0;
                if let Some(solution) = trial
                    .locate(seen, world, &from_quat(q))
                    .filter(Solution::strong_stereo)
                {
                    return Candidate {
                        tracker: trial,
                        solution: Some(solution),
                    };
                }
            }
        }
        let solution = frame.hands[hand].and_then(|q| tracker.locate(seen, world, &from_quat(q)));
        if frame.hands[hand].is_none() {
            tracker.lost = tracker.lost.saturating_add(1);
        }
        self.admit_candidate(hand, frame, tracker, solution)
    }

    fn admit_candidate(
        &self,
        hand: usize,
        frame: &Frame,
        tracker: HandTracker,
        solution: Option<Solution>,
    ) -> Candidate {
        if frame.hands[1 - hand].is_none()
            && solution
                .as_ref()
                .is_some_and(|s| s.sightings.len() < SCAN_SIGHTINGS)
        {
            // Without the peer's orientation no competing identity can claim
            // its LEDs. A weak unilateral fit must not silently commit the
            // heading/last/tilt already mutated on the solver's trial clone.
            let mut retained = self.trackers[hand].clone();
            retained.lost = retained.lost.saturating_add(1);
            retained.monocular_trial = None;
            return Candidate {
                tracker: retained,
                solution: None,
            };
        }
        Candidate { tracker, solution }
    }

    fn masked(
        &self,
        hand: usize,
        frame: &Frame,
        seen: &Seen,
        world: &M3,
        claims: &Claims,
    ) -> Candidate {
        let mut ids = Vec::new();
        let views: Vec<Vec<Spot>> = seen
            .spots
            .iter()
            .enumerate()
            .map(|(view, spots)| {
                let kept: Vec<usize> = (0..spots.len())
                    .filter(|&i| !claims.contains(&(view, seen.spot_ids[view][i])))
                    .collect();
                ids.push(kept.iter().map(|&i| seen.spot_ids[view][i]).collect());
                kept.into_iter().map(|i| spots[i]).collect()
            })
            .collect();
        let others: Vec<_> = seen
            .cameras
            .iter()
            .copied()
            .skip(2)
            .zip(views.iter().skip(2).map(Vec::as_slice))
            .collect();
        let mut masked = Seen::new(
            &PSVR2_BOTTOM,
            &views[0],
            &views[1],
            &others,
            self.trackers[hand].bottom.as_ref(),
        );
        masked.spot_ids = ids;
        self.propose(hand, frame, &masked, world)
    }

    fn equivalent(
        a: &[Candidate; 2],
        b: &[Candidate; 2],
        accepted_a: [bool; 2],
        accepted_b: [bool; 2],
    ) -> bool {
        (0..2).all(|i| {
            match (
                a[i].solution.as_ref().filter(|_| accepted_a[i]),
                b[i].solution.as_ref().filter(|_| accepted_b[i]),
            ) {
                (None, None) => true,
                (Some(a), Some(b)) => {
                    let d = sub(a.position, b.position);
                    let angle = (a.heading - b.heading + std::f64::consts::PI)
                        .rem_euclid(std::f64::consts::TAU)
                        - std::f64::consts::PI;
                    dot(d, d) < (2. * VOTE_REACH).powi(2) && angle.abs() < 2f64.to_radians()
                }
                _ => false,
            }
        })
    }

    fn plan_acceptance(&self, frame: &Frame, plan: &[Candidate; 2]) -> [bool; 2] {
        // This is a dry run: an unconfirmed candidate must not gain ownership
        // priority over the other hand or modify either track while scoring.
        std::array::from_fn(|hand| {
            plan[hand].solution.as_ref().is_some_and(|s| {
                let mut trial = self.clone();
                trial.temporal(hand, frame, s)
            })
        })
    }

    fn world_position(frame: &Frame, position: V3) -> V3 {
        let p = PSVR2_BOTTOM
            .in_head(PSVR2_BOTTOM_PLACE, position)
            .map(|x| x as f32);
        let rotated = frame.head.unwrap_or(Quat::IDENTITY).rotate(p);
        let origin = frame.head_position.unwrap_or([0.; 3]);
        std::array::from_fn(|i| f64::from(origin[i]) + f64::from(rotated[i]))
    }

    fn camera_position(frame: &Frame, position: V3) -> V3 {
        let origin = frame.head_position.unwrap_or([0.; 3]);
        let relative = std::array::from_fn(|i| (position[i] - f64::from(origin[i])) as f32);
        let local = frame
            .head
            .unwrap_or(Quat::IDENTITY)
            .conjugate()
            .rotate(relative)
            .map(f64::from);
        apply(
            &PSVR2_BOTTOM.camera_from_head(),
            sub(local, PSVR2_BOTTOM_PLACE),
        )
    }

    fn temporal(&mut self, hand: usize, frame: &Frame, s: &Solution) -> bool {
        let p = Self::world_position(frame, s.position);
        if self.pending[hand].is_some_and(|p| frame.t_ns.saturating_sub(p.time) >= 100_000_000) {
            self.pending[hand] = None;
        }
        if self.accepted[hand].is_none()
            && self.pending[hand].is_some_and(|p| p.stereo_tilt.is_some())
            && !s.strong_stereo()
        {
            self.diagnostics.temporal_rejections[hand] += 1;
            self.why[hand] = Why::AwaitStrong;
            return false;
        }
        let heading_jump = (s.heading - self.trackers[hand].heading + std::f64::consts::PI)
            .rem_euclid(std::f64::consts::TAU)
            - std::f64::consts::PI;
        let expanded_acquisition = s.strong_stereo()
            && (self.accepted[hand].is_none()
                || self.trackers[hand].lost >= SCAN_AFTER
                || heading_jump.abs() > HEADING_JUMP);
        if expanded_acquisition && !self.confirmed(hand, frame, s, p) {
            self.why[hand] = Why::AwaitAcquire {
                leds: s.sightings.len(),
                lost: self.trackers[hand].lost,
                jump: heading_jump.to_degrees(),
            };
            self.set_pending(hand, frame, s, p);
            return false;
        }
        let Some(old) = self.accepted[hand] else {
            self.accepted[hand] = Some(Accepted {
                time: frame.t_ns,
                position: p,
                velocity: [0.; 3],
            });
            self.pending[hand] = None;
            return true;
        };
        let dt = frame.t_ns.saturating_sub(old.time) as f64 * 1e-9;
        let predicted = add(old.position, old.velocity.map(|v| v * dt.min(0.12)));
        let innovation = sub(p, predicted);
        // Normal motion, including a 3m/s swing, passes without confirmation.
        // A discontinuous new location must repeat in a separate exposure; it
        // must not overwrite the old solver state on its first weak sighting.
        let discontinuous = dot(innovation, innovation) > 0.12f64.powi(2) || dt > 0.25;
        if discontinuous && !self.confirmed(hand, frame, s, p) {
            self.why[hand] = Why::AwaitJump {
                off: dot(innovation, innovation).sqrt(),
                dt,
                leds: s.sightings.len(),
            };
            self.set_pending(hand, frame, s, p);
            return false;
        }
        let velocity = if dt > 0.002 && dt < 0.25 {
            let v = sub(p, old.position).map(|v| v / dt);
            std::array::from_fn(|i| 0.5 * old.velocity[i] + 0.5 * v[i])
        } else {
            [0.; 3]
        };
        self.accepted[hand] = Some(Accepted {
            time: frame.t_ns,
            position: p,
            velocity,
        });
        self.pending[hand] = None;
        true
    }

    fn confirmed(&self, hand: usize, frame: &Frame, s: &Solution, p: V3) -> bool {
        self.pending[hand].is_some_and(|pending| {
            let since = frame.t_ns.saturating_sub(pending.time) as f64 * 1e-9;
            let d = sub(p, pending.position);
            let angle = (s.heading - pending.heading + std::f64::consts::PI)
                .rem_euclid(std::f64::consts::TAU)
                - std::f64::consts::PI;
            since > 0.
                && since < 0.1
                && frame.counter != pending.counter
                && dot(d, d) < (0.06 + 12. * since + 25. * since * since).powi(2)
                && angle.abs() < 15f64.to_radians()
                && s.sightings.len() >= SCAN_SIGHTINGS
                && s.rms < MAX_RMS
                && (pending.stereo_tilt.is_none() || s.strong_stereo())
        })
    }

    fn set_pending(&mut self, hand: usize, frame: &Frame, s: &Solution, p: V3) {
        self.pending[hand] = Some(Pending {
            time: frame.t_ns,
            counter: frame.counter,
            position: p,
            heading: s.heading,
            stereo_tilt: s.strong_stereo().then_some(s.tilt),
        });
        self.diagnostics.temporal_rejections[hand] += 1;
    }

    fn rejected(&mut self, hand: usize) {
        self.trackers[hand].lost = self.trackers[hand].lost.saturating_add(1);
        self.trackers[hand].monocular_trial = None;
    }

    pub fn update_frame(&mut self, frame: &Frame) -> [Option<Fix>; 2] {
        if self.last_frame.is_some_and(|t| frame.t_ns <= t) {
            if self.last_frame.is_some_and(|t| frame.t_ns < t) {
                // An out-of-order/old epoch cannot corroborate a pending sample.
                self.pending = [None; 2];
            }
            return [None; 2];
        }
        self.last_frame = Some(frame.t_ns);
        self.diagnostics.exposures += 1;
        // Mode 4's pictures are half size: its spots are put in the full pictures' pixels,
        // which every camera's numbers and every distance in pixels here are in.
        let turned;
        let frame = if self.taken != [Quat::IDENTITY; 2] {
            turned = Frame {
                hands: std::array::from_fn(|h| {
                    frame.hands[h].map(|q| (self.taken[h] * q).normalized())
                }),
                ..frame.clone()
            };
            &turned
        } else {
            frame
        };
        let doubled;
        let frame = if self.four_fisheyes {
            let grow = |spots: &[Spot]| -> Vec<Spot> {
                spots
                    .iter()
                    .map(|s| Spot {
                        x: s.x * MODE4_SCALE,
                        y: s.y * MODE4_SCALE,
                        area: (s.area as f32 * MODE4_SCALE * MODE4_SCALE) as u32,
                    })
                    .collect()
            };
            doubled = Frame {
                left: grow(&frame.left),
                right: grow(&frame.right),
                top: [grow(&frame.top[0]), grow(&frame.top[1])],
                ..frame.clone()
            };
            &doubled
        } else {
            frame
        };
        let head = frame.head.unwrap_or(Quat::IDENTITY);
        let world = PSVR2_BOTTOM.camera_from_world(head);
        let top = self.top_cameras();
        let others = [
            (top[0], frame.top[0].as_slice()),
            (top[1], frame.top[1].as_slice()),
        ];
        let seen = Seen::new(
            &PSVR2_BOTTOM,
            &frame.left,
            &frame.right,
            &others,
            self.trackers[0].bottom.as_ref(),
        );
        let independent = [
            self.propose(0, frame, &seen, &world),
            self.propose(1, frame, &seen, &world),
        ];
        let claims = [independent[0].claims(), independent[1].claims()];
        let both = independent.iter().all(|c| c.solution.is_some());
        let selected = if both && claims[0].is_disjoint(&claims[1]) {
            self.diagnostics.disjoint_fast_path += 1;
            independent
        } else if both {
            self.diagnostics.conflicting_exposures += 1;
            let a = [
                independent[0].clone(),
                self.masked(1, frame, &seen, &world, &claims[0]),
            ];
            let b = [
                self.masked(0, frame, &seen, &world, &claims[1]),
                independent[1].clone(),
            ];
            let accepted_a = self.plan_acceptance(frame, &a);
            let accepted_b = self.plan_acceptance(frame, &b);
            let score = |plan: &[Candidate; 2], accepted: [bool; 2]| {
                (0..2)
                    .filter(|&i| accepted[i])
                    .map(|i| plan[i].quality())
                    .sum::<f64>()
            };
            let sa = score(&a, accepted_a);
            let sb = score(&b, accepted_b);
            let ambiguous = (sa - sb).abs() <= 0.05 * sa.max(sb)
                && !Self::equivalent(&a, &b, accepted_a, accepted_b);
            let no_confirmed_owner =
                sa == 0. && sb == 0. && !Self::equivalent(&a, &b, [true; 2], [true; 2]);
            // Neither fit is confirmed yet, but one stands on many LEDs in both pictures and
            // the other on a few of the same ones: the strong one goes on to be confirmed by
            // the next exposure. Put aside with the weak one, it never was: a hand that came
            // back turned stayed lost for as long as the other tracker kept taking a few of
            // its LEDs for an unlit controller.
            let strong: [bool; 2] = std::array::from_fn(|i| {
                independent[i]
                    .solution
                    .as_ref()
                    .is_some_and(Solution::strong_stereo)
            });
            let one_strong = sa == 0. && sb == 0. && strong[0] != strong[1];
            if (ambiguous || no_confirmed_owner) && !one_strong {
                self.diagnostics.ambiguous_exposures += 1;
                for hand in 0..2 {
                    self.rejected(hand);
                    self.pending[hand] = None;
                }
                self.why = [Why::Ambiguous; 2];
                return [None; 2];
            }
            if one_strong {
                if strong[0] { a } else { b }
            } else if sa >= sb {
                a
            } else {
                b
            }
        } else if independent[0].solution.is_some() {
            [
                independent[0].clone(),
                self.masked(1, frame, &seen, &world, &claims[0]),
            ]
        } else if independent[1].solution.is_some() {
            [
                self.masked(0, frame, &seen, &world, &claims[1]),
                independent[1].clone(),
            ]
        } else {
            independent
        };
        let points = seen.points.len();
        let mut fixes = [None; 2];
        for (hand, candidate) in selected.into_iter().enumerate() {
            if let Some(s) = candidate.solution {
                if self.temporal(hand, frame, &s) {
                    self.trackers[hand] = candidate.tracker;
                    self.sightings[hand] =
                        s.sightings.iter().map(|v| (v.view, v.led, v.at)).collect();
                    self.why[hand] = Why::Found;
                    // What is reported is the whole correction to the controller's own
                    // orientation: the lean and heading found now, after the turn taken before.
                    let heading = Quat::from_axis_angle([0.0, 1.0, 0.0], s.heading as f32);
                    let lean = |part: f64| {
                        Quat::from_rotation_vector([
                            (s.tilt[0] * part) as f32,
                            0.0,
                            (s.tilt[1] * part) as f32,
                        ])
                    };
                    let (tilt, whole) = lean_and_heading(lean(1.0) * heading * self.taken[hand]);
                    fixes[hand] = Some(Fix {
                        position: s.position.map(|v| v as f32),
                        heading: whole,
                        tilt,
                        sightings: s.sightings.len() as u32,
                        rms: s.rms as f32,
                    });
                    if self.lean_feedback > 0.0 && s.sightings.len() >= LEAN_FEEDBACK_SIGHTINGS {
                        self.taken[hand] = (heading.conjugate()
                            * lean(self.lean_feedback)
                            * heading
                            * self.taken[hand])
                            .normalized();
                        self.trackers[hand].lean_absorbed(self.lean_feedback);
                    }
                } else {
                    self.rejected(hand);
                }
            } else {
                self.why[hand] = match (frame.hands[hand], candidate.tracker.refused) {
                    (None, _) => Why::NoOrientation,
                    (_, Some((leds, rms, jump, reach))) => Why::Refused {
                        leds,
                        rms,
                        jump: jump.to_degrees(),
                        reach,
                    },
                    _ => Why::NoCandidate { points },
                };
                self.trackers[hand] = candidate.tracker;
                // A nonscan/missing exposure is no new evidence against the
                // provisional fit. Retain it only to its existing 100 ms deadline;
                // a later independent, strong, consistent fit must still confirm.
                if self.pending[hand]
                    .is_some_and(|p| frame.t_ns.saturating_sub(p.time) >= 100_000_000)
                {
                    self.pending[hand] = None;
                }
            }
        }
        fixes
    }
}

/// Which geometry a bottom picture of this width is fitted with: (the bottom pair's whole
/// fisheyes, all four cameras' fisheyes at half size). Mode 0x10's pictures are about 1000
/// across, mode 4's 512; any other width (a capture that does not say, the rectified crops)
/// keeps `otherwise`. The app decides the same way (`CameraModePolicy.geometry`): the mode
/// changes while a session runs, and each exposure says which picture it is.
pub fn picture_geometry(width: u32, otherwise: (bool, bool)) -> (bool, bool) {
    match width {
        701.. => (true, false),
        400..=520 => (false, true),
        _ => otherwise,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_pictures_width_says_which_geometry_it_is_fitted_with() {
        assert_eq!(picture_geometry(1000, (false, true)), (true, false));
        assert_eq!(picture_geometry(1024, (false, false)), (true, false));
        assert_eq!(picture_geometry(512, (true, false)), (false, true));
        // The rectified crops and a capture that names no size keep what was set.
        assert_eq!(picture_geometry(640, (false, false)), (false, false));
        assert_eq!(picture_geometry(0, (true, false)), (true, false));
    }

    fn frame(time: u64) -> Frame {
        Frame {
            counter: time,
            t_ns: time,
            left: Vec::new(),
            right: Vec::new(),
            top: [Vec::new(), Vec::new()],
            hands: [None; 2],
            hands_at: [None; 2],
            head: Some(Quat::IDENTITY),
            head_position: Some([0.; 3]),
        }
    }

    fn solution(position: V3, heading: f64, sightings: usize) -> Solution {
        Solution {
            position,
            heading,
            tilt: [0.; 2],
            rms: 0.,
            sightings: (0..sightings)
                .map(|i| Sighting {
                    view: i % 2,
                    spot: i,
                    led: i,
                    at: [0.; 2],
                })
                .collect(),
        }
    }

    fn pending_pair() -> PairedHandTracker {
        let mut pair = PairedHandTracker::new();
        assert!(pair.temporal(0, &frame(1_000_000_000), &solution([0., 0., 0.5], 0., 8)));
        assert!(!pair.temporal(0, &frame(1_300_000_000), &solution([0., 0.2, 0.5], 0., 8)));
        assert!(pair.pending[0].is_some());
        pair.last_frame = Some(1_300_000_000);
        pair
    }

    #[test]
    fn pending_survives_missing_exposure_but_not_exact_confirmation_deadline() {
        let mut before = pending_pair();
        let original = before.accepted[0].unwrap();
        before.update_frame(&frame(1_350_000_000));
        assert!(before.pending[0].is_some());
        assert_eq!(before.accepted[0].unwrap().time, original.time);
        assert_eq!(before.accepted[0].unwrap().position, original.position);
        assert_eq!(before.trackers[0].heading, 0.);
        assert!(
            before.trackers[0].last.is_none(),
            "Pending cannot update optical solver state"
        );
        assert!(before.temporal(0, &frame(1_399_999_999), &solution([0., 0.2, 0.5], 0., 8)));

        let mut expired = pending_pair();
        expired.update_frame(&frame(1_400_000_000));
        assert!(expired.pending[0].is_none());
        assert!(
            !expired.temporal(0, &frame(1_400_000_000), &solution([0., 0.2, 0.5], 0., 8)),
            "At exactly100ms the same geometry must start a new pending observation"
        );
    }

    #[test]
    fn pending_does_not_confirm_heading_position_or_quality_mismatch() {
        for candidate in [
            solution([0., 0.2, 0.5], 16f64.to_radians(), 8),
            solution([0.7, 0.2, 0.5], 0., 8),
            solution([0., 0.2, 0.5], 0., 7),
            Solution {
                rms: 2.,
                ..solution([0., 0.2, 0.5], 0., 8)
            },
        ] {
            let mut pair = pending_pair();
            pair.update_frame(&frame(1_316_666_667));
            assert!(!pair.temporal(0, &frame(1_333_333_334), &candidate));
            assert_eq!(pair.accepted[0].unwrap().time, 1_000_000_000);
            assert!(pair.trackers[0].last.is_none());
        }
    }

    #[test]
    fn pending_rejects_duplicate_confirmation_and_retires_on_time_or_geometry_reset() {
        let mut duplicate = pending_pair();
        duplicate.update_frame(&frame(1_300_000_000));
        assert!(duplicate.pending[0].is_some());
        assert!(!duplicate.temporal(0, &frame(1_300_000_000), &solution([0., 0.2, 0.5], 0., 8)));
        let mut backwards = pending_pair();
        backwards.update_frame(&frame(1_299_999_999));
        assert!(backwards.pending[0].is_none());
        let mut geometry = pending_pair();
        geometry.set_bottom_fisheyes(true);
        assert!(geometry.pending[0].is_none());
        let mut alignment = pending_pair();
        assert!(alignment.set_bottom_fisheye_alignment([0.01, 0., 0.]));
        assert!(alignment.pending[0].is_none());
    }
    #[test]
    fn strong_cold_hypothesis_requires_another_strong_exposure_without_publishing_trial_state() {
        let mut pair = PairedHandTracker::new();
        let mut strong = solution([0., 0.2, 0.5], 0., 16);
        strong.rms = 1.6;
        assert!(strong.strong_stereo());
        assert!(!pair.temporal(0, &frame(1_000_000_000), &strong));
        assert!(pair.accepted[0].is_none());
        assert!(pair.trackers[0].last.is_none());
        assert_eq!(pair.trackers[0].heading, 0.);
        assert!(!pair.temporal(0, &frame(1_016_666_667), &solution([0., 0.2, 0.5], 0., 8)));
        assert!(pair.accepted[0].is_none());
        assert!(pair.temporal(0, &frame(1_033_333_334), &strong));
        assert!(pair.accepted[0].is_some());
        assert!(pair.pending[0].is_none());
    }

    #[test]
    fn provisional_world_seed_roundtrips_camera_motion_without_changing_the_pose() {
        let mut f = frame(1_000_000_000);
        f.head = Some(Quat::from_rotation_vector([0.2, -0.3, 0.1]));
        f.head_position = Some([0.14, -0.1, 0.2]);
        let original = [0.03, -0.2, 0.5];
        let world = PairedHandTracker::world_position(&f, original);
        let returned = PairedHandTracker::camera_position(&f, world);
        let d = sub(returned, original);
        assert!(dot(d, d) < 1e-12);
    }
    #[test]
    fn a_remapped_timestamp_on_the_same_exposure_cannot_confirm() {
        let mut pair = pending_pair();
        let mut duplicate = frame(1_333_333_334);
        duplicate.counter = 1_300_000_000;
        assert!(!pair.temporal(0, &duplicate, &solution([0., 0.2, 0.5], 0., 8)));
        assert_eq!(pair.accepted[0].unwrap().time, 1_000_000_000);
    }
    #[test]
    fn rejected_unilateral_weak_clone_cannot_commit_heading_tilt_position_or_claims() {
        for hand in 0..2 {
            let pair = PairedHandTracker::new();
            let mut f = frame(1_000_000_000);
            f.hands[hand] = Some(Quat::IDENTITY);
            let original = pair.trackers[hand].clone();
            let mut mutated = original.clone();
            mutated.heading = 1.;
            mutated.tilt = [0.1, 0.2];
            mutated.last = Some([0.2, 0.1, 0.5]);
            let candidate = pair.admit_candidate(
                hand,
                &f,
                mutated.clone(),
                Some(solution([0.2, 0.1, 0.5], 1., 6)),
            );
            assert!(candidate.solution.is_none());
            assert!(candidate.claims().is_empty());
            assert_eq!(candidate.tracker.heading, original.heading);
            assert_eq!(candidate.tracker.tilt, original.tilt);
            assert_eq!(candidate.tracker.last, original.last);
            assert_eq!(candidate.tracker.lost, original.lost + 1);
            assert!(pair.accepted[hand].is_none());
            assert!(pair.pending[hand].is_none());
            f.hands[1 - hand] = Some(Quat::IDENTITY);
            let legacy =
                pair.admit_candidate(hand, &f, mutated, Some(solution([0.2, 0.1, 0.5], 1., 6)));
            assert!(
                legacy.solution.is_some(),
                "Both known orientations preserve ordinary weak continuation"
            );
        }
    }

    #[test]
    fn a_turn_is_told_apart_into_its_lean_and_its_heading() {
        for (tilt, heading) in [
            ([0.5f32, -0.3], 1.2f32),
            ([0.0, 0.0], -2.9),
            ([-1.4, 0.2], 0.0),
        ] {
            let q = Quat::from_rotation_vector([tilt[0], 0.0, tilt[1]])
                * Quat::from_axis_angle([0.0, 1.0, 0.0], heading);
            let (found, turn) = lean_and_heading(q);
            assert!((turn - heading).abs() < 1e-4, "{turn} for {heading}");
            assert!(
                (found[0] - tilt[0]).abs() < 1e-4 && (found[1] - tilt[1]).abs() < 1e-4,
                "{found:?} for {tilt:?}"
            );
        }
    }

    /// One controller in front of the rectified pair, its own orientation leaning away from
    /// the truth a little more every exposure, as it does in play.
    fn leaning_away(feedback: f64) -> (Option<Fix>, V3, f32) {
        let pair = PSVR2_BOTTOM;
        let world = pair.camera_from_world(Quat::IDENTITY);
        let leds = crate::tracking::leds::sense_leds(Hand::Right);
        let mut tracker = PairedHandTracker::new();
        tracker.set_lean_feedback(feedback);
        let truth = Quat::from_rotation_vector([-0.3, 0.3, 0.2]);
        let p = [0.05, -0.02, 0.3];
        let (mut last, mut lean) = (None, 0.0f32);
        for i in 0..400u64 {
            // To 0.8 rad (46 degrees) over the first 320 exposures, then steady.
            lean = 0.0025 * i.min(320) as f32;
            // The controller's own orientation is the truth with that lean taken off.
            let own = Quat::from_rotation_vector([-lean, 0.0, 0.0]) * truth;
            let shape = Shape::new(&leds, &mul(&world, &from_quat(truth)));
            let mut views = [Vec::new(), Vec::new()];
            for k in 0..LED_COUNT {
                let at = add(shape.places[k], p);
                if -dot(shape.facings[k], at) / dot(at, at).sqrt() < 0.3 {
                    continue;
                }
                for (view, xy) in pair.project(at).iter().enumerate() {
                    views[view].push(Spot {
                        x: xy[0] as f32,
                        y: xy[1] as f32,
                        area: 30,
                    });
                }
            }
            let [left, right] = views;
            let fixes = tracker.update_frame(&Frame {
                counter: i,
                t_ns: 1_000_000_000 + i * 16_666_667,
                left,
                right,
                top: [Vec::new(), Vec::new()],
                hands: [None, Some(own)],
                hands_at: [None; 2],
                head: Some(Quat::IDENTITY),
                head_position: Some([0.0; 3]),
            });
            last = fixes[1];
        }
        (last, p, lean)
    }

    #[test]
    fn a_lean_past_what_one_fit_may_find_is_followed_a_part_at_a_time() {
        let (fix, p, lean) = leaning_away(LEAN_FEEDBACK);
        let fix = fix.expect("the controller is still found");
        // The whole correction is reported, though no fit may lean past MAX_TILT.
        assert!(lean > MAX_TILT as f32 + 0.15);
        assert!(
            (fix.tilt[0] - lean).abs() < 0.03 && fix.tilt[1].abs() < 0.03,
            "{fix:?}"
        );
        for (found, real) in fix.position.iter().zip(p) {
            assert!((f64::from(*found) - real).abs() < 0.003, "{fix:?}");
        }
        // Without the feedback the lean stops at the limit, and the fit with it.
        let (fix, _, _) = leaning_away(0.0);
        assert!(
            fix.is_none_or(|f| f.tilt[0] <= MAX_TILT as f32 + 1e-3 && f.rms > 1.0),
            "{fix:?}"
        );
    }

    /// Camera mode 4's pictures of one controller: each LED that faces a camera, through
    /// that camera's own lens, at half size.
    fn half_size_pictures(hand: Hand, truth: Quat, p: V3) -> [Vec<Spot>; 4] {
        let world = PSVR2_BOTTOM.camera_from_world(Quat::IDENTITY);
        let shape = Shape::new(
            &crate::tracking::leds::sense_leds(hand),
            &mul(&world, &from_quat(truth)),
        );
        let cameras = [
            crate::tracking::stereo::PSVR2_BOTTOM_FISHEYE[0],
            crate::tracking::stereo::PSVR2_BOTTOM_FISHEYE[1],
            PSVR2_TOP_FISHEYE[0],
            PSVR2_TOP_FISHEYE[1],
        ];
        cameras.map(|camera| {
            (0..LED_COUNT)
                .filter(|&k| shape.faces(k, p, camera.place))
                .filter_map(|k| camera.project(add(shape.places[k], p)))
                .filter(|at| {
                    (0.0..camera.size[0]).contains(&at[0]) && (0.0..camera.size[1]).contains(&at[1])
                })
                .map(|at| Spot {
                    x: at[0] as f32 / MODE4_SCALE,
                    y: at[1] as f32 / MODE4_SCALE,
                    area: 6,
                })
                .collect()
        })
    }

    #[test]
    fn a_controller_is_found_in_the_four_half_size_pictures() {
        let truth = Quat::from_rotation_vector([-0.3, 0.3, 0.2]);
        let p = [0.05, -0.02, 0.3];
        let mut tracker = PairedHandTracker::new();
        tracker.set_four_fisheyes(true);
        let mut last = None;
        for i in 0..30u64 {
            let [left, right, top_left, top_right] = half_size_pictures(Hand::Right, truth, p);
            last = tracker.update_frame(&Frame {
                counter: i,
                t_ns: 1_000_000_000 + i * 16_666_667,
                left,
                right,
                top: [top_left, top_right],
                hands: [None, Some(truth)],
                hands_at: [None; 2],
                head: Some(Quat::IDENTITY),
                head_position: Some([0.0; 3]),
            })[1];
        }
        let fix = last.expect("found in mode 4's pictures");
        for (found, real) in fix.position.iter().zip(p) {
            assert!((f64::from(*found) - real).abs() < 0.003, "{fix:?}");
        }
        // The same spots read as full-size pictures are no controller anywhere near.
        let mut full = PairedHandTracker::new();
        full.set_bottom_fisheyes(true);
        let mut near = false;
        for i in 0..30u64 {
            let [left, right, _, _] = half_size_pictures(Hand::Right, truth, p);
            let fix = full.update_frame(&Frame {
                counter: i,
                t_ns: 1_000_000_000 + i * 16_666_667,
                left,
                right,
                top: [Vec::new(), Vec::new()],
                hands: [None, Some(truth)],
                hands_at: [None; 2],
                head: Some(Quat::IDENTITY),
                head_position: Some([0.0; 3]),
            })[1];
            near |= fix.is_some_and(|f| {
                f.position
                    .iter()
                    .zip(p)
                    .all(|(a, b)| (f64::from(*a) - b).abs() < 0.02)
            });
        }
        assert!(!near);
    }
}
