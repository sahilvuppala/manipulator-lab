use crate::robot::{dh, Arm, Ik, Motion, DT};
use glam::{DMat4, DVec2 as V};
use std::{collections::VecDeque, f64::consts::PI};
#[derive(PartialEq, Eq, Clone, Copy, Debug)]
pub enum Page {
    Lab(usize),
    Learn(usize),
    Review(usize),
    Roadmap(Option<usize>),
    Completion,
    Assessment,
    Certificate,
}
pub const MODES: [&str; 4] = [
    "Forward kinematics",
    "Inverse kinematics",
    "Jacobian",
    "Dynamics",
];
pub const TOPIC: [usize; 4] = [18, 19, 20, 31];
pub fn mode(i: usize) -> usize {
    match i {
        19 => 1,
        20 | 22 => 2,
        23..=31 => 3,
        _ => 0,
    }
}
#[derive(Clone, Copy)]
pub struct Sample {
    pub time: f64,
    pub values: [V; 7],
}
pub struct Lab {
    pub arm: Arm,
    pub motion: Motion,
    pub start: Motion,
    pub applied: V,
    pub desired: V,
    pub target: V,
    pub branch: usize,
    pub drive: bool,
    pub run: bool,
    pub speed: f64,
    pub t: f64,
    pub samples: VecDeque<Sample>,
    pub status: String,
    pub show: [bool; 4],
    pub dh_d: V,
    pub twist: V,
    pub demo: [f64; 3],
    pub mode: usize,
}
impl Default for Lab {
    fn default() -> Self {
        let arm = Arm::default();
        let motion = Motion {
            q: V::new(55., -80.) * PI / 180.,
            v: V::ZERO,
        };
        Self {
            arm,
            motion,
            start: motion,
            applied: V::ZERO,
            desired: V::ZERO,
            target: arm.fk(motion.q),
            branch: 0,
            drive: false,
            run: false,
            speed: 1.,
            t: 0.,
            samples: VecDeque::new(),
            status: String::new(),
            show: [true, false, false, false],
            dh_d: V::ZERO,
            twist: V::ZERO,
            demo: [0.42, 0.63, 0.45],
            mode: 0,
        }
    }
}
impl Lab {
    pub fn matrices(&self) -> [DMat4; 3] {
        let q = self.motion.q;
        let a = dh(q.x, self.dh_d.x, self.arm.l.x, self.twist.x);
        let b = dh(q.y, self.dh_d.y, self.arm.l.y, self.twist.y);
        [a, b, a * b]
    }
    pub fn solve(&mut self) -> bool {
        self.status.clear();
        match self.arm.ik(self.target) {
            Ik::Outside => {
                self.status = format!(
                    "Unreachable target. Radius {:.3} m, reach {:.3}–{:.3} m. Holding pose.",
                    self.target.length(),
                    (self.arm.l.x - self.arm.l.y).abs(),
                    self.arm.l.x + self.arm.l.y
                );
                return false;
            }
            Ik::Family => {
                let a = self.arm;
                self.status="Singularity at the origin. Any allowed shoulder angle works with a folded elbow.".into();
                if a.hi.y == PI || a.lo.y == -PI {
                    self.motion.q.y = if a.hi.y == PI { PI } else { -PI }
                } else {
                    self.status = "The folded elbow required here exceeds the joint limits.".into();
                    return false;
                }
            }
            Ik::Pair(b) => {
                let s = b[self.branch];
                if s.allowed {
                    self.motion.q = s.q;
                    if s.q.y.sin().abs() < 1e-6 {
                        self.status =
                            "Singular pose. Both branches meet here and the Jacobian loses rank."
                                .into()
                    }
                } else {
                    self.status="Selected solution exceeds a joint limit. Try the other branch or adjust limits. Pose held.".into();
                    return false;
                }
            }
        }
        true
    }
    pub fn reset_time(&mut self) {
        self.t = 0.;
        self.samples.clear();
        self.run = false;
        self.status.clear();
        self.start = self.motion
    }
    pub fn sample(&self) -> Sample {
        let s = self.motion;
        let t = self.arm.terms(s);
        let a = if self.drive {
            t.acceleration(self.applied)
        } else {
            self.desired
        };
        Sample {
            time: self.t,
            values: [s.q, s.v, a, t.torque(a), t.mass * a, t.velocity, t.gravity],
        }
    }
    pub fn push(&mut self) {
        if self.samples.len() >= 720 {
            self.samples.pop_front();
        }
        self.samples.push_back(self.sample());
    }
    pub fn tick(&mut self, steps: usize) {
        // The held pose may reach the target on the other, allowed branch.
        if self.mode == 1 && self.samples.is_empty() {
            let q = self.motion.q;
            if !self.solve() {
                self.run = false;
                return;
            }
            // Preserve the chosen representation at ±π when it already solves IK.
            let delta = (self.motion.q - q).abs();
            if delta.min((delta - V::splat(2. * PI)).abs()).max_element() < 1e-10 {
                self.motion.q = q;
            }
        }
        if self.samples.is_empty() {
            self.start = self.motion;
            self.push()
        }
        self.status.clear();
        for _ in 0..steps {
            let time = self.t + DT;
            // Outside dynamics the play button traces a smooth prescribed oscillation.
            let next = if self.mode < 2 {
                let amp = (self.arm.hi - self.start.q)
                    .min(self.start.q - self.arm.lo)
                    .min(V::new(0.42, 0.65))
                    * V::new(1., -1.);
                let omega = 1.15;
                let phase = time * omega;
                self.desired = -amp * omega * omega * phase.sin();
                Ok(Motion {
                    q: self.start.q + amp * phase.sin(),
                    v: amp * omega * phase.cos(),
                })
            } else if self.drive {
                self.arm.step(self.motion, self.applied)
            } else {
                let s = self.motion;
                let step = Motion {
                    q: s.q + s.v * DT + self.desired * (0.5 * DT * DT),
                    v: s.v + self.desired * DT,
                };
                if self.arm.permits(step.q) {
                    Ok(step)
                } else {
                    Err("Joint limit reached. Change the prescribed motion or reset.")
                }
            };
            match next {
                Ok(s) => {
                    self.motion = s;
                    self.t = time;
                    if self.mode == 1 {
                        self.target = self.arm.fk(s.q);
                        self.branch = (s.q.y > 0.) as usize
                    }
                }
                Err(e) => {
                    self.run = false;
                    self.status = e.into();
                    break;
                }
            }
        }
        if self.samples.back().is_none_or(|s| s.time != self.t) {
            self.push();
        }
    }
    pub fn enter(&mut self, page: Page) {
        self.reset_time();
        self.dh_d = V::ZERO;
        self.twist = V::ZERO;
        self.mode = match page {
            Page::Lab(i) => i,
            Page::Learn(i) => mode(i),
            _ => 0,
        };
        self.drive = false;
        self.speed = 1.;
        self.desired = V::ZERO;
        self.motion.v = V::ZERO;
        if let Page::Learn(i) = page {
            *self = Lab {
                mode: mode(i),
                ..Self::default()
            };
            self.show[1] = (14..=17).contains(&i);
            self.show[3] = i == 21;
            if i == 22 {
                self.motion.q.y = -0.05
            }
            if i == 23 || i == 30 {
                self.arm.payload = 0.5
            }
            if i == 28 {
                self.desired = V::new(1., 0.5)
            }
            if i == 29 || i == 24 {
                self.motion.v = V::new(1., 0.7)
            }
            if i == 31 {
                self.drive = true
            }
        }
        if self.mode == 2 {
            self.motion.v = V::new(0.5, -0.3);
        }
        self.target = self.arm.fk(self.motion.q);
        self.branch = (self.motion.q.y > 0.) as usize;
        self.start = self.motion;
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn playback_derivatives_and_limits() {
        let mut l = Lab::default();
        l.enter(Page::Lab(3));
        l.desired = V::ONE;
        l.tick(480);
        assert!((l.motion.v - V::ONE).length() < 1e-9);
        assert!((l.motion.q - l.start.q - V::splat(0.5)).length() < 1e-8);
        l.tick(1200);
        assert!(!l.status.is_empty());
        assert!(l.arm.permits(l.motion.q));
    }
    #[test]
    fn ik_playback_preserves_positive_shoulder_stop() {
        let mut l = Lab::default();
        l.motion.q.x = PI;
        l.enter(Page::Lab(1));
        l.tick(8);
        assert_eq!(l.motion.q.x, PI);
    }
    #[test]
    fn blocked_branch_cannot_start_from_other_solution() {
        let mut l = Lab::default();
        l.enter(Page::Lab(1));
        l.arm.hi.y = 0.;
        let q = l.motion.q;
        l.branch = 1;
        assert!(!l.solve());
        l.run = true;
        l.tick(8);
        assert!(!l.run && l.status.contains("limit"));
        assert_eq!(l.motion.q, q);
        assert_eq!(l.t, 0.);
        l.branch = 0;
        l.tick(8);
        assert!(l.t > 0.);
    }
    #[test]
    fn target_failure_holds() {
        let mut l = Lab::default();
        let q = l.motion.q;
        l.target = V::splat(10.);
        l.solve();
        assert_eq!(l.motion.q, q);
        assert!(!l.status.is_empty());
    }
}
