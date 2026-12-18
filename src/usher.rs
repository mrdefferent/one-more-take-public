//! The usher. The exposed negative running through the mask is also the line of his jaw.
use macroquad::prelude::*;
use std::f32::consts::TAU;

const CLOTH: u32 = 0x522833;
const SHADOW: u32 = 0x291d29;
const PANTS: u32 = 0x272633;
const BOOT: u32 = 0x241d22;
const TRIM: u32 = 0xb08851;
const HIDE: u32 = 0xb7a194;
const BONE: u32 = 0xe5d7b8;
const STAIN: u32 = 0x6c1d22;
const INK: u32 = 0x100d15;
const FILM: u32 = 0x21171c;

struct Figure {
    mesh: Mesh,
    lit: bool,
}

impl Figure {
    fn face(&mut self, p: [Vec3; 4], pigment: u32) {
        let n = (p[1] - p[0]).cross(p[3] - p[0]).normalize_or_zero();
        let key = n.dot(vec3(-0.45, 0.63, 0.64)).max(0.);
        let rim = n.dot(vec3(0.82, 0.53, -0.22)).max(0.).powi(3);
        let mut light = if self.lit {
            vec3(1.0, 0.95, 0.85) * (0.56 + key * 0.8) + vec3(0.09, 0.14, 0.2) * rim
        } else {
            vec3(0.38, 0.42, 0.48) * (0.52 + key * 0.81) + vec3(0.22, 0.24, 0.31) * rim
        };
        if pigment == BONE {
            light = light.max(Vec3::splat(0.57));
        }
        let i = self.mesh.vertices.len() as u16;
        self.mesh.indices.extend([i, i + 1, i + 2, i, i + 2, i + 3]);
        let base = vec3(
            (pigment >> 16) as f32,
            ((pigment >> 8) & 255) as f32,
            (pigment & 255) as f32,
        );
        for point in p {
            let c = if pigment == 0xffeecc {
                base
            } else {
                base * light * (0.77 + 0.23 * point.y.clamp(0., 1.))
            };
            self.mesh.vertices.push(Vertex {
                position: point,
                color: [c.x as u8, c.y as u8, c.z as u8, 255],
                uv: Vec2::ZERO,
                normal: Vec4::ZERO,
            });
        }
    }

    // Loft between two ellipses. The half-step leaves a flat centre panel for the seams.
    fn band(&mut self, a: [Vec3; 3], b: [Vec3; 3], count: usize, c: u32) {
        let pair = |i: usize| {
            let (s, t) = ((i as f32 - 0.5) * TAU / count as f32).sin_cos();
            [a, b].map(|[o, x, z]| o + s * x + t * z)
        };
        let [mut p, mut q] = pair(0);
        for i in 1..=count {
            let [r, s] = pair(i);
            self.face([p, r, s, q], c);
            p = r;
            q = s;
        }
    }

    fn section(&mut self, a: Vec3, radius: Vec2, b: Vec3, end: Vec2, c: u32) {
        self.band(
            [a, Vec3::X * radius.x, Vec3::Z * radius.y],
            [b, Vec3::X * end.x, Vec3::Z * end.y],
            8,
            c,
        )
    }
    fn limb(&mut self, a: Vec3, b: Vec3, r: f32, s: f32, c: u32) {
        let u = (b - a).normalize_or_zero();
        let x = u.any_orthonormal_vector();
        let z = x.cross(u);
        self.band(
            [a, r * x, r * z],
            [b, s * x, s * z],
            if r > 0.045 { 7 } else { 5 },
            c,
        );
    }

    // Narrow strips twist just enough to read the individual perforations at close range.
    fn strip(&mut self, path: &[Vec3], width: f32) {
        for pair in path.windows(2) {
            let (a, b) = (pair[0], pair[1]);
            let edge = Vec3::X * width * 0.5;
            self.face([a - edge, a + edge, b + edge, b - edge], FILM);
            let cells = (a.distance(b) / 0.029).round().max(1.) as usize;
            for j in 0..cells {
                let p = a.lerp(b, (j as f32 + 0.23) / cells as f32) + Vec3::Z * 0.002;
                let q = a.lerp(b, (j as f32 + 0.61) / cells as f32) + Vec3::Z * 0.002;
                for d in [-1., 1.] {
                    let u = edge * d * 0.64;
                    let v = edge * d * 0.86;
                    self.face([p + u, p + v, q + v, q + u], 0xa98566);
                }
            }
        }
    }

