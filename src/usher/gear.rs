// Weapon meshes in camera coordinates. The bag uses the very same geometry.
use super::*;
use crate::story::Run;
use crate::surfaces::{Material, Tiles};
use crate::view::Frame;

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
    let pull = f.pull;
    let right = f.dir.cross(Vec3::Y).normalize_or_zero();
    let up = right.cross(f.dir);
    let recoil = f.flash * 0.042;
    let drift = if f.reduced {
        0.
    } else {
        0.003 * (f.time * 2.2).sin()
    };
    let offset = vec3(0.057 - 0.04 * pull, -0.178 + 0.085 * pull - recoil, -0.599);
    let rot = Quat::from_rotation_y(-0.06);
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
    model.silk(pull);
    render(model, Material::Fabric);
    for side in [-1., 1.] {
        arms.glove(Figure::grip(side, pull), side);
    }
    render(arms, Material::Plain);
}
pub fn projectile(shot: crate::game::Shot, reduced: bool) {
    let mut f = Figure::prop(1.);
    let axis = shot.velocity.normalize();
    spray(&mut f, shot, axis, reduced);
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
