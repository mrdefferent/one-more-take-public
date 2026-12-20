//! The usher. The exposed negative running through the mask is also the line of his jaw.
use macroquad::prelude::*;
use std::f32::consts::TAU;

const CLOTH: u32 = 0x43272c;
const SHADOW: u32 = 0x211a22;
const PANTS: u32 = 0x202128;
const BOOT: u32 = 0x241d22;
const TRIM: u32 = 0x846949;
const HIDE: u32 = 0x9a887d;
const BONE: u32 = 0xb29e82;
const STAIN: u32 = 0x4c2523;
const INK: u32 = 0x0b080c;
const FILM: u32 = 0x1a151a;

struct Figure {
    mesh: Mesh,
    illumination: f32,
}

impl Figure {
    fn face(&mut self, p: [Vec3; 4], pigment: u32) {
        let n = (p[1] - p[0]).cross(p[3] - p[0]).normalize_or_zero();
        let key = n.dot(vec3(-0.35, 0.32, 0.86)).max(0.);
        let rim = n.dot(vec3(0.76, 0.57, -0.28)).max(0.).powi(4);
        // The pale mask and even the reflection in the eye go dark with the torch.
        let spill = vec3(0.034, 0.049, 0.065) * (0.8 + 0.6 * n.y);
        let light = spill
            + vec3(0.041, 0.063, 0.074) * rim
            + self.illumination * vec3(0.96, 0.946, 0.84) * (0.24 + 0.82 * key);
        let i = self.mesh.vertices.len() as u16;
        self.mesh.indices.extend([i, i + 1, i + 2, i, i + 2, i + 3]);
        let base = vec3(
            (pigment >> 16) as f32,
            ((pigment >> 8) & 255) as f32,
            (pigment & 255) as f32,
        );
        for point in p {
            let c = base * light * (0.62 + 0.38 * point.y.clamp(0., 1.));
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

    fn mask(&mut self, neck: Vec3, t: f32, pursuit: f32, grip: f32) {
        // The head turns quickly to listen, then hangs still. During a chase
        // the shoulders keep moving while the face stays level with the player.
        let start = (t * 0.171).fract();
        let listen = (start * 54.).min(1.) * ((0.51 - start) * 3.9).clamp(0., 1.);
        let split = ((grip - 0.45) * 4.).clamp(0., 1.);
        let tilt = -0.09 - 0.39 * split - (1. - pursuit) * 0.29 * listen;
        let yaw = (1. - pursuit) * (0.36 * (t * 1.47).sin() - 0.39 * listen);
        let nod = 0.29 - 0.19 * pursuit + 0.064 * (t * 2.1).sin() - 0.17 * listen;
        let rot =
            Quat::from_rotation_y(yaw) * Quat::from_rotation_z(tilt) * Quat::from_rotation_x(nod);
        let at = |x, y, z| neck + rot * vec3(x, y, z);
        let ring = |h, z, w, d| [at(0., h, z), rot * Vec3::X * w, rot * Vec3::Z * d];
        let jaw = 0.005 + 0.108 * split + 0.018 * pursuit + 0.006 * (t * 3.3).sin();
        let chin = ring(-0.099 - jaw, 0.04, 0.084, 0.08);
        let cheek = ring(0.039, 0.012, 0.127, 0.139);
        let brow = ring(0.158, 0.005, 0.132, 0.15);
        self.band(ring(-0.107 - jaw, 0.051, 0., 0.), chin, 10, 0x645446);
        self.band(chin, cheek, 10, 0x927f6e);
        self.band(cheek, brow, 10, 0x635750);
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

        // The cap shades a single open socket. The other side is painted over.
        for d in [-1., 1.] {
            let e = |x: f32, y, z| at(x * d, y, z);
            // Keep the same outward-facing winding across the mirrored halves.
            let panel = |mut p: [Vec3; 4]| {
                if d < 0. {
                    p.reverse();
                }
                p
            };
            let temple = e(0.114, 0.067, 0.109);
            let lip = e(0.082, -0.031, 0.131);
            let cheek = e(0.056, 0.039, 0.161);
            let hinge = e(0.081, -0.057 - jaw, 0.093);
            let edge = e(0.027 - d * 0.009, -0.093 - jaw, 0.128);
            let socket = e(0.019, 0.074, 0.164);
            self.face(panel([cheek, temple, e(0.105, 0.132, 0.137), socket]), INK);
            self.face(panel([lip, e(0.11, 0.01, 0.092), temple, cheek]), 0xbaa98d);
            self.face(panel([hinge, lip, cheek, e(0.04, -0.04, 0.147)]), 0x908073);
            self.face(panel([edge, hinge, lip, e(0.04, -0.04, 0.147)]), 0xb6a58b);
            self.face(
                panel([e(0.019, -0.003, 0.158), cheek, socket, e(0., 0.083, 0.165)]),
                0x847265,
            );
            let ridge = e(0.054, 0.102 + 0.011 * d, 0.161);
            self.face(
                panel([socket, ridge, e(0.112, 0.12, 0.139), e(0., 0.153, 0.158)]),
                0x52433d,
            );
            // Deep hollow orbit, porcelain rim and an off-centre, recessed iris.
            let orbit = |y: f32, w: f32, h: f32, z: f32| {
                [e(0.061, y, z), rot * Vec3::X * w, rot * Vec3::Y * h]
            };
            let y = 0.079 + d * 0.009;
            self.band(
                orbit(y, 0.051, 0.033, 0.153),
                orbit(y, 0.039, 0.025, 0.171),
                12,
                0x664939,
            );
            self.band(
                orbit(y, 0.039, 0.025, 0.171),
                orbit(y, 0., 0., 0.172),
                12,
                INK,
            );
            self.band(
                orbit(y, 0.012, 0.012 + split * 0.006, 0.173),
                orbit(y, 0., 0., 0.177),
                10,
                0xb8ab93,
            );
            self.band(
                orbit(y, 0.006, 0.011, 0.178),
                orbit(y, 0., 0., 0.18),
                8,
                INK,
            );
            for k in 0..3 {
                let x = 0.037 + k as f32 * 0.018;
                self.limb(
                    e(x, y - 0.018, 0.165),
                    e(x + 0.009, -0.004 - k as f32 * 0.012, 0.157),
                    0.002,
                    0.0002,
                    STAIN,
                );
            }
            // Porcelain scales lift away from the split, revealing a second row of teeth.
            for k in 0..5 {
                let u = k as f32 * 0.02;
                let start = e(0.051 + 0.012 * (k as f32).sin(), 0.036 - u, 0.166);
                let end = e(
                    0.117 + split * 0.041,
                    0.046 - u + split * (0.053 - u),
                    0.113 + 0.09 * split,
                );
                self.face(
                    panel([
                        start,
                        end,
                        end - rot * Vec3::Y * 0.016,
                        start - rot * Vec3::Y * 0.019,
                    ]),
                    if k % 2 == 0 { BONE } else { HIDE },
                );
                if split > 0.02 {
                    self.limb(
                        start,
                        start + rot * vec3(-d * 0.042, -0.026, 0.037) * split,
                        0.009,
                        0.,
                        0xe7d5ad,
                    );
                }
            }
            let fracture = e(0.079, 0.015, 0.148);
            self.limb(cheek, fracture, 0.004, 0.002, 0x533834);
            self.limb(fracture, e(0.065, -0.065, 0.126), 0.003, 0., STAIN);
            self.limb(fracture, e(0.095, 0.016, 0.113), 0.0018, 0., INK);
            // A narrow vertical wound widens on the inhale.
            let w = 0.027 + jaw * 0.64;
            self.face(
                panel([
                    edge,
                    e(w + 0.009, -0.045, 0.155),
                    cheek,
                    e(0.001, 0.011, 0.163),
                ]),
                STAIN,
            );
            self.face(
                panel([
                    e(0., -0.11 - jaw, 0.142),
                    e(w, -0.037, 0.16),
                    e(0.017, 0.006, 0.162),
                    e(0., 0.026, 0.165),
                ]),
                INK,
            );
            for i in 0..8 {
                let y = -0.013 - i as f32 * (0.010 + 0.006 * split) + d * 0.003;
                let x = w * (0.81 - 0.058 * i as f32);
                self.face(
                    panel([
                        e(x - 0.016 - 0.008 * (i as f32 * 2.).sin(), y - 0.009, 0.166),
                        e(x, y - 0.007, 0.163),
                        e(x, y + 0.002, 0.163),
                        e(x - 0.004, y, 0.166),
                    ]),
                    BONE,
                );
            }
        }
        self.strip(
            &[
                at(0., -0.052 - jaw, 0.165),
                at(0., -0.139 - jaw, 0.165),
                at(0.016, -0.217 - jaw, 0.148),
                at(0.017 + 0.022 * (t * 3.).sin(), -0.294, 0.163),
            ],
            0.028,
        );
    }

    fn hand(&mut self, wrist: Vec3, d: f32, t: f32, reach: f32) {
        let angle = 0.23 + 1.35 * reach;
        let v = vec3(-0.13 * d, -angle.cos(), angle.sin());
        let palm = wrist + v * 0.15;
        self.limb(wrist, palm, 0.042, 0.063, HIDE);
        self.limb(palm, palm + v * 0.036, 0.064, 0.0, HIDE);
        let outside = Vec3::X * d;
        let bend = vec3(0., -angle.sin(), -angle.cos());
        let punch = d < 0.;
        for i in 0..4 {
            let spread = i as f32 - 1.5;
            let root = palm + outside * spread * 0.036;
            let l = if punch {
                0.54
            } else {
                1.0 - 0.09 * spread.abs()
            };
            let joint = root + (v * 0.124 + outside * spread * (0.016 + reach * 0.018)) * l;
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
            let jaw = 0.018 + 0.042 * ((t * 2.9).cos().max(0.)).powi(3);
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

    fn pose(&mut self, t: f32, motion: &Motion) {
        let run = motion.pursuit;
        let (stride, swing) = motion.phase.sin_cos();
        let stride = stride * motion.walk;
        let swing = swing * motion.walk;
        // The shoulders roll in opposition to the hips. Let the crooked
        // spine stretch before the arm comes forward, without a pose pop.
        let breath = 0.012 * (t * 2.3).sin();
        let hip = vec3(
            0.026 * stride,
            1.053 - 0.057 * run + 0.039 * stride.abs(),
            -0.068,
        );
        let waist = hip + vec3(0.021, 0.248, 0.017);
        let chest = hip
            + vec3(
                -0.062 - 0.039 * stride,
                0.689 - 0.087 * run + breath,
                0.12 + 0.123 * run,
            );
        let neck = chest + vec3(-0.041, 0.25 - 0.092 * run, 0.184 + 0.045 * run + breath);
        for d in [-1., 1.] {
            let lift = (swing * d).max(0.);
            let foot = vec3(
                d * 0.135,
                0.098 + lift * (0.121 + 0.102 * run),
                stride * d * (0.329 + run * 0.098),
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
        let wide = vec2(0.286, 0.189);
        let slim = vec2(0.201, 0.144);
        self.section(low, vec2(0.263, 0.217), waist, slim, SHADOW);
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
        self.limb(chest, neck, 0.105, 0.079, 0x70554a);
        self.limb(chest, chest.lerp(neck, 0.63), 0.125, 0.117, SHADOW);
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
            // Share the eight-sided waist profile so the hem stays stitched
            // to the hips from every view, even when the coat flares.
            let panel = |i: usize| {
                let angle = (i as f32 + 0.5) * TAU / 8.;
                let (x, z) = angle.sin_cos();
                let seam = low + vec3(d * x * 0.263, 0., z * 0.217);
                let flutter = (t * 2.4 + angle).sin() * (0.018 + 0.032 * run);
                let drop = [0.04, 0.295, 0.421, 0.392][i];
                let hem = seam
                    + vec3(
                        d * x * (0.043 + flutter),
                        -drop + 0.019 * d * swing,
                        d * stride * 0.131 * x + z * 0.047 - 0.32 * run * drop,
                    );
                (seam, hem)
            };
            let mut prev = panel(0);
            for i in 1..=3 {
                let next = panel(i);
                self.face([prev.0, prev.1, next.1, next.0], SHADOW);
                self.limb(prev.0, prev.1, 0.009, 0.005, BOOT);
                prev = next;
            }
            let back = panel(3);
            let split = low - Vec3::Z * (0.217 * (TAU / 16.).cos());
            self.face(
                [
                    back.0,
                    back.1,
                    split + vec3(d * 0.039, -0.387, -0.062 - 0.14 * run),
                    split,
                ],
                SHADOW,
            );
            let shoulder =
                chest + vec3(d * 0.273, -d * (0.075 + 0.022 * swing), -d * stride * 0.079);
            self.limb(chest, shoulder, 0.118, 0.103, CLOTH);
            let reach = if d > 0. { run * run } else { 0. };
            let elbow = shoulder
                + vec3(
                    d * (0.111 + 0.055 * reach),
                    -0.53 + 0.12 * run + 0.049 * reach,
                    -0.085 - 0.159 * stride * d + 0.171 * reach,
                );
            let wrist_angle = 0.28 - 0.32 * stride * d + 1.37 * reach;
            let wrist = elbow
                + vec3(
                    d * 0.025 - 0.167 * reach,
                    -0.576 * wrist_angle.cos(),
                    0.57 * wrist_angle.sin(),
                );
            let k = motion.grip;
            let elbow = elbow.lerp(vec3(d * 0.42, 1.31, 0.46), k);
            let wrist = wrist.lerp(vec3(d * 0.28 - 0.10, 1.76, 0.47), k);
            let reach = reach + (1. - reach) * k;
            self.limb(shoulder, elbow, 0.115, 0.078, CLOTH);
            // Discoloured seams and two rents parallel to the grain of the uniform.
            let cuff = |k: f32, x: f32| shoulder.lerp(elbow, k) + vec3(x, 0., 0.119 - 0.036 * k);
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
                0.125,
                0.099,
                CLOTH,
            );
            self.limb(
                shoulder + Vec3::Y * 0.085,
                shoulder + Vec3::Y * 0.1,
                0.101,
                0.095,
                TRIM,
            );
            self.limb(
                shoulder + Vec3::Y * 0.1,
                shoulder + Vec3::Y * 0.118,
                0.095,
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
            self.hand(wrist, d, t, reach);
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
        self.mask(neck, t, run, motion.grip);
    }
}

/// The stride clock is driven by distance, including during a search.
/// Head and hand animation still run when the patrol stops to listen.
#[derive(Default)]
pub struct Motion {
    last: Option<(Vec3, f32)>,
    grip: f32,
    phase: f32,
    walk: f32,
    pursuit: f32,
}

impl Motion {
    fn advance(&mut self, pos: Vec3, t: f32, chase: bool) {
        let Some((prev, then)) = self.last.replace((pos, t)) else {
            return;
        };
        let dt = t - then;
        let step = pos.distance(prev);
        if dt < 0. || step > 0.72 {
            // Reload, or a change of scene.
            *self = Self {
                last: Some((pos, t)),
                ..Default::default()
            };
            return;
        }
        let blend = 1. - (-dt * 10.).exp();
        self.walk += (f32::from(step > 0.0001) - self.walk) * blend;
        self.pursuit += (f32::from(chase) - self.pursuit) * blend;
        self.phase = (self.phase + step * TAU / (1.52 + 0.49 * self.pursuit)) % TAU;
    }

    fn model(&self, pos: Vec3, yaw: f32, t: f32, illumination: f32) -> Mesh {
        let mut figure = Figure {
            mesh: Mesh {
                vertices: Vec::with_capacity(4800),
                indices: Vec::with_capacity(7200),
                texture: None,
            },
            illumination: illumination.clamp(0., 1.),
        };
        figure.pose(t, self);
        let rot = Quat::from_rotation_y(yaw);
        for v in &mut figure.mesh.vertices {
            v.position = pos + rot * v.position;
        }
        figure.mesh
    }

    pub fn grab(&mut self, grip: Option<f32>) {
        self.grip = grip.unwrap_or(0.);
        if grip.is_some() {
            self.walk = 0.;
            self.pursuit = 1.;
        }
    }
    pub fn draw(&mut self, pos: Vec3, yaw: f32, t: f32, chase: bool, illumination: f32) {
        if self.grip == 0. {
            self.advance(pos, t, chase);
        }
        draw_mesh(&self.model(pos, yaw, t, illumination));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn animation_stays_grounded_and_fits_one_batch() {
        for run in [false, true] {
            let mut motion = Motion::default();
            for frame in 0..80 {
                let t = frame as f32 * 0.073;
                motion.advance(Vec3::Z * t * if run { 3.45 } else { 1.54 }, t, run);
                let m = motion.model(Vec3::ZERO, 0.73, t, 1.);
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

    #[test]
    fn a_stationary_usher_listens_without_marching() {
        let mut motion = Motion::default();
        motion.advance(Vec3::ZERO, 1., false);
        motion.advance(Vec3::Z * 0.1, 1.06, false);
        let phase = motion.phase;
        assert!(motion.walk > 0.);
        motion.advance(Vec3::Z * 0.1, 2.06, false);
        assert_eq!(motion.phase, phase);
        assert!(motion.walk < 0.001);
    }

    #[test]
    fn no_emissive_teeth_or_eyes() {
        let motion = Motion::default();
        let peak = |light| {
            motion
                .model(Vec3::ZERO, 0., 0., light)
                .vertices
                .iter()
                .map(|v| *v.color[..3].iter().max().unwrap())
                .max()
                .unwrap()
        };
        assert!(peak(0.) < 32);
        assert!(peak(1.) > 145);
    }
}

mod gear;
mod props;
pub use gear::{hands, projectile};
pub use props::{preview, visitor};
