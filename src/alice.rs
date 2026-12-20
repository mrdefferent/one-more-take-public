//! Alice's four rigid parts use metres. The head pivots between the eyes.
//! The loose ponytail is in head-local coordinates and pivots at the hair tie.
use crate::bridge::*;

pub struct Alice {
    parts: Vec<Part>,
    frame: usize,
}

struct Part {
    joint: usize,
    mesh: Mesh,
    local: Vec<(Vec3, Vec2)>,
    face: bool,
}

fn texture(bytes: &[u8]) -> Texture2D {
    Texture2D::from_file_with_format(bytes, Some(ImageFormat::Png))
}

// The embedded, little-endian stream contains repeated batches:
// joint and texture (u8), vertex and index counts (u16),
// xyz, uv (f32), baked warm light (RGB8) per vertex, then u16 indices.
fn take<const N: usize>(input: &mut &[u8]) -> [u8; N] {
    let (field, rest) = input.split_at(N);
    *input = rest;
    field.try_into().unwrap()
}

const TIE: Vec3 = vec3(0., 0.121, -0.095);

fn ponytail(torso: Mat4, head: Mat4, turn: f32, nod: f32, sway: f32) -> Mat4 {
    // Keep the knot fixed, but let gravity damp head tilt and nods. Swing
    // the ends out slightly on turns to clear the raised jacket shoulders.
    let lean = 0.06 + 0.19 * turn * turn + 0.37 * nod.max(0.);
    Mat4::from_translation(head.transform_point3(TIE))
        * Mat4::from_mat3(Mat3::from_mat4(torso))
        * Mat4::from_rotation_y(0.45 * turn)
        * Mat4::from_rotation_x(lean)
        * Mat4::from_rotation_z(sway)
        * Mat4::from_translation(-TIE)
}

impl Alice {
    pub fn new() -> Self {
        let textures = [
            None,
            Some(texture(include_bytes!("../assets/alice/face.png"))),
            Some(texture(include_bytes!("../assets/alice/skirt.png"))),
            Some(texture(include_bytes!("../assets/alice/shirt.png"))),
        ];
        let mut bytes = &include_bytes!("../assets/alice/alice.bin")[..];
        let mut parts = Vec::new();
        while !bytes.is_empty() {
            let [joint, material] = take(&mut bytes);
            let count = u16::from_le_bytes(take(&mut bytes));
            let num_indices = u16::from_le_bytes(take(&mut bytes));
            let mut vertices = Vec::with_capacity(count as usize);
            let mut local = Vec::with_capacity(count as usize);
            for _ in 0..count {
                let [x, y, z, u, v] = std::array::from_fn(|_| f32::from_le_bytes(take(&mut bytes)));
                let [r, g, b] = take(&mut bytes);
                let position = vec3(x, y, z);
                let uv = vec2(u, v);
                vertices.push(Vertex {
                    position,
                    uv,
                    color: [r, g, b, 253],
                    // Scene shader reads RGB irradiance. Vertex tint already includes shading.
                    normal: vec4(0.99, 0.97, 0.95, 0.0),
                });
                local.push((position, uv));
            }
            let indices = (0..num_indices)
                .map(|_| u16::from_le_bytes(take(&mut bytes)))
                .collect();
            parts.push(Part {
                joint: joint as usize,
                mesh: Mesh {
                    vertices,
                    indices,
                    texture: textures[material as usize].clone(),
                },
                local,
                face: material == 1,
            });
        }
        Self {
            parts,
            frame: usize::MAX,
        }
    }

    pub fn draw(&mut self, pos: Vec3, camera: Vec3, t: f32, speaking: bool, worried: bool) {
        let delta = camera - pos;
        let yaw = delta.x.atan2(delta.z).clamp(-0.93, 0.93);
        let pitch = (1.6 - delta.y)
            .atan2(delta.x.hypot(delta.z))
            .clamp(-0.20, 0.20);
        let breath = (t * 2.18).sin();
        let lean = if pos.x < 0. {
            0.074 + 0.009 * (t * 0.77).sin()
        } else {
            0.
        };
        let body = Mat4::from_translation(pos) * Mat4::from_rotation_x(lean);
        let torso = body
            * Mat4::from_translation(vec3(0.0, 0.004 * breath, 0.0))
            * Mat4::from_rotation_y(yaw * 0.28 - 0.045 + 0.016 * (t * 0.89).sin());
        let tilt = if worried {
            0.015
        } else {
            0.064 + 0.024 * (t * 1.44).cos()
        };
        let nod = if speaking {
            0.024 * (t * 7.0).sin() + 0.038 * (t * 2.31).sin()
        } else {
            0.0
        };
        let turn = yaw * 0.72 + 0.045 + 0.032 * (t * 0.81).sin() + 0.018 * (t * 2.3).cos();
        let nod = pitch - lean + 0.020 * breath + nod;
        let head = torso
            * Mat4::from_translation(vec3(
                0.005 * (t * 0.95).sin(),
                1.6 + 0.002 * breath,
                0.019 + 0.003 * (t * 1.32).sin(),
            ))
            * Mat4::from_rotation_y(turn)
            * Mat4::from_rotation_x(nod)
            * Mat4::from_rotation_z(tilt);
        let sway = 0.026 * (t * 2.18 - 0.7).sin() + 0.012 * (t * 1.44).cos();
        let poses = [body, torso, head, ponytail(torso, head, turn, nod, sway)];

        // Atlas rows are the three eyelid poses for each mood, columns the lips.
        let blink = 2usize.saturating_sub(
            ((((t + 0.31 * (t * 0.84).sin()) % 3.78) - 2.42).abs() * 23.0) as usize,
        );
        let mouth = usize::from(speaking && (t * 9.18).sin().abs() > 0.49);
        let row = blink + 3 * usize::from(worried);
        let frame = row * 2 + mouth;
        for part in &mut self.parts {
            let pose = poses[part.joint];
            for (v, &(p, uv)) in part.mesh.vertices.iter_mut().zip(&part.local) {
                v.position = pose.transform_point3(p);
                if part.face && frame != self.frame {
                    v.uv = (uv + vec2(mouth as f32, row as f32)) * vec2(0.5, 1.0 / 6.0);
                }
            }
            draw_mesh(&part.mesh);
        }
        self.frame = frame;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ponytail_stays_attached_during_turns_and_nods() {
        let torso = Mat4::from_translation(vec3(-4.7, 0.004, -0.84)) * Mat4::from_rotation_y(0.24);
        for turn in [-0.65, 0., 0.74] {
            for nod in [-0.25, 0., 0.25] {
                let head = torso
                    * Mat4::from_translation(vec3(0., 1.6, 0.019))
                    * Mat4::from_rotation_y(turn)
                    * Mat4::from_rotation_x(nod)
                    * Mat4::from_rotation_z(0.088);
                for sway in [-0.04, 0.04] {
                    let tail = ponytail(torso, head, turn, nod, sway);
                    assert!(
                        tail.transform_point3(TIE)
                            .distance(head.transform_point3(TIE))
                            < 1e-5
                    );
                }
            }
        }
    }
}
