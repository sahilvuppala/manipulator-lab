//! Vertical XY plane, counterclockwise relative angles about +Z, SI units.
use glam::{DMat2 as M, DMat4, DVec2 as V, DVec3};
use std::f64::consts::{PI, TAU};

pub const DT: f64 = 1. / 480.;
#[derive(Clone, Copy, Debug)]
pub struct Arm {
    pub l: V,
    pub lo: V,
    pub hi: V,
    pub mass: V,
    pub com: V,
    pub inertia: V,
    pub payload: f64,
    pub gravity: f64,
}
#[derive(Clone, Copy, Debug, Default)]
pub struct Motion {
    pub q: V,
    pub v: V,
}

#[derive(Clone, Copy, Debug)]
pub struct Terms {
    pub mass: M,
    pub velocity: V,
    pub gravity: V,
}
impl Terms {
    pub fn torque(self, a: V) -> V {
        self.mass * a + self.velocity + self.gravity
    }
    pub fn acceleration(self, torque: V) -> V {
        self.mass.inverse() * (torque - self.velocity - self.gravity)
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Solution {
    pub q: V,
    pub allowed: bool,
}
#[derive(Clone, Copy, Debug)]
pub enum Ik {
    Outside,
    Family,
    Pair([Solution; 2]),
}

impl Default for Arm {
    fn default() -> Self {
        Self {
            l: V::new(1.2, 1.),
            lo: V::splat(-PI),
            hi: V::splat(PI),
            mass: V::new(2., 1.5),
            com: V::new(0.6, 0.5),
            inertia: V::new(0.24, 0.125),
            payload: 0.,
            gravity: 9.81,
        }
    }
}

/// Standard DH maps coordinates from child to parent.
pub fn dh(theta: f64, d: f64, a: f64, alpha: f64) -> DMat4 {
    DMat4::from_rotation_z(theta)
        * DMat4::from_translation(DVec3::new(a, 0., d))
        * DMat4::from_rotation_x(alpha)
}
pub fn unit(theta: f64) -> V {
    V::new(theta.cos(), theta.sin())
}
impl Arm {
    pub fn validate(self) -> Result<(), &'static str> {
        if ![self.l, self.lo, self.hi, self.mass, self.com, self.inertia]
            .iter()
            .all(|x| x.is_finite())
            || !self.payload.is_finite()
            || !self.gravity.is_finite()
        {
            return Err("Use finite values.");
        }
        if self.l.min_element() <= 0.
            || self.mass.min_element() <= 0.
            || self.inertia.min_element() <= 0.
        {
            return Err("Lengths, masses and central moments of inertia must be positive.");
        }
        if self.payload < 0. || self.gravity < 0. {
            return Err("Payload and gravity magnitude cannot be negative.");
        }
        if self.com.min_element() < 0. || self.com.cmpgt(self.l).any() {
            return Err("Each centre of mass must lie on its link.");
        }
        if self.lo.cmpge(self.hi).any() || self.lo.min_element() < -PI || self.hi.max_element() > PI
        {
            return Err("Use increasing limits inside −180° to 180°.");
        }
        Ok(())
    }
    pub fn permits(self, q: V) -> bool {
        q.is_finite()
            && q.cmpge(self.lo - V::splat(1e-10)).all()
            && q.cmple(self.hi + V::splat(1e-10)).all()
    }
    pub fn fk(self, q: V) -> V {
        self.l.x * unit(q.x) + self.l.y * unit(q.x + q.y)
    }
    pub fn jac(self, q: V) -> M {
        M::from_cols(self.fk(q).perp(), self.l.y * unit(q.x + q.y).perp())
    }
    pub fn ik(self, p: V) -> Ik {
        let (a, b) = (self.l.x, self.l.y);
        let r = p.length();
        if !p.is_finite() || r > a + b + 1e-12 || r < (a - b).abs() - 1e-12 {
            return Ik::Outside;
        }
        if r == 0. && a == b {
            return Ik::Family;
        }
        // Half-angle form preserves small offsets near a folded equal-link arm.
        let inner = (a - b).abs();
        let outer = a + b;
        let e = if (r - a - b).abs() < 1e-13 {
            0.
        } else if (r - (a - b).abs()).abs() < 1e-13 {
            PI
        } else {
            2. * ((outer - r).max(0.) * (outer + r))
                .sqrt()
                .atan2(((r - inner).max(0.) * (r + inner)).sqrt())
        };
        Ik::Pair([-e, e].map(|angle| {
            let shoulder = p.y.atan2(p.x)
                - if a == b {
                    angle / 2.
                } else {
                    (b * angle.sin()).atan2(a + b * angle.cos())
                };
            let mut q = V::new((shoulder + PI).rem_euclid(TAU) - PI, angle);
            for i in 0..2 {
                if (q[i].abs() - PI).abs() < 1e-10 && (q[i] < self.lo[i] || q[i] > self.hi[i]) {
                    q[i] = -q[i];
                }
            }
            Solution {
                q,
                allowed: self.permits(q),
            }
        }))
    }
    /// The payload is concentrated at the wrist. Inertias are about link COMs.
    pub fn terms(self, s: Motion) -> Terms {
        let (a, b) = (self.l.x, self.l.y);
        let (u, w) = (s.v.x, s.v.y);
        let (m, n, p) = (self.mass.x, self.mass.y, self.payload);
        let (r, t) = (self.com.x, self.com.y);
        let distal = n * t + p * b;
        let k = a * distal;
        let h = k * s.q.y.sin();
        let d = self.inertia.y + n * t * t + p * b * b;
        let e = d + k * s.q.y.cos();
        let f = self.inertia.x + m * r * r + (n + p) * a * a + 2. * e - d;
        let g2 = self.gravity * distal * (s.q.x + s.q.y).cos();
        Terms {
            mass: M::from_cols(V::new(f, e), V::new(e, d)),
            velocity: V::new(-h * w * (2. * u + w), h * u * u),
            gravity: V::new(self.gravity * (m * r + (n + p) * a) * s.q.x.cos() + g2, g2),
        }
    }
    /// Independent planar Newton–Euler pass. The returned reaction is the force
    /// the first link transmits to the distal assembly at the elbow.
    pub fn newton_euler(self, s: Motion, acc: V) -> (V, V) {
        let u = unit(s.q.x);
        let v = unit(s.q.x + s.q.y);
        let radial_acc = |dir: V, omega: f64, alpha: f64| dir.perp() * alpha - dir * omega.powi(2);
        let a1 = radial_acc(u, s.v.x, acc.x);
        let a2 = radial_acc(v, s.v.x + s.v.y, acc.x + acc.y);
        let base = V::Y * self.gravity;
        let elbow = base + self.l.x * a1;
        let f1 = self.mass.x * (base + self.com.x * a1);
        let f2 = self.mass.y * (elbow + self.com.y * a2);
        let load = self.payload * (elbow + self.l.y * a2);
        let t2 = self.inertia.y * (acc.x + acc.y) + v.perp_dot(self.com.y * f2 + self.l.y * load);
        let t1 = self.inertia.x * acc.x + t2 + u.perp_dot(self.com.x * f1 + self.l.x * (f2 + load));
        (V::new(t1, t2), f2 + load)
    }
    pub fn energy(self, s: Motion) -> f64 {
        let g = self.gravity;
        0.5 * s.v.dot(self.terms(s).mass * s.v)
            + g * ((self.mass.x * self.com.x + self.mass.y * self.l.x) * s.q.x.sin()
                + self.mass.y * self.com.y * (s.q.x + s.q.y).sin()
                + self.payload * self.fk(s.q).y)
    }
    /// One RK4 step under a constant motor torque. Stop before a hard stop,
    /// never wrap a real joint or integrate through a limit.
    pub fn step(self, s: Motion, tau: V) -> Result<Motion, &'static str> {
        self.validate()?;
        if !self.permits(s.q) || !s.v.is_finite() || !tau.is_finite() {
            return Err("Invalid state or torque. Check joint limits.");
        }
        let rate = |x: Motion| Motion {
            q: x.v,
            v: self.terms(x).acceleration(tau),
        };
        let next = |k: Motion, f: f64| Motion {
            q: s.q + k.q * DT * f,
            v: s.v + k.v * DT * f,
        };
        let a = rate(s);
        let b = rate(next(a, 0.5));
        let c = rate(next(b, 0.5));
        let d = rate(next(c, 1.));
        let t = next(
            Motion {
                q: a.q + 2. * (b.q + c.q) + d.q,
                v: a.v + 2. * (b.v + c.v) + d.v,
            },
            1. / 6.,
        );
        if !t.v.is_finite() || t.v.abs().max_element() > 100. {
            return Err(
                "Speed exceeds the simulation range. Reduce drive torque or increase inertia.",
            );
        }
        if !self.permits(t.q) {
            return Err(
                "Joint limit reached. Paused at the last valid step. Reset or change the motion.",
            );
        }
        Ok(t)
    }
}