    fn mask(&mut self, neck: Vec3, t: f32, angry: bool) {
        // A short sideways snap, a held stare, then a slow release.
        let start = (t * 0.32).fract();
        let twitch = (start * 38.).min(1.) * ((0.41 - start) * 4.8).clamp(0., 1.);
        let tilt = if angry {
            -0.23 + 0.11 * (t * 24.).sin()
        } else {
            0.12 - 0.68 * twitch
        };
        let yaw = if angry {
            0.09 * (t * 13.).sin()
        } else {
            0.32 * (t * 2.4).sin() - 0.13 * twitch
        };
        let rot = Quat::from_rotation_y(yaw)
            * Quat::from_rotation_z(tilt)
            * Quat::from_rotation_x(0.08 * (t * 3.).sin());
        let at = |x, y, z| neck + rot * vec3(x, y, z);
        let ring = |h, z, w, d| [at(0., h, z), rot * Vec3::X * w, rot * Vec3::Z * d];
        let jaw = if angry {
            0.042 + 0.018 * (t * 13.).sin()
        } else {
            0.013 * (t * 2.).sin()
        };
        let chin = ring(-0.097 - jaw, 0.062, 0.063, 0.066);
        let cheek = ring(0.057, 0.014, 0.147, 0.139);
        let brow = ring(0.158, 0.005, 0.145, 0.15);
        self.band(ring(-0.107 - jaw, 0.051, 0., 0.), chin, 10, 0x645446);
        self.band(chin, cheek, 10, 0xba9d85);
        self.band(cheek, brow, 10, 0xdac8ac);
        self.band(brow, ring(0.238, -0.022, 0.097, 0.092), 10, 0x604e49);
        // Sloping, short-peaked uniform cap and tarnished badge.
        let peak = ring(0.164, -0.006, 0.162, 0.169);
        let crown = ring(0.229, 0.004, 0.187, 0.181);
        self.band(peak, crown, 10, SHADOW);
        self.band(crown, ring(0.259, -0.006, 0.117, 0.099), 10, CLOTH);
        self.band(
            ring(0.259, -0.006, 0.117, 0.099),
            ring(0.267, 0., 0., 0.),
            10,
            CLOTH,
        );
        self.band(
            ring(0.172, -0.005, 0.167, 0.17),
            ring(0.182, -0.002, 0.170, 0.171),
            10,
            TRIM,
        );
        self.band(ring(0.145, 0.078, 0.144, 0.134), peak, 10, INK);
        self.band(
            ring(0.139, 0.078, 0., 0.),
            ring(0.145, 0.078, 0.144, 0.134),
            10,
            INK,
        );
        self.face(
            [
                at(-0.024, 0.209, 0.175),
                at(0., 0.184, 0.172),
                at(0.024, 0.209, 0.175),
                at(0., 0.236, 0.182),
            ],
            TRIM,
        );

        // Two halves of a blank plaster face pull away from the splice.
        for d in [-1., 1.] {
            let e = |x: f32, y, z| at(x * d, y, z);
            self.face(
                [
                    e(0.025, 0.119, 0.151),
                    e(0.085, 0.136, 0.151),
                    e(0.118, 0.084, 0.127),
                    e(0.067, 0.037, 0.157),
                ],
                INK,
            );
            self.face(
                [
                    e(0.041, 0.099, 0.155),
                    e(0.104, 0.082, 0.144),
                    e(0.065, -0.026, 0.139),
                    e(0.049, 0.032, 0.153),
                ],
                0x332225,
            );
            let crack = e(0.085, 0.049, 0.147);
            let split = e(0.083, 0.014, 0.136);
            self.limb(crack, split, 0.004, 0.003, 0x603f37);
            self.limb(split, e(0.062, -0.054, 0.124), 0.003, 0., STAIN);
            self.limb(split, e(0.089, 0.015, 0.107), 0.002, 0., INK);
            let x = 0.071 + 0.005 * (t * 3. + d).sin();
            let y = 0.091 + d * 0.004;
            self.face(
                [
                    e(x - 0.012, y, 0.16),
                    e(x, y - 0.009, 0.16),
                    e(x + 0.01, y, 0.16),
                    e(x, y + 0.012, 0.16),
                ],
                0xffeecc,
            );
            self.face(
                [
                    e(0., 0.145, 0.15),
                    e(0.024, 0.144, 0.15),
                    e(0.058, 0.003, 0.147),
                    e(0., -0.09 - jaw, 0.135),
                ],
                STAIN,
            );
            self.face(
                [
                    e(0., 0.088, 0.158),
                    e(0.019, 0.075, 0.158),
                    e(0.042, 0.004, 0.153),
                    e(0., -0.096 - jaw, 0.142),
                ],
                INK,
            );
            for i in 0..6 {
                let k = i as f32 / 6.;
                let x = 0.024 + (k * 3.1).sin() * 0.014;
                let y = 0.047 - (0.129 + jaw) * k;
                let inner = 0.007 + (i % 3) as f32 * 0.004;
                self.face(
                    [
                        e(x, y, 0.159),
                        e(x, y - 0.017, 0.157),
                        e(inner, y - 0.012, 0.164),
                        e(inner, y - 0.006, 0.164),
                    ],
                    BONE,
                );
            }
        }
        self.strip(
            &[
                at(0., -0.067 - jaw, 0.153),
                at(0., -0.155 - jaw, 0.168),
                at(0.033, -0.23 - jaw, 0.13),
                at(0.046 + 0.06 * (t * 6.).sin(), -0.32, 0.169),
            ],
            0.039,
        );
    }

