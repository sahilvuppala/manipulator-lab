use glam::{DVec2 as V, DVec3};
use manipulator_lab::robot::*;
use std::f64::consts::{FRAC_PI_2 as R, PI};
fn close(a: V, b: V) {
    assert!(a.distance(b) < 1e-8, "{a} ≠ {b}")
}
fn pair() -> Arm {
    Arm {
        l: V::ONE,
        mass: V::ONE,
        com: V::splat(0.5),
        inertia: V::splat(1. / 12.),
        ..Arm::default()
    }
}
#[test]
fn fk_cardinal_and_dh() {
    let a = pair();
    close(a.fk(V::ZERO), V::new(2., 0.));
    close(a.fk(V::new(R, -R)), V::ONE);
    let q = V::new(0.47, -1.25);
    let t = dh(q.x, 0., 1., 0.) * dh(q.y, 0., 1., 0.);
    close(t.w_axis.truncate().truncate(), a.fk(q));
    assert!(
        dh(R, 2., 1., R)
            .transform_point3(DVec3::Y)
            .distance(DVec3::new(0., 1., 3.))
            < 1e-10
    );
}
#[test]
fn branches_and_limits() {
    let mut a = pair();
    a.lo.y = 0.;
    let Ik::Pair([up, down]) = a.ik(V::ONE) else {
        panic!()
    };
    close(up.q, V::new(R, -R));
    close(down.q, V::new(0., R));
    assert!(!up.allowed && down.allowed);
    a.lo.x = 0.;
    let Ik::Pair([back, _]) = a.ik(V::new(-2., 0.)) else {
        panic!()
    };
    assert!(back.allowed);
    assert_eq!(back.q.x, PI);
}
#[test]
fn annulus_and_singularities() {
    let a = Arm::default();
    for p in [V::ZERO, V::new(2.201, 0.), V::NAN] {
        assert!(matches!(a.ik(p), Ik::Outside))
    }
    for p in [V::new(2.2, 0.), V::new(0., 0.2)] {
        let Ik::Pair(pair) = a.ik(p) else { panic!() };
        for s in pair {
            close(a.fk(s.q), p);
            assert!(a.jac(s.q).determinant().abs() < 1e-10);
        }
    }
    assert!(matches!(pair().ik(V::ZERO), Ik::Family));
}
#[test]
fn jacobian_finite_difference_and_ik_roundtrip() {
    let a = Arm::default();
    for i in -30..31 {
        for j in -30..31 {
            let q = V::new(i as f64, j as f64) / 10.;
            let v = V::new(-1.3, 1.7);
            close(
                a.jac(q) * v,
                (a.fk(q + 1e-6 * v) - a.fk(q - 1e-6 * v)) / 2e-6,
            );
            assert!((a.jac(q).determinant() - 1.2 * q.y.sin()).abs() < 1e-12);
            let Ik::Pair(b) = a.ik(a.fk(q)) else { panic!() };
            for s in b {
                close(a.fk(s.q), a.fk(q))
            }
        }
    }
}
#[test]
fn rods_and_point_payload() {
    let mut a = pair();
    let t = a.terms(Motion::default());
    close(t.mass.x_axis, V::new(8. / 3., 5. / 6.));
    close(t.mass.y_axis, V::new(5. / 6., 1. / 3.));
    close(t.gravity, V::new(19.62, 4.905));
    a.payload = 2.;
    let t = a.terms(Motion::default());
    close(t.gravity, V::new(58.86, 24.525));
    close(t.mass.x_axis, V::new(8. + 8. / 3., 4. + 5. / 6.));
}
#[test]
fn velocity_coupling_and_inverse() {
    let s = Motion {
        q: V::new(0., R),
        v: V::new(2., 3.),
    };
    let t = pair().terms(s);
    close(t.velocity, V::new(-10.5, 2.));
    close(t.gravity, V::new(14.715, 0.));
    let acc = V::new(1., -2.);
    let tau = t.torque(acc);
    close(tau, t.mass * acc + t.velocity + t.gravity);
    close(t.acceleration(tau), acc);
}
#[test]
fn static_gravity_compensation() {
    let a = Arm::default();
    let mut s = Motion {
        q: V::new(0.8, -0.9),
        v: V::ZERO,
    };
    let tau = a.terms(s).gravity;
    for _ in 0..4800 {
        s = a.step(s, tau).unwrap()
    }
    close(s.v, V::ZERO);
    close(s.q, V::new(0.8, -0.9));
}
#[test]
fn conservative_free_swing() {
    let a = Arm::default();
    let mut s = Motion {
        q: V::new(-1.2, 0.5),
        v: V::new(0., 0.5),
    };
    let energy = a.energy(s);
    for _ in 0..24000 {
        s = a.step(s, V::ZERO).unwrap();
        assert!((a.energy(s) - energy).abs() < 1e-6);
    }
}
#[test]
fn invalid_and_stops() {
    let a = pair();
    for b in [
        Arm {
            gravity: f64::NAN,
            ..a
        },
        Arm {
            com: V::splat(2.),
            ..a
        },
        Arm { mass: V::ZERO, ..a },
        Arm { lo: a.hi, ..a },
        Arm {
            inertia: -V::ONE,
            ..a
        },
        Arm { payload: -1., ..a },
        Arm { l: V::ZERO, ..a },
    ] {
        assert!(b.validate().is_err())
    }
    assert!(a.step(Motion { q: a.hi, v: V::ONE }, V::ZERO).is_err());
}

