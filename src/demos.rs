//! Small joint and positioning mechanisms, dimensioned in metres.
use crate::{lab::Lab, scene::*};
use glam::{Mat4, Quat, Vec3 as P};
use std::f32::consts::TAU;
const W: u32 = 0xd8e3f6;
const D: u32 = 0x394961;
const X: P = P::X;
const Y: P = P::Y;
const Z: P = P::Z;
const O: P = P::ZERO;
pub fn axes(i: usize) -> &'static [&'static str] {
    match i {
        1 => &["Hinge rotation"],
        2 => &["Linear slide"],
        3 => &["Rotation", "Slide"],
        4 => &["Yaw", "Pitch", "Roll"],
        5 => &["First hinge", "Second hinge"],
        6 => &["Screw turns"],
        7 => &["X travel", "Z travel", "Yaw"],
        8 => &["X slide", "Y slide", "Z slide"],
        9 => &["Column rotation", "Height", "Radial slide"],
        10 => &["Yaw", "Elevation", "Extension"],
        11 => &["Base yaw", "Shoulder", "Elbow"],
        12 => &["Shoulder", "Elbow", "Vertical slide"],
        13 => &["Platform X", "Platform Y", "Platform Z"],
        _ => &[],
    }
}
#[cfg(target_arch = "wasm32")]
pub fn controls(i: usize, v: [f64; 3]) -> String {
    let mut s="<h4>Move the mechanism</h4><p class='sub'>Adjust one coordinate at a time. Orbit to inspect the moving link from another side.</p>".to_owned();
    for (j, name) in axes(i).iter().enumerate() {
        let (lo, span, unit) = dimensions(i)[j];
        s += &crate::ui::field(
            &format!("demo{j}"),
            name,
            lo + span * v[j],
            lo,
            lo + span,
            if unit == "°" { 0.1 } else { 0.01 },
            unit,
            if j == 0 { "" } else { "orange" },
        )
    }
    s
}
pub fn dimensions(i: usize) -> &'static [(f64, f64, &'static str)] {
    match i {
        1 => &[(-110., 220., "°")],
        2 => &[(0., 0.8, "m")],
        3 => &[(-180., 360., "°"), (0., 0.8, "m")],
        4 => &[(-180., 360., "°"), (-65., 130., "°"), (-180., 360., "°")],
        5 => &[(-65., 130., "°"), (-65., 130., "°")],
        6 => &[(0., 4., "rev")],
        7 => &[(-0.45, 0.9, "m"), (-0.45, 0.9, "m"), (-180., 360., "°")],
        8 => &[(-0.8, 1.6, "m"), (0.1, 1.1, "m"), (-0.5, 1., "m")],
        9 => &[(-180., 360., "°"), (0.25, 0.95, "m"), (0.35, 0.7, "m")],
        10 => &[(-180., 360., "°"), (-25., 75., "°"), (0.45, 0.7, "m")],
        11 => &[(-180., 360., "°"), (0., 110., "°"), (-135., 180., "°")],
        12 => &[(-180., 360., "°"), (-140., 280., "°"), (0., 0.65, "m")],
        13 => &[(-0.2, 0.4, "m"), (0., 0.31, "m"), (-0.2, 0.4, "m")],
        _ => &[],
    }
}
pub fn physical(i: usize, l: &Lab) -> [f32; 3] {
    let mut a = [0.; 3];
    for (j, &(u, v, _)) in dimensions(i).iter().enumerate() {
        a[j] = (u + v * l.demo[j]) as f32
    }
    a
}
pub fn scene(s: &mut Scene, i: usize, l: &Lab) {
    let [a, b, c] = physical(i, l);
    let (u, v, w) = (a.to_radians(), b.to_radians(), c.to_radians());
    let yaw = Quat::from_rotation_y(u);
    let dir = yaw * X;
    let mut base = O;
    let mut pivot = Y * 0.55;
    let tip;
    let id = Quat::IDENTITY;
    if i >= 14 {
        let [t, _, end] = l.matrices().map(|m| m.as_mat4());
        let p = t.w_axis.truncate();
        let q = end.w_axis.truncate();
        s.tube(O, p, 0.045, BLUE);
        s.tube(p, q, 0.045, AMBER);
        for (j, m) in [Mat4::IDENTITY, t, end].iter().enumerate() {
            let at = m.w_axis.truncate();
            s.ball(at, 0.065, W);
            s.frame(*m, 0.47);
            s.label(at, &format!("Frame {j}"), W, -38, -25)
        }
        return;
    }
    match i {
        1 | 4 | 5 => {
            s.tube(O, pivot, 0.09, D);
            let rot = match i {
                1 => Quat::from_rotation_z(u),
                4 => yaw * Quat::from_rotation_z(v) * Quat::from_rotation_x(w),
                _ => yaw * Quat::from_rotation_z(v),
            };
            if i == 1 {
                s.tube(pivot - Z * 0.19, pivot + Z * 0.19, 0.13, BLUE)
            }
            if i == 4 {
                s.ball(pivot, 0.19, BLUE)
            }
            if i == 5 {
                s.tube(pivot - Y * 0.14, pivot + Y * 0.14, 0.1, BLUE);
                s.tube(pivot - yaw * Z * 0.2, pivot + yaw * Z * 0.2, 0.08, AMBER)
            }
            tip = pivot + rot * X * 0.85;
            s.tube(pivot, tip, 0.072, W);
            s.block(tip, P::new(0.12, 0.28, 0.13), rot, AMBER);
            s.frame(Mat4::from_rotation_translation(rot, tip), 0.35);
        }
        2 | 3 | 6 | 9 => {
            base = -X * 0.38;
            s.tube(base, base + Y * 1.36, 0.074, W);
            if i == 6 {
                for j in 0..250 {
                    let p = |k: i32| {
                        let f = k as f32 / 32.;
                        base + Y * (0.02 + 0.16 * f) + Quat::from_rotation_y(f * TAU) * X * 0.08
                    };
                    s.tube(p(j), p(j + 1), 0.012, D)
                }
            }
            let (h, r, len) = match i {
                2 => (0.27 + a, id, 0.62),
                3 => (0.27 + b, yaw, 0.62),
                6 => (0.27 + a * 0.16, Quat::from_rotation_y(a * TAU), 0.62),
                _ => (b, yaw, c),
            };
            pivot = base + Y * h;
            tip = pivot + r * X * len;
            s.tube(pivot - Y * 0.14, pivot + Y * 0.14, 0.14, BLUE);
            s.tube(pivot, tip, 0.06, W);
            s.tube(pivot, pivot + r * X * 0.28, 0.09, AMBER)
        }
        7 => {
            s.block(O, P::new(1.5, 0.07, 1.5), id, D);
            pivot = P::new(a, 0.11, b);
            let rot = Quat::from_rotation_y(w);
            s.block(pivot, P::new(0.47, 0.15, 0.36), rot, BLUE);
            tip = pivot + rot * X * 0.23 + Y * 0.1;
            s.arrow(pivot + Y * 0.1, rot * X * 0.23, AMBER)
        }
        8 => {
            base = -X * 0.95;
            s.tube(base, base + Y * 1.28, 0.07, D);
            let rail = base + Y * b;
            pivot = P::new(a, b, 0.);
            tip = pivot + Z * c;
            s.tube(rail, rail + X * 1.9, 0.055, W);
            s.tube(pivot - Z * 0.5, pivot + Z * 0.5, 0.044, AMBER);
            s.block(rail, P::splat(0.18), id, AMBER);
            s.block(pivot, P::splat(0.16), id, BLUE);
            s.label(rail, "Y slide", AMBER, 35, -36);
            s.label(rail + X * 1.54, "X rail", W, 18, -33);
        }
        10 => {
            s.tube(O, pivot, 0.11, D);
            let d = direction(u, v);
            tip = pivot + d * c;
            s.ball(pivot, 0.15, BLUE);
            s.tube(pivot, tip, 0.065, W);
            s.tube(pivot, pivot + d * 0.36, 0.098, AMBER)
        }
        11 | 12 => {
            base = -X * 0.4;
            pivot = base + Y * if i == 11 { 0.27 } else { 0.96 };
            s.tube(base, pivot, 0.11, D);
            let elbow = pivot
                + if i == 11 {
                    direction(u, v) * 0.72
                } else {
                    dir * 0.6
                };
            let end = elbow
                + if i == 11 {
                    direction(u, v + w) * 0.6
                } else {
                    direction(u + v, 0.) * 0.52
                };
            s.tube(pivot, elbow, 0.075, W);
            s.tube(elbow, end, 0.068, W);
            s.ball(pivot, 0.12, BLUE);
            s.ball(elbow, 0.105, AMBER);
            tip = if i == 11 { end } else { end - Y * c };
            s.tube(end, tip, 0.045, BLUE);
            s.label(elbow, "Elbow", AMBER, 36, -18);
            s.label((pivot + elbow) * 0.5, "L₁", W, -31, -18);
            s.label((elbow + end) * 0.5, "L₂", W, 24, 29);
            if i == 12 {
                s.label(end, "Slide", BLUE, 36, -24)
            }
        }
        13 => {
            tip = P::new(a, b, c);
            pivot = Y * 1.33;
            s.tube(pivot, pivot + Y * 0.06, 0.53, D);
            s.tube(tip - Y * 0.065, tip, 0.18, AMBER);
            for k in 0..3 {
                let x = Quat::from_rotation_y(TAU * k as f32 / 3.) * X;
                let z = x.cross(Y);
                let h = pivot + 0.48 * x;
                let foot = tip + 0.14 * x;
                let elbow = delta_elbow(h, foot, x);
                s.ball(h, 0.08, BLUE);
                s.tube(h, elbow, 0.05, W);
                s.ball(elbow, 0.068, AMBER);
                if k == 0 {
                    s.label(elbow, "Elbow", AMBER, 41, -25);
                    s.label((elbow + foot) * 0.5, "Rod pair", GRAY_BLUE, 45, 18);
                }
                for d in [-0.046, 0.046] {
                    s.tube(elbow + z * d, foot + z * d, 0.016, GRAY_BLUE)
                }
            }
        }
        _ => return,
    }
    if !matches!(i, 7 | 13) {
        s.pedestal(base, 1.)
    }
    if i == 9 || i == 10 {
        s.label((pivot + tip) * 0.5, "Radial slide", AMBER, 38, -39);
    }
    s.ball(tip, 0.065, MINT);
    s.label(
        pivot,
        match i {
            8 => "X slide",
            9 => "Column",
            10 => "Pivot",
            11 | 12 => "Shoulder",
            13 => "Base",
            _ => "Joint",
        },
        BLUE,
        -48,
        -28,
    );
    s.label(
        tip,
        if i <= 7 { "Moving link" } else { "Tool" },
        MINT,
        30,
        30,
    );
}
const GRAY_BLUE: u32 = 0x91baff;
fn delta_elbow(hip: P, foot: P, radial: P) -> P {
    // The upper arm stays in the radial plane. Intersect its circle with
    // the lower rod sphere, choosing the outward elbow.
    let v = foot - hip;
    let projected = radial * v.dot(radial) + Y * v.y;
    let d = projected.length();
    let along = (v.length_squared() + 0.56_f32.powi(2) - 1.12_f32.powi(2)) / (2. * d);
    hip + projected.normalize() * along
        + (-v.y * radial + Y * v.dot(radial)) / d * (0.56_f32.powi(2) - along * along).sqrt()
}
#[test]
fn parallel_links_preserve_length() {
    for a in [-0.2, 0., 0.2] {
        for b in [0., 0.31] {
            for c in [-0.2, 0., 0.2] {
                for k in 0..3 {
                    let x = Quat::from_rotation_y(TAU * k as f32 / 3.) * X;
                    let hip = Y * 1.33 + x * 0.48;
                    let foot = P::new(a, b, c) + x * 0.14;
                    let e = delta_elbow(hip, foot, x);
                    assert!((hip.distance(e) - 0.56).abs() < 1e-5);
                    assert!((e.distance(foot) - 1.12).abs() < 1e-5);
                }
            }
        }
    }
}
#[test]
fn every_model_has_finite_vertices() {
    for i in 1..=17 {
        for value in [0., 0.5, 1.] {
            let mut l = Lab::default();
            l.enter(crate::lab::Page::Learn(i));
            l.demo = [value; 3];
            let mut s = Scene::default();
            scene(&mut s, i, &l);
            assert!(!s.data.is_empty() && s.data.len() % 27 == 0);
            assert!(s.data.iter().all(|x| x.is_finite()), "invalid demo {i}");
        }
    }
}