    fn hand(&mut self, wrist: Vec3, d: f32, t: f32, grabbing: bool) {
        let v = if grabbing {
            vec3(-0.17 * d, 0.09, 0.98)
        } else {
            vec3(-0.13 * d, -0.94, 0.3)
        };
        let palm = wrist + v * 0.15;
        self.limb(wrist, palm, 0.047, 0.072, HIDE);
        self.limb(palm, palm + v * 0.036, 0.073, 0.0, HIDE);
        let outside = Vec3::X * d;
        let bend = if grabbing { -Vec3::Y } else { -Vec3::Z };
        let punch = d < 0.;
        for i in 0..4 {
            let spread = i as f32 - 1.5;
            let root = palm + outside * spread * 0.036;
            let l = if punch {
                0.54
            } else {
                1.0 - 0.09 * spread.abs()
            };
            let joint = root + (v * 0.143 + outside * spread * 0.038) * l;
            let tip =
                joint + l * (v * 0.087 + bend * (0.058 + 0.041 * (t * 7. + spread * 1.3).sin()));
            self.limb(root, joint, 0.019, 0.015, HIDE);
            self.limb(joint, tip, 0.016, 0.012, 0xb38a76);
            self.limb(tip, tip + l * (bend * 0.069 - v * 0.014), 0.012, 0.0, STAIN);
        }
        let thumb = wrist - outside * 0.103 + v * 0.082;
        self.limb(wrist, thumb, 0.032, 0.023, HIDE);
        self.limb(thumb, thumb + v * 0.086 + bend * 0.029, 0.023, 0.002, HIDE);
        if punch {
            let pivot = palm + outside * 0.178 + v * 0.042;
            let jaw = 0.035 + 0.025 * (t * 9.).cos();
            for side in [-1., 1.] {
                let back = palm - outside * 0.098 + v * (0.048 + 0.031 * side);
                let nose = pivot + outside * 0.155 + side * v * jaw;
                self.limb(back, pivot, 0.017, 0.026, 0x93765d);
                self.limb(pivot, nose, 0.026, 0.019, 0xb1ac91);
                self.limb(nose, nose - side * v * 0.032, 0.019, 0.014, STAIN);
            }
            self.limb(
                pivot + bend * 0.036,
                pivot - bend * 0.036,
                0.024,
                0.023,
                TRIM,
            );
        }
    }

