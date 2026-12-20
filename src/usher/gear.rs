// Weapon meshes in camera coordinates. The bag uses the very same geometry.
use super::*;
use crate::story::Run;
use crate::surfaces::{Material, Tiles};
use crate::view::Frame;
use std::f32::consts::PI;
impl Figure {
    fn seam(&mut self, a: Vec3, b: Vec3, r: f32, c: u32) {
        self.limb(a, b, r, r, c)
    }
    fn quad_uv(&mut self, points: [Vec3; 4], c: u32, lo: Vec2, hi: Vec2) {
        self.face(points, c);
        for (v, uv) in self.mesh.vertices.iter_mut().rev().take(4).zip([
            vec2(lo.x, hi.y),
            hi,
            vec2(hi.x, lo.y),
            lo,
        ]) {
            v.uv = uv;
        }
    }
    fn tube(&mut self, o: Vec3, profile: &[(f32, f32)], color: u32) {
        for pair in profile.windows(2) {
            let [(z, r), (end, s)] = [pair[0], pair[1]];
            for i in 0..16 {
                let u = i as f32 / 16.;
                let v = u + 1. / 16.;
                let point =
                    |a: f32, d: f32, h: f32| o + vec3((a * TAU).cos() * h, (a * TAU).sin() * h, d);
                self.quad_uv(
                    [
                        point(u, z, r),
                        point(v, z, r),
                        point(v, end, s),
                        point(u, end, s),
                    ],
                    color,
                    vec2(u, z * 2.4),
                    vec2(v, end * 2.4),
                );
            }
        }
    }
    pub(super) fn launcher(&mut self, loaded: bool) {
        let o = Vec3::Y * 1.5;
        self.tube(
            o,
            &[
                (-0.39, 0.035),
                (-0.38, 0.043),
                (-0.32, 0.043),
                (-0.3, 0.037),
                (0.25, 0.037),
                (0.38, 0.089),
                (0.395, 0.089),
            ],
            0x46504a,
        );
        for z in [-0.384, -0.322, -0.257, -0.166, 0.19, 0.233] {
            self.tube(
                o,
                &[
                    (z - 0.003, 0.037),
                    (z, 0.047),
                    (z + 0.009, 0.047),
                    (z + 0.012, 0.037),
                ],
                0x828681,
            );
        }
        self.tube(o, &[(-0.391, 0.035), (-0.391, 0.)], INK);
        if loaded {
            self.tube(
                o,
                &[
                    (-0.694, 0.),
                    (-0.688, 0.013),
                    (-0.65, 0.015),
                    (-0.545, 0.072),
                    (-0.52, 0.072),
                    (-0.42, 0.032),
                    (-0.38, 0.032),
                ],
                0x91964c,
            );
            for z in [-0.545, -0.533] {
                self.tube(o, &[(z, 0.073), (z + 0.006, 0.073)], 0xe4c454);
            }
        }
        // Sight hood, red blade, hinge, notched elevation bar and guard.
        let p = |x, y, z| o + vec3(x, y, z);
        for side in [-1., 1.] {
            self.seam(
                p(side * 0.018, 0.03, -0.323),
                p(side * 0.018, 0.103, -0.323),
                0.005,
                0x6d786c,
            );
            self.seam(
                p(side * 0.018, 0.103, -0.323),
                p(0., 0.114, -0.323),
                0.005,
                0x858d80,
            );
            self.seam(
                p(side * 0.019, 0.026, -0.148),
                p(side * 0.019, 0.083, -0.148),
                0.007,
                0x59605d,
            );
            self.seam(
                p(side * 0.019, 0.081, -0.148),
                p(side * 0.007, 0.081, -0.148),
                0.005,
                0xadab92,
            );
        }
        self.seam(p(0., 0.042, -0.323), p(0., 0.083, -0.323), 0.004, 0xe08643);
        for j in 0..4 {
            let y = 0.045 + j as f32 * 0.008;
            self.seam(p(-0.02, y, -0.14), p(-0.011, y, -0.14), 0.0014, BONE);
        }
        for z in [-0.218, -0.048] {
            self.seam(p(0., -0.021, z), p(0., -0.143, z + 0.021), 0.023, 0x342324);
            for j in 0..6 {
                let d = j as f32 * 0.012;
                self.seam(
                    p(0., -0.056 - d, z + 0.01),
                    p(0., -0.061 - d, z + 0.01),
                    0.025,
                    0x75412a,
                );
            }
        }
        self.seam(p(0., -0.033, -0.115), p(0., -0.092, -0.099), 0.004, TRIM);
        self.seam(p(0., -0.092, -0.099), p(0., -0.092, -0.042), 0.004, TRIM);
    }
    pub(super) fn stock(&mut self) {
        let o = Vec3::Y * 1.5;
        self.tube(
            o,
            &[
                (-0.028, 0.04),
                (-0.018, 0.054),
                (0.16, 0.054),
                (0.18, 0.043),
            ],
            0xcc7440,
        );
        for z in [-0.013, 0.135] {
            self.tube(
                o,
                &[
                    (z, 0.054),
                    (z, 0.057),
                    (z + 0.013, 0.057),
                    (z + 0.013, 0.054),
                ],
                0x373b39,
            );
        }
        for side in [-1., 1.] {
            for j in -1..=1 {
                let a = j as f32 * 0.44;
                let p = o + vec3(side * 0.054 * a.sin(), 0.054 * a.cos(), 0.);
                self.seam(p, p + Vec3::Z * 0.135, 0.0012, 0x4f2d20);
            }
        }
    }
    pub(super) fn silk(&mut self, pull: f32) {
        let o = Vec3::Y * 1.5;
        for side in [-1., 1.] {
            let point = |u: f32, v: f32| {
                let width = 0.019 + 0.115 * (1. - v).powf(2.3);
                let wrinkle = 0.005 * (u * 13. + v * 3.).sin() * (1. - pull);
                o + vec3(
                    side * width * u,
                    0.042 - 0.122 * v - 0.014 * (1. - u) * (1. - pull),
                    0.018 + wrinkle + pull * (0.183 - 0.14 * u * u * (1. - v)) + 0.023 * v,
                )
            };
            for i in 0..10 {
                for j in 0..9 {
                    let a = i as f32 / 10.;
                    let b = a + 0.1;
                    let v = j as f32 / 9.;
                    let w = v + 1. / 9.;
                    let mut points = [point(a, v), point(b, v), point(b, w), point(a, w)];
                    if side > 0. {
                        points.reverse();
                    }
                    self.quad_uv(
                        points,
                        if j == 0 {
                            0x991e47
                        } else if i == 9 {
                            0xffdfce
                        } else {
                            0xf7acc1
                        },
                        vec2(a, v),
                        vec2(b, w),
                    );
                    if j == 0 {
                        self.seam(point(a, 0.), point(b, 0.), 0.003, 0xffead7);
                    }
                    if i == 9 {
                        self.seam(point(1., v), point(1., w), 0.003, 0x921e49);
                        let tip = point(1., (v + w) * 0.5) + Vec3::X * side * 0.008;
                        self.seam(point(1., v), tip, 0.0018, 0xffdfdf);
                        self.seam(tip, point(1., w), 0.0018, 0xffdfdf);
                    }
                }
            }
            let grip = Self::grip(side, pull);
            for i in [0., 0.09] {
                self.seam(point(1., i), grip - Vec3::Y * i * 0.113, 0.005, 0xffc3d0);
            }
            let knot = point(0., 0.12) + Vec3::Z * 0.007;
            let ear = knot + vec3(side * 0.026, 0.009, 0.005);
            self.seam(knot, ear, 0.005, 0xc01f48);
            self.seam(ear, knot + vec3(side * 0.019, -0.005, 0.), 0.005, 0x921c35);
            self.seam(
                knot,
                knot + vec3(side * 0.014, -0.028, 0.007),
                0.004,
                0x9b1b38,
            );
        }
    }
    fn grip(side: f32, pull: f32) -> Vec3 {
        vec3(side * (0.154 + 0.115 * pull), 1.54 + 0.013 * pull, 0.)
    }
}
pub fn hands(r: &Run, f: &Frame, tiles: &Tiles) {
    let heavy = r.kit.heavy;
    let pull = f.pull;
    let right = f.dir.cross(Vec3::Y).normalize_or_zero();
    let up = right.cross(f.dir);
    let recoil = f.flash * 0.042;
    let reload = if heavy && r.kit.loaded {
        (r.charge.min(1.5) * PI / 1.5).sin()
    } else {
        0.
    };
    let drift = if f.reduced {
        0.
    } else {
        0.003 * (f.time * 2.2).sin()
    };
    let offset = if heavy {
        vec3(0.249, -0.156 - 0.14 * reload, -0.414 + recoil)
    } else {
        vec3(0.057 - 0.04 * pull, -0.178 + 0.085 * pull - recoil, -0.599)
    };
    let rot = Quat::from_rotation_y(if heavy { 0.282 } else { -0.06 })
        * Quat::from_rotation_x(if heavy { 0.134 + recoil } else { 0. })
        * Quat::from_rotation_z(-0.62 * reload);
    let light = if r.lamp { 1. } else { 0.55 };
    let render = |mut figure: Figure, m: Material| {
        figure.mesh.texture = Some(tiles.get(m));
        for v in &mut figure.mesh.vertices {
            let q = rot * (v.position - 1.5 * Vec3::Y) + offset;
            // Compress depth so the foreground model cannot intersect the wall.
            v.position = f.eye + (right * q.x + up * (q.y + drift) - f.dir * q.z) * 0.24;
        }
        draw_mesh(&figure.mesh);
    };
    let mut model = Figure::prop(light);
    let mut arms = Figure::prop(light);
    if heavy {
        model.launcher(r.kit.loaded && reload < 0.7);
        render(model, Material::Metal);
        let mut wood = Figure::prop(light);
        wood.stock();
        render(wood, Material::Wood);
        arms.glove(vec3(-0.009, 1.4 - 0.068 * reload, -0.211), -1.);
        arms.glove(vec3(0.008, 1.4, -0.036), 1.);
    } else {
        model.silk(pull);
        render(model, Material::Fabric);
        for side in [-1., 1.] {
            arms.glove(Figure::grip(side, pull), side);
        }
    }
    render(arms, Material::Plain);
}
pub fn projectile(shot: crate::game::Shot, reduced: bool) {
    let mut f = Figure::prop(1.);
    let axis = shot.velocity.normalize();
    if !shot.heavy {
        spray(&mut f, shot, axis, reduced);
        draw_mesh(&f.mesh);
        return;
    }
    let hot = 0xff9d34;
    if shot.burst > 0. {
        let age = 0.42 - shot.burst;
        let radius = 1.65;
        for i in 0..if reduced { 7 } else { 24 } {
            let a = i as f32 * 2.4;
            let d = vec3(a.sin(), (a * 4.7).sin(), a.cos()).normalize();
            let pos = shot.pos + d * radius * (age * 4.).min(1.) - Vec3::Y * 3.6 * age * age;
            f.limb(
                pos,
                pos - d * shot.burst * 0.39,
                shot.burst * 0.037,
                0.,
                if i % 3 == 0 { 0xffdea7 } else { hot },
            );
        }
    } else {
        let p = shot.pos;
        f.limb(p - axis * 0.23, p, 0.062, 0.025, hot);
        f.limb(p - axis * 0.65, p - axis * 0.18, 0., 0.046, 0xffdfae);
    }
    draw_mesh(&f.mesh);
}

