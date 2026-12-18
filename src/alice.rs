//! Alice from the original character model, with a swept, continuous hairstyle.
//! The three rigid parts are in metres. The head pivots between the eyes.
use macroquad::prelude::*;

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
    let tex = Texture2D::from_file_with_format(bytes, Some(ImageFormat::Png));
    tex.set_filter(FilterMode::Nearest);
    tex
}

// The embedded, little-endian stream contains repeated batches:
// joint and texture (u8), vertex and index counts (u16),
// xyz, uv (f32), baked warm light (RGB8) per vertex, then u16 indices.
fn take<const N: usize>(input: &mut &[u8]) -> [u8; N] {
    let (field, rest) = input.split_at(N);
    *input = rest;
    field.try_into().unwrap()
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
                    color: [r, g, b, 255],
                    // Scene shader reads RGB irradiance. Vertex tint already includes shading.
                    normal: vec4(0.96, 0.92, 0.90, 0.0),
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
        let body = Mat4::from_translation(pos);
        let torso = body
            * Mat4::from_translation(vec3(0.0, 0.004 * breath, 0.0))
            * Mat4::from_rotation_y(yaw * 0.28 - 0.045 + 0.016 * (t * 0.89).sin());
        let tilt = if worried {
            0.015
        } else {
            0.064 + 0.024 * (t * 1.44).cos()
        };
        let nod = if speaking {
            0.027 * (t * 9.0).sin()
        } else {
            0.0
        };
        let head = torso
            * Mat4::from_translation(vec3(
                0.005 * (t * 0.95).sin(),
                1.6 + 0.002 * breath,
                0.019 + 0.003 * (t * 1.32).sin(),
            ))
            * Mat4::from_rotation_y(yaw * 0.72 + 0.045 + 0.018 * (t * 0.81).sin())
            * Mat4::from_rotation_x(pitch + 0.020 * breath + nod)
            * Mat4::from_rotation_z(tilt);
        let poses = [body, torso, head];

        // Atlas rows are the three eyelid poses for each mood, columns the lips.
        let blink = 2usize.saturating_sub((((t % 3.78) - 2.42).abs() * 23.0) as usize);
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