    fn pose(&mut self, t: f32, angry: bool) {
        let pace = t * TAU * if angry { 1.9 } else { 0.75 };
        let (stride, swing) = pace.sin_cos();
        let run = if angry { 1. } else { 0. };
        let hip = vec3(
            0.047 * stride,
            1.053 - 0.093 * run + 0.041 * swing.abs(),
            -0.061,
        );
        let waist = hip + vec3(0., 0.248, 0.017);
        let chest = hip + vec3(-0.047 * stride, 0.713 - 0.08 * run, 0.145 + 0.168 * run);
        let neck = chest + vec3(0.034 * stride, 0.278 - 0.084 * run, 0.155 + 0.105 * run);
        for d in [-1., 1.] {
            let lift = (swing * d).max(0.);
            let foot = vec3(
                d * 0.164,
                0.098 + lift * (0.144 + 0.123 * run),
                stride * d * (0.308 + run * 0.176),
            );
            let leg = hip + vec3(d * 0.121, 0., stride * d * 0.051);
            let middle = (leg + foot) * 0.5;
            let knee = middle + vec3(d * 0.059, 0.017, 0.132 + lift * 0.159);
            self.limb(leg, knee - Vec3::Y * 0.032, 0.117, 0.083, PANTS);
            self.limb(knee + Vec3::Y * 0.05, foot, 0.092, 0.071, PANTS);
            self.limb(foot + Vec3::Y * 0.191, foot, 0.079, 0.082, BOOT);
            self.section(
                foot + vec3(0., -0.081, 0.069),
                Vec2::ZERO,
                foot + vec3(0., -0.079, 0.069),
                vec2(0.092, 0.173),
                INK,
            );
            self.section(
                foot + vec3(0., -0.079, 0.069),
                vec2(0.092, 0.173),
                foot + vec3(0., 0.015, 0.045),
                vec2(0.087, 0.156),
                BOOT,
            );
            self.section(
                foot + vec3(0., 0.015, 0.045),
                vec2(0.087, 0.156),
                foot + Vec3::Y * 0.072,
                vec2(0.078, 0.064),
                0x433038,
            );
        }
        let low = hip - Vec3::Y * 0.119;
        let wide = vec2(0.343, 0.194);
        let slim = vec2(0.19, 0.135);
        self.section(low, vec2(0.307, 0.245), waist, slim, SHADOW);
        self.section(waist, slim, chest, wide, CLOTH);
        self.section(
            chest,
            wide,
            chest + vec3(0., 0.117, 0.012),
            vec2(0.104, 0.114),
            SHADOW,
        );
        self.section(
            waist - Vec3::Y * 0.025,
            slim * 1.1,
            waist + Vec3::Y * 0.025,
            slim * 1.1,
            BOOT,
        );
        let clasp = waist + Vec3::Z * 0.147;
        let buckle = |x, y| clasp + vec3(x, y, 0.);
        self.face(
            [
                buckle(-0.044, -0.025),
                buckle(0.044, -0.025),
                buckle(0.044, 0.025),
                buckle(-0.044, 0.025),
            ],
            TRIM,
        );
        self.limb(clasp, clasp + Vec3::Z * 0.014, 0.017, 0., INK);
        self.limb(chest, neck, 0.099, 0.077, 0x83615a);
        for d in [-1., 1.] {
            let lapel = chest + vec3(d * 0.176, 0.055, 0.164);
            let point = chest.lerp(waist, 0.175) + vec3(d * 0.117, 0., 0.211);
            let tie = chest.lerp(waist, 0.565) + Vec3::Z * 0.156;
            let collar = chest + vec3(0., 0.047, 0.189);
            self.face([lapel, point, tie, collar], 0x32262a);
            self.face(
                [
                    lapel,
                    point,
                    point - Vec3::Z * 0.082,
                    lapel - Vec3::Z * 0.071,
                ],
                SHADOW,
            );
            self.face(
                [
                    lapel,
                    collar,
                    collar - Vec3::Z * 0.082,
                    lapel - Vec3::Z * 0.071,
                ],
                CLOTH,
            );
            self.limb(lapel, point, 0.013, 0.008, TRIM);
            self.limb(point, tie, 0.009, 0.007, TRIM);
            for i in 0..3 {
                let k = i as f32 * 0.143 + 0.531;
                let p = chest.lerp(waist, k) + vec3(d * 0.072, 0., 0.177 - k * 0.054);
                self.limb(p, p + Vec3::Z * 0.022, 0.017, 0., TRIM);
            }
            // Ragged coat tails pull backwards during the chase.
            for i in 0..4 {
                let u = i as f32;
                let a = low + vec3(d * (0.079 + u * 0.058), 0.036, 0.205 - u * 0.071);
                let edge = vec3(d * 0.055, 0., -0.076);
                let end = a + vec3(
                    d * 0.076,
                    -0.301 - 0.103 * (u + t * 3.).sin(),
                    -0.142 - 0.194 * run + 0.091 * stride * d,
                );
                self.face(
                    [a, a + edge, end + edge, end + Vec3::Y * 0.113],
                    if i % 2 == 0 { CLOTH } else { SHADOW },
                );
            }
            let shoulder =
                chest + vec3(d * 0.321, -d * (0.067 + 0.049 * swing), -d * stride * 0.072);
            self.limb(chest, shoulder, 0.111, 0.131, CLOTH);
            let reaching = angry && d > 0.;
            let elbow =
                shoulder + vec3(d * 0.158, -0.573 + 0.261 * run, -0.125 - 0.194 * stride * d);
            let wrist = if reaching {
                elbow + vec3(-0.192, 0.109 + 0.099 * swing, 0.664)
            } else {
                elbow + vec3(d * 0.027, -0.575 + 0.138 * run, 0.247 - 0.182 * stride * d)
            };
            self.limb(shoulder, elbow, 0.146, 0.08, CLOTH);
            // Discoloured seams and two rents parallel to the grain of the uniform.
            let cuff = |k: f32, x: f32| shoulder.lerp(elbow, k) + vec3(x, 0., 0.149 - 0.061 * k);
            for (k, x) in [(0.30, -0.019), (0.36, 0.01)] {
                self.face(
                    [
                        cuff(k, x),
                        cuff(k + 0.13, x - 0.014),
                        cuff(k + 0.29, x + 0.016),
                        cuff(k + 0.105, x + 0.009),
                    ],
                    INK,
                );
            }
            self.section(
                elbow - Vec3::Y * 0.075,
                vec2(0.063, 0.064),
                elbow + Vec3::Y * 0.04,
                vec2(0.086, 0.085),
                SHADOW,
            );
            self.section(
                elbow - Vec3::Y * 0.091,
                Vec2::ZERO,
                elbow - Vec3::Y * 0.075,
                vec2(0.063, 0.064),
                PANTS,
            );
            self.limb(
                shoulder - Vec3::Y * 0.084,
                shoulder + Vec3::Y * 0.086,
                0.151,
                0.114,
                CLOTH,
            );
            self.limb(
                shoulder + Vec3::Y * 0.085,
                shoulder + Vec3::Y * 0.1,
                0.115,
                0.106,
                TRIM,
            );
            self.limb(
                shoulder + Vec3::Y * 0.1,
                shoulder + Vec3::Y * 0.118,
                0.106,
                0.,
                SHADOW,
            );
            self.limb(elbow.lerp(shoulder, 0.09), wrist, 0.094, 0.057, SHADOW);
            for k in [0.09, 0.151] {
                self.limb(
                    wrist.lerp(elbow, k),
                    wrist.lerp(elbow, k + 0.029),
                    0.067,
                    0.067,
                    TRIM,
                );
            }
            self.hand(wrist, d, t, reaching);
        }
        let spool = chest + vec3(-0.217, 0.016, 0.187);
        self.limb(spool - Vec3::Z * 0.097, spool, 0.034, 0.029, BOOT);
        self.limb(spool, spool + Vec3::Z * 0.022, 0.025, 0., TRIM);
        self.strip(
            &[
                spool,
                spool + vec3(-0.011, -0.18, -0.019),
                spool + vec3(0.058, -0.317, 0.034),
                spool + vec3(0.011 + 0.062 * swing, -0.54, 0.082 * stride),
            ],
            0.057,
        );
        self.mask(neck, t, angry);
    }
}