fn spray(f: &mut Figure, shot: crate::game::Shot, axis: Vec3, reduced: bool) {
    let x = axis.any_orthonormal_vector();
    let y = x.cross(axis);
    let radial = |a: f32| x * a.cos() + y * a.sin();
    let pearl = 0xffe6da;
    if shot.burst > 0. {
        let age = (0.42 - shot.burst).max(0.);
        for i in 0..if reduced { 8 } else { 28 } {
            let a = i as f32 * 2.4;
            let dir = radial(a) * (1.4 + 0.6 * a.sin()) - axis * (0.6 + 0.4 * (a * 4.).cos());
            let p = shot.pos + dir * age - Vec3::Y * 4.9 * age * age;
            f.limb(
                p,
                p + (dir - Vec3::Y * 9.8 * age) * 0.024,
                shot.burst * 0.012,
                shot.burst * 0.035,
                if i % 3 == 0 { pearl } else { 0xe2b5b3 },
            );
        }
        return;
    }
    if shot.stream(1.).distance_squared(shot.pos) < 0.00001 {
        return;
    }
    let n = if reduced { 8 } else { 16 };
    let width = |t: f32| (0.018 + 0.006 * (t * 18.).cos()) * (1. - t * 0.94);
    for i in 0..n {
        let t = i as f32 / n as f32;
        let u = (i + 1) as f32 / n as f32;
        f.limb(shot.stream(t), shot.stream(u), width(t), width(u), pearl);
        let offset = radial(i as f32 * 2.4) * t * 0.092 - Vec3::Y * t * t * 0.1;
        let p = shot.stream(t) + offset;
        f.limb(p - axis * 0.044, p, 0.002, 0.009, 0xfff6ea);
    }
}
