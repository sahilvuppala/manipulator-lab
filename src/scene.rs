//! Procedural solid models. World axes: +Y up, +Z towards the front camera.
use crate::robot::Arm;
use glam::DVec2;
use glam::{Mat4, Quat, Vec3 as P};
use std::f32::consts::{FRAC_PI_2, TAU};
pub const BLUE: u32 = 0x448aff;
pub const AMBER: u32 = 0xff913e;
pub const MINT: u32 = 0x36edbe;
const WHITE: u32 = 0xe0e6f2;
const GRAY: u32 = 0x96a6be;
const DARK: u32 = 0x263449;
const BLACK: u32 = 0x131f30;
const X: P = P::X;
const Y: P = P::Y;
const Z: P = P::Z;
const O: P = P::ZERO;
pub struct Label(pub P, pub String, pub u32, pub i32, pub i32);
#[derive(Default)]
pub struct Scene {
    pub data: Vec<f32>,
    pub labels: Vec<Label>,
}
#[derive(Clone, Copy)]
pub struct Camera {
    pub yaw: f32,
    pub pitch: f32,
    pub pan: P,
    pub zoom: f32,
    pub front: bool,
}
impl Default for Camera {
    fn default() -> Self {
        Self {
            yaw: 0.42,
            pitch: 0.34,
            pan: O,
            zoom: 1.,
            front: false,
        }
    }
}
impl Camera {
    pub fn rotation(self) -> Quat {
        Quat::from_rotation_y(self.yaw) * Quat::from_rotation_x(-self.pitch)
    }
    pub fn matrix(self, center: P, radius: f32, aspect: f32) -> Mat4 {
        let rot = self.rotation();
        let center = center + self.pan;
        let h = radius / self.zoom;
        let proj = if self.front {
            Mat4::orthographic_rh_gl(-h * aspect, h * aspect, -h, h, 0.01, 100.)
        } else {
            Mat4::perspective_rh_gl(2. * 0.19_f32.atan(), aspect, 0.01, 100.)
        };
        proj * Mat4::look_at_rh(center + rot * Z * h / 0.19, center, rot * Y)
    }
}
fn color(c: u32) -> P {
    P::new((c >> 16) as f32, ((c >> 8) & 255) as f32, (c & 255) as f32) / 255.
}
impl Scene {
    fn vertex(&mut self, p: P, n: P, c: P) {
        self.data
            .extend_from_slice(&[p.x, p.y, p.z, n.x, n.y, n.z, c.x, c.y, c.z])
    }
    fn quad(&mut self, p: [P; 4], n: [P; 4], c: P) {
        for i in [0, 1, 2, 0, 2, 3] {
            self.vertex(p[i], n[i], c)
        }
    }
    fn flat(&mut self, p: [P; 4], n: P, c: u32) {
        self.quad(p, [n; 4], color(c))
    }
    pub fn label(&mut self, p: P, text: &str, c: u32, x: i32, y: i32) {
        self.labels.push(Label(p, text.to_string(), c, x, y))
    }
    /// Tapered round with smooth side normals, planar caps.
    fn round(&mut self, a: P, b: P, r: f32, s: f32, c: u32, count: usize) {
        let d = (b - a).normalize_or_zero();
        if d == O {
            return;
        }
        let u = d.any_orthonormal_vector();
        let v = d.cross(u);
        let at = |i: usize| {
            let t = TAU * i as f32 / count as f32;
            u * t.cos() + v * t.sin()
        };
        let k = d * ((r - s) / a.distance(b));
        let col = color(c);
        let mut h = at(0);
        for i in 1..=count {
            let j = at(i);
            let (n, m) = ((h + k).normalize(), (j + k).normalize());
            self.quad(
                [a + r * h, a + r * j, b + s * j, b + s * h],
                [n, m, m, n],
                col,
            );
            for p in [a, a + r * j, a + r * h] {
                self.vertex(p, -d, col)
            }
            for p in [b, b + s * h, b + s * j] {
                self.vertex(p, d, col)
            }
            h = j;
        }
    }
    pub fn tube(&mut self, a: P, b: P, r: f32, c: u32) {
        self.round(a, b, r, r, c, if r < 0.012 { 10 } else { 36 })
    }
    pub fn ball(&mut self, a: P, r: f32, c: u32) {
        let at = |i: f32, j: f32| {
            Quat::from_rotation_y(i * TAU / 28.) * Quat::from_rotation_x(j * TAU / 28.) * Z
        };
        for i in 0..28 {
            for j in -7..7 {
                let (u, v) = (i as f32, j as f32);
                let n = [at(u, v), at(u + 1., v), at(u + 1., v + 1.), at(u, v + 1.)];
                self.quad(n.map(|v| a + v * r), n, color(c))
            }
        }
    }
    pub fn block(&mut self, o: P, size: P, q: Quat, c: u32) {
        let axes = [q * X, q * Y, q * Z];
        let half = size * 0.5;
        for i in 0..3 {
            let j = (i + 1) % 3;
            let k = (i + 2) % 3;
            let (u, v) = (axes[j] * half[j], axes[k] * half[k]);
            for d in [-1., 1.] {
                let n = axes[i] * d;
                let p = o + half[i] * n;
                self.flat([p - u - v, p + u - v, p + u + v, p - u + v], n, c)
            }
        }
    }
    pub fn arrow(&mut self, a: P, v: P, c: u32) {
        let k = v.length();
        if k < 1e-5 {
            return;
        }
        self.tube(a, a + v * 0.78, k * 0.023, c);
        self.round(a + v * 0.75, a + v, k * 0.083, 0., c, 14)
    }
    pub fn frame(&mut self, t: Mat4, r: f32) {
        for (d, c) in [(X, 0xff6375), (Y, 0x37dc8b), (Z, 0x559aff)] {
            self.arrow(t.w_axis.truncate(), t.transform_vector3(d) * r, c)
        }
    }
    pub fn pedestal(&mut self, o: P, k: f32) {
        let p = |h: f32| o + Y * h * k;
        for (lo, hi, a, b, c) in [
            (-0.27, -0.235, 0.254, 0.254, BLACK),
            (-0.235, -0.215, 0.254, 0.24, GRAY),
            (-0.215, -0.193, 0.21, 0.21, DARK),
            (-0.193, -0.168, 0.21, 0.21, BLUE),
            (-0.168, -0.054, 0.204, 0.142, WHITE),
            (-0.054, -0.02, 0.14, 0.14, BLACK),
        ] {
            self.round(p(lo), p(hi), a * k, b * k, c, 56)
        }
        for i in 0..8 {
            let d = Quat::from_rotation_y(TAU * i as f32 / 8.) * X * 0.229 * k;
            self.round(p(-0.219) + d, p(-0.206) + d, k * 0.012, k * 0.012, BLACK, 6)
        }
    }
    fn bearing(&mut self, o: P, r: f32, accent: u32) {
        let p = |h: f32| o + Z * r * h;
        for (lo, hi, a, b, c) in [
            (-1.12, -0.9, 0.68, 0.82, DARK),
            (-0.9, -0.78, 0.87, 0.93, accent),
            (-0.78, 0.59, 1., 1., WHITE),
            (0.59, 0.71, 1., 0.91, GRAY),
            (0.71, 0.79, 0.87, 0.87, BLACK),
            (0.79, 0.98, 0.81, 0.81, accent),
            (0.98, 1.04, 0.81, 0.75, accent),
            (1.04, 1.08, 0.57, 0.57, DARK),
            (1.08, 1.11, 0.45, 0.45, BLACK),
            (1.11, 1.14, 0.34, 0.30, GRAY),
            (1.14, 1.16, 0.24, 0.24, accent),
        ] {
            self.round(p(lo), p(hi), a * r, b * r, c, 48)
        }
        for i in 0..8 {
            let d = Quat::from_rotation_z(TAU * i as f32 / 8.) * X * 0.67 * r;
            self.round(p(1.035) + d, p(1.06) + d, r * 0.046, r * 0.046, BLACK, 6)
        }
    }
    /// Extruded link shell with chamfered edges and recessed service panel.
    fn housing(&mut self, o: P, q: f32, len: f32, k: f32, accent: u32) {
        let rot = Quat::from_rotation_z(q);
        let x = rot * X;
        let y = rot * Y;
        let a = o + x * 0.045 * k;
        let b = o + x * (len - 0.045 * k);
        let face = |d: f32, r: f32| {
            [
                y * (r - 0.022 * k) + Z * d,
                -y * (r - 0.022 * k) + Z * d,
                -y * r + Z * (d - 0.022 * k),
                -y * r - Z * (d - 0.022 * k),
                -y * (r - 0.022 * k) - Z * d,
                y * (r - 0.022 * k) - Z * d,
                y * r - Z * (d - 0.022 * k),
                y * r + Z * (d - 0.022 * k),
            ]
        };
        let section = face(k * 0.079, k * 0.104);
        for i in 0..8 {
            let u = section[i];
            let v = section[(i + 1) % 8];
            let n = (u + v).normalize();
            self.flat(
                [a + u, a + v, b + v * 0.83, b + u * 0.83],
                n,
                if i == 2 { GRAY } else { WHITE },
            );
        }
        let box_at = |t: f32, z: f32| o + x * (t * len) + Z * z * k;
        self.block(
            box_at(0.5, 0.072),
            P::new(len * 0.56, k * 0.084, k * 0.017),
            rot,
            GRAY,
        );
        self.block(
            box_at(0.5, 0.081),
            P::new(len * 0.53, k * 0.063, k * 0.008),
            rot,
            DARK,
        );
        self.block(
            box_at(0.46, 0.086),
            P::new(len * 0.37, k * 0.018, k * 0.004),
            rot,
            accent,
        );
        for t in [0.19, 0.81] {
            self.block(
                box_at(t, 0.),
                P::new(0.021 * k, 0.205 * k, 0.159 * k),
                rot,
                if t < 0.5 { accent } else { DARK },
            );
        }
        for i in 0..3 {
            self.block(
                box_at(0.68 + i as f32 * 0.026, 0.087),
                P::new(0.01 * k, 0.035 * k, 0.004 * k),
                rot,
                GRAY,
            )
        }
    }
    pub fn arm(&mut self, arm: Arm, angles: DVec2, show: [bool; 4]) {
        let l = arm.l.as_vec2();
        let u = angles.x as f32;
        let v = (angles.x + angles.y) as f32;
        let a = Quat::from_rotation_z(u) * X;
        let b = Quat::from_rotation_z(v) * X;
        let e = a * l.x;
        let tip = e + b * l.y;
        let k = (l.min_element() * 1.1).min(1.);
        self.pedestal(O, k);
        self.housing(-Z * 0.04 * k, u, l.x, k, BLUE);
        self.housing(e + Z * 0.045 * k, v, l.y - 0.14 * k, k * 0.83, AMBER);
        self.bearing(O, 0.16 * k, BLUE);
        self.bearing(e, 0.143 * k, AMBER);
        let wrist = |d: f32| tip - b * d * k;
        for (s, t, r, c) in [
            (0.225, 0.178, 0.082, DARK),
            (0.178, 0.152, 0.086, AMBER),
            (0.152, 0.105, 0.063, GRAY),
            (0.105, 0.087, 0.065, BLACK),
        ] {
            self.tube(wrist(s), wrist(t), r * k, c)
        }
        for j in [-1., 1.] {
            let d = Z.cross(b) * k * j;
            self.block(
                wrist(0.065) + d * 0.056,
                P::new(0.09, 0.028, 0.08) * k,
                Quat::from_rotation_z(v),
                WHITE,
            );
            self.block(
                wrist(0.02) + d * 0.045,
                P::new(0.025, 0.032, 0.079) * k,
                Quat::from_rotation_z(v),
                DARK,
            );
        }
        self.ball(tip, 0.032 * k, MINT);
        if show[0] {
            self.label(Z * 0.18 * k, "J1", BLUE, -46, -24);
            self.label(e + Z * 0.16 * k, "J2", AMBER, 45, -24);
            self.label(e * 0.49, "L₁", 0xcdd7e7, -31, -12);
            self.label((e + tip) * 0.5, "L₂", 0xcdd7e7, 25, -28);
            self.label(tip, "End effector", MINT, 14, 31);
        }
        // Standard DH frames 0, 1 and 2. The base stays fixed.
        for (index, (pos, ang)) in [(O, 0.), (e, u), (tip, v)].into_iter().enumerate() {
            if show[1] {
                self.frame(
                    Mat4::from_rotation_translation(Quat::from_rotation_z(ang), pos),
                    k * 0.38,
                )
            }
            if show[2] && index < 2 {
                self.arrow(pos - Z * 0.45 * k, Z * 0.96 * k, 0xf9cc64)
            }
        }
    }
    pub fn grid(&mut self, y: f32) {
        let a = Y * y;
        let u = X * 45.;
        let v = Z * 45.;
        self.quad(
            [a - u - v, a + u - v, a + u + v, a - u + v],
            [O; 4],
            P::splat(-1.),
        )
    }
    pub fn workspace(&mut self, a: Arm) {
        // Sweep the exact joint limits (including both signs of elbow angle).
        let (n, m) = (96, 64);
        let at = |i, j| {
            let q = a.lo + (a.hi - a.lo) * DVec2::new(i as f64 / n as f64, j as f64 / m as f64);
            a.fk(q).as_vec2().extend(-0.22)
        };
        for i in 0..n {
            for j in 0..m {
                self.quad(
                    [at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j + 1)],
                    [O; 4],
                    P::new(-2., 0., 0.),
                );
            }
        }
    }
}
pub fn direction(heading: f32, lift: f32) -> P {
    Quat::from_rotation_y(heading) * Quat::from_rotation_z(lift) * X
}
pub const HALF: f32 = FRAC_PI_2;