fn model(pos: Vec3, yaw: f32, t: f32, aggressive: bool, lit: bool) -> Mesh {
    let mut figure = Figure {
        mesh: Mesh {
            vertices: Vec::with_capacity(3300),
            indices: Vec::with_capacity(4950),
            texture: None,
        },
        lit,
    };
    figure.pose(t, aggressive);
    let rot = Quat::from_rotation_y(yaw);
    for v in &mut figure.mesh.vertices {
        v.position = pos + rot * v.position;
    }
    figure.mesh
}

pub fn draw(pos: Vec3, yaw: f32, t: f32, aggressive: bool, lit: bool) {
    draw_mesh(&model(pos, yaw, t, aggressive, lit));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn animation_stays_grounded_and_fits_one_batch() {
        for run in [false, true] {
            for frame in 0..32 {
                let m = model(Vec3::ZERO, 0.73, frame as f32 * 0.073, run, frame % 2 == 0);
                assert!(m.vertices.len() < 9000);
                assert!(m
                    .indices
                    .iter()
                    .all(|&idx| (idx as usize) < m.vertices.len()));
                assert!(m
                    .vertices
                    .iter()
                    .all(|v| v.position.is_finite() && (0.0..2.5).contains(&v.position.y)));
                assert!(m.vertices.iter().any(|v| v.position.y < 0.02));
            }
        }
    }
}
