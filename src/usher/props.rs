use super::*;

impl Figure {
    pub(super) fn prop(light: f32) -> Self {
        Self {
            mesh: Mesh {
                vertices: Vec::with_capacity(1600),
                indices: Vec::with_capacity(2400),
                texture: None,
            },
            illumination: light,
        }
    }
    fn rod(&mut self, a: Vec3, b: Vec3, r: f32, c: u32) {
        self.limb(a, b, r, r, c)
    }
    pub(super) fn glove(&mut self, p: Vec3, side: f32) {
        let cuff = p + vec3(0.044 * side, -0.055, 0.09);
        self.limb(
            cuff + vec3(side * 0.13, -0.115, 0.18),
            cuff,
            0.069,
            0.047,
            0x393b40,
        );
        self.rod(cuff, cuff + vec3(0., 0.009, -0.018), 0.046, 0x191b20);
        self.limb(cuff, p, 0.031, 0.039, 0xc48d6a);
        for i in 0..4 {
            let a = p + vec3(side * 0.018, 0.028 - i as f32 * 0.015, -0.014);
            let b = a + vec3(-side * 0.044, 0., -0.012);
            self.rod(a, b, 0.009, 0xd49f80);
            self.limb(
                b,
                b + vec3(-side * 0.006, -0.003, 0.027),
                0.009,
                0.007,
                0xaf735a,
            );
        }
        self.limb(
            p + vec3(-side * 0.02, 0., 0.024),
            p + vec3(-side * 0.038, 0.031, 0.),
            0.015,
            0.01,
            0xe4ad85,
        );
    }
    fn item(&mut self, id: usize) {
        let o = vec3(0., 1.5, 0.);
        match id {
            4 => self.silk(0.13),
            5 => {
                self.launcher(true);
                self.stock();
            }
            1 => {
                for d in [-0.04, 0.04] {
                    let a = o + Vec3::X * d;
                    self.rod(a, a - Vec3::Y * 0.14, 0.011, TRIM);
                    self.rod(a - Vec3::Y * 0.12, a + vec3(0.033, -0.12, 0.), 0.009, TRIM);
                    for j in 0..12 {
                        let loop_at = |n: f32| {
                            a + vec3((n * TAU / 12.).cos(), 1. + (n * TAU / 12.).sin(), 0.) * 0.032
                        };
                        self.rod(loop_at(j as f32), loop_at(j as f32 + 1.), 0.006, TRIM);
                    }
                }
            }
            2 | 6 | 7 => {
                let radius = if id == 2 { 0.121 } else { 0.052 };
                let color = match id {
                    2 => 0x777068,
                    6 => 0xede2c9,
                    _ => 0x77442b,
                };
                self.rod(o - Vec3::Y * 0.077, o + Vec3::Y * 0.047, radius, color);
                self.limb(o + Vec3::Y * 0.047, o + Vec3::Y * 0.061, radius, 0., color);
                self.rod(o + Vec3::Y * 0.062, o + Vec3::Y * 0.079, 0.027, INK);
                self.rod(
                    o - Vec3::Y * 0.034,
                    o + Vec3::Y * 0.004,
                    radius + 0.001,
                    if id == 6 { 0xae293b } else { BONE },
                );
            }
            _ => {
                for z in [-0.003, 0.003] {
                    let p = |x, y| o + vec3(x, y, z);
                    self.face(
                        [
                            p(-0.14, -0.077),
                            p(0.14, -0.077),
                            p(0.14, 0.077),
                            p(-0.14, 0.077),
                        ],
                        BONE,
                    );
                    for y in [-0.05, 0.05] {
                        self.rod(p(-0.13, y), p(0.13, y), 0.004, CLOTH);
                    }
                    if id == 3 {
                        for x in [-0.05, 0.05] {
                            self.limb(p(x, -0.05), p(x, 0.021), 0.043, 0.021, INK);
                            self.rod(p(x, 0.016), p(x, 0.041), 0.02, SHADOW);
                        }
                    }
                }
            }
        }
    }
}
pub fn preview(id: usize, center: Vec2, scale: f32, t: f32) {
    let mut f = Figure::prop(1.);
    f.item(id);
    let rot = Quat::from_rotation_x(0.35) * Quat::from_rotation_y(t);
    let size = if id == 5 { 134. } else { 373. } * scale;
    let mut faces: Vec<_> = f
        .mesh
        .indices
        .as_chunks::<3>()
        .0
        .iter()
        .map(|tri| {
            let p = tri.map(|i| {
                rot * (f.mesh.vertices[i as usize].position
                    - vec3(0., 1.5, if id == 5 { -0.18 } else { 0. }))
            });
            (
                p.iter().map(|q| q.z).sum::<f32>(),
                p.map(|q| center + vec2(q.x, -q.y) * size),
                Color::from_rgba(
                    f.mesh.vertices[tri[0] as usize].color[0],
                    f.mesh.vertices[tri[0] as usize].color[1],
                    f.mesh.vertices[tri[0] as usize].color[2],
                    255,
                ),
            )
        })
        .collect();
    faces.sort_unstable_by(|a, b| a.0.total_cmp(&b.0));
    for (_, [a, b, c], color) in faces {
        draw_triangle(a, b, c, color);
    }
}
pub fn visitor(id: usize, p: Vec2, eye: Vec3, t: f32, light: f32) {
    let mut f = Figure::prop(light);
    let drift = (t * 2.2).sin() * 0.045;
    let head = vec3(drift, if id == 0 { 1.87 } else { 1.08 } + drift, 0.14);
    let hip = vec3(0., if id == 0 { 0.93 } else { 0.55 }, -0.12);
    f.limb(hip, head, 0.081, 0.133, INK);
    for side in [-1., 1.] {
        if id == 0 {
            f.limb(
                hip + Vec3::X * side * 0.08,
                vec3(side * 0.15, 0., 0.),
                0.057,
                0.013,
                SHADOW,
            );
            for i in 0..7 {
                let j = i as f32;
                let a = head + vec3(side * 0.105, -0.06, -0.033 * j);
                let b = hip
                    + vec3(
                        side * (0.18 + j * 0.025),
                        -0.46 + 0.13 * (j + t).sin(),
                        -0.047 * j,
                    );
                f.face(
                    [a, a + Vec3::X * side * 0.079, b + Vec3::X * side * 0.093, b],
                    if i % 2 == 0 { 0x48403f } else { 0x362a30 },
                );
            }
        } else {
            for j in 0..4 {
                let phase = t * 7. + j as f32 * 2.4 + side;
                let knee = hip
                    + vec3(
                        side * 0.57,
                        0.38 + phase.sin() * 0.09,
                        0.52 - j as f32 * 0.28,
                    );
                let tip = vec3(
                    side * 0.74,
                    0.03 + 0.09 * phase.sin().max(0.),
                    knee.z + 0.21 * phase.cos(),
                );
                f.limb(hip, knee, 0.059, 0.023, HIDE);
                f.limb(knee, tip, 0.032, 0.006, STAIN);
            }
        }
        for i in 0..3 {
            let a = head - Vec3::Y * (0.21 + i as f32 * 0.11);
            let b = a + vec3(side * (0.39 + 0.06 * i as f32), -0.17, 0.12);
            let c = b + vec3(-side * 0.17, -0.38 + 0.13 * (t * 3. + i as f32).sin(), 0.25);
            f.limb(a, b, 0.044, 0.023, CLOTH);
            f.limb(b, c, 0.033, 0.013, HIDE);
            for k in -1..2 {
                f.limb(
                    c,
                    c + vec3(k as f32 * 0.039, -0.14, 0.06),
                    0.009,
                    0.002,
                    BONE,
                );
            }
        }
    }
    f.section(
        head - Vec3::Y * 0.16,
        vec2(0.071, 0.084),
        head + Vec3::Y * 0.13,
        vec2(0.15, 0.133),
        BONE,
    );
    f.section(
        head + Vec3::Y * 0.13,
        vec2(0.15, 0.133),
        head + Vec3::Y * 0.187,
        Vec2::ZERO,
        INK,
    );
    for j in 0..6 {
        let a = head + vec3(0., 0.086 - j as f32 * 0.033, 0.132 - j as f32 * 0.005);
        f.rod(a - Vec3::X * 0.075, a + Vec3::X * 0.075, 0.012, INK);
    }
    let d = eye.xz() - p;
    let rot = Quat::from_rotation_y(d.x.atan2(d.y));
    for v in &mut f.mesh.vertices {
        v.position = vec3(p.x, 0., p.y) + rot * v.position;
    }
    draw_mesh(&f.mesh);
}