#[test]
fn independent_newton_euler_matches_mass_matrix() {
    let arm = Arm {
        mass: V::new(0.8, 2.1),
        inertia: V::new(0.09, 0.04),
        payload: 1.7,
        com: V::new(0.17, 0.62),
        ..Arm::default()
    };
    for i in -20..=20 {
        for j in -20..=20 {
            let v = V::new(i as f64, j as f64) / 5.;
            let s = Motion {
                q: v * 0.7,
                v: v.perp(),
            };
            let a = v * 1.4 + V::new(2., 0.5);
            let (tau, _) = arm.newton_euler(s, a);
            close(tau, arm.terms(s).torque(a));
        }
    }
}
#[test]
fn longer_distal_link_points_back_at_inner_boundary() {
    let a = Arm {
        l: V::new(0.75, 1.25),
        ..pair()
    };
    let Ik::Pair(solutions) = a.ik(V::X * 0.5) else {
        panic!()
    };
    for s in solutions {
        close(s.q.abs(), V::splat(PI));
        close(a.fk(s.q), V::X * 0.5);
        close(a.jac(s.q).x_axis, V::Y * 0.5);
        close(a.jac(s.q).y_axis, V::Y * 1.25);
    }
}
#[test]
fn payload_matches_jacobian_force_and_inertia() {
    let a = pair();
    let loaded = Arm { payload: 2., ..a };
    let s = Motion {
        q: V::new(-R, R),
        v: V::ZERO,
    };
    let j = a.jac(s.q);
    let delta = loaded.terms(s).mass - a.terms(s).mass;
    let expected = loaded.payload * j.transpose() * j;
    close(delta.x_axis, expected.x_axis);
    close(delta.y_axis, expected.y_axis);
    close(
        loaded.terms(s).gravity - a.terms(s).gravity,
        j.transpose() * (V::Y * loaded.payload * a.gravity),
    );
}
#[test]
fn excessive_drive_stops_the_step() {
    assert!(pair()
        .step(Motion::default(), V::Y * 1e5)
        .unwrap_err()
        .contains("Speed"));
}
#[test]
fn folded_neighbourhood() {
    for eps in [1e-4, 1e-8, 1e-10] {
        let p = V::new(eps, -eps);
        let Ik::Pair(b) = pair().ik(p) else { panic!() };
        for sol in b {
            assert!(pair().fk(sol.q).distance(p) < 1e-12)
        }
    }
}
