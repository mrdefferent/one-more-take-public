//! A single textured face for printed details. Depth testing is shared with the room.
use crate::bridge::*;
pub struct Prints([Texture2D; 11]);
impl Prints {
    pub fn new() -> Self {
        macro_rules! image {
            ($name:literal) => {
                include_bytes!(concat!("../assets/prints/", $name, ".png")).as_slice()
            };
        }
        Self(
            [
                image!("booth"),
                image!("viewer"),
                image!("strip"),
                image!("dial"),
                image!("staff0"),
                image!("staff1"),
                image!("pass"),
                image!("two"),
                image!("october"),
                image!("runner"),
                image!("times"),
            ]
            .map(|bytes| Texture2D::from_file_with_format(bytes, Some(ImageFormat::Png))),
        )
    }
    fn face(&self, id: usize, at: Vec3, right: Vec3, up: Vec3, l: f32) {
        let vertices = [(0., 0.), (1., 0.), (1., 1.), (0., 1.)]
            .into_iter()
            .map(|(u, v)| {
                let mut p =
                    Vertex::new2(at + right * (u - 0.5) + up * (0.5 - v), vec2(u, v), WHITE);
                p.normal = vec4(l, l, l, 0.);
                // 254 means a cutout. Discard clear pixels before writing depth.
                p.color[3] = 254;
                p
            })
            .collect();
        draw_mesh(&Mesh {
            vertices,
            indices: vec![0, 1, 2, 0, 2, 3],
            texture: Some(self.0[id].clone()),
        });
    }
    pub fn foyer(&self) {
        for (id, x) in [(6, 1.14), (7, 6.03)] {
            self.face(
                id,
                vec3(x, 2.117, -4.895),
                Vec3::X * 1.077,
                Vec3::Y * 1.57,
                1.12,
            );
        }
        self.face(
            8,
            vec3(-1.6, 2.91, -2.296),
            Vec3::X * 4.18,
            Vec3::Y * 0.579,
            1.38,
        );
        for (x, z, w, d) in [(-1.6, 0.87, 2.82, 6.29), (3.75, -2.25, 2.35, 5.47)] {
            self.face(9, vec3(x, 0.014, z), Vec3::X * w, -Vec3::Z * d, 0.85);
        }
        self.face(
            10,
            vec3(-0.86, 1.303, -2.418),
            Vec3::X * 0.242,
            Vec3::Y * 0.344,
            1.,
        );
    }
    pub fn room(&self, wing: bool, eye: Vec3) {
        if !wing {
            if eye.z < -5. {
                self.face(
                    0,
                    vec3(3.75, 4.65, -5.553),
                    -Vec3::X * 1.50,
                    Vec3::Y * 0.73,
                    0.44,
                );
            }
            return;
        }
        if eye.z < -15. {
            for x in [28.98, 33.08, 34.82] {
                self.face(
                    3,
                    vec3(x, 1.18, -25.172),
                    Vec3::X * 0.38,
                    Vec3::Y * 0.38,
                    0.74,
                );
            }
        }
        if eye.z > -22. && eye.z < -7. {
            self.face(
                1,
                vec3(52., 1.57, -15.475),
                Vec3::X * 0.88,
                Vec3::Y * 0.56,
                1.14,
            );
            self.face(
                2,
                vec3(52., 1.045, -15.31),
                Vec3::X * 2.33,
                -Vec3::Z * 0.171,
                0.95,
            );
        }
        if eye.z > -10. {
            for j in 0..4 {
                for y in [1.59, 2.19] {
                    self.face(
                        if j == 2 { 5 } else { 4 },
                        vec3(51.13 + j as f32 * 0.58, y, -4.742),
                        Vec3::X * 0.45,
                        Vec3::Y * 0.49,
                        0.76,
                    );
                }
            }
        }
    }
}
