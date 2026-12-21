//! A single textured face for printed details. Depth testing is shared with the room.
use crate::bridge::*;
pub struct Prints([Texture2D; 12]);
impl Prints {
    pub fn new() -> Self {
        macro_rules! image {
            ($name:literal) => {
                include_bytes!(concat!("../assets/prints/", $name, ".png")).as_slice()
            };
        }
        let mut prints = Self(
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
                image!("rain"),
            ]
            .map(|bytes| Texture2D::from_file_with_format(bytes, Some(ImageFormat::Png))),
        );
        if let Ok(exe) = std::env::current_exe() {
            if let Some(dir) = exe.parent() {
                for (id, name) in [(6, "left"), (7, "right"), (8, "wardrobe")] {
                    let root = dir.join("assets/posters");
                    if let Some(tex) = ["jpg", "jpeg", "png"]
                        .iter()
                        .find_map(|ext| poster(&root.join(format!("{name}.{ext}"))))
                    {
                        prints.0[id] = tex;
                    }
                }
            }
        }
        prints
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
        use crate::foyer::{DISPLAY_Z, LEFT_W, LEFT_X};
        for (id, x, y, z, w, h) in [
            (6, LEFT_X, 2.117, DISPLAY_Z + 0.095, LEFT_W, 1.24),
            (7, 6.03, 2.117, -4.89, 0.92, 1.57),
            (8, -0.37, 2.87, DISPLAY_Z + 0.095, 1.38, 1.25),
        ] {
            let img = &self.0[id].0;
            let size = fit(img.width, img.height, w, h);
            self.face(id, vec3(x, y, z), Vec3::X * size.x, Vec3::Y * size.y, 1.05);
        }
        self.face(
            11,
            vec3(-3.32, 2.16, -4.868),
            Vec3::X * 3.,
            Vec3::Y * 1.94,
            1.3,
        );
        for (at, axis) in [
            (vec3(6.868, 2.16, -1.78), Vec3::Z),
            (vec3(-6.868, 2.16, 4.), -Vec3::Z),
            (vec3(-4.65, 2.16, 5.868), -Vec3::X),
            (vec3(4.65, 2.16, 5.868), -Vec3::X),
        ] {
            self.face(11, at, axis * 3., Vec3::Y * 1.94, 1.12);
        }
        for x in [-0.98, 0.98] {
            self.face(
                11,
                vec3(x, 1.87, 5.755),
                -Vec3::X * 1.71,
                Vec3::Y * 1.69,
                0.92,
            );
        }
        {
            let (x, z, w, d) = (3.75, -2.25, 2.35, 5.47);
            self.face(9, vec3(x, 0.014, z), Vec3::X * w, -Vec3::Z * d, 0.85);
        }
        self.face(
            10,
            vec3(-3.613, 1.303, -0.118),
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

// Fit the mesh to the print. No resizing or cropping of the source bitmap.
fn fit(w: u16, h: u16, max_w: f32, max_h: f32) -> Vec2 {
    let size = vec2(w as f32, h as f32);
    size * (max_w / size.x).min(max_h / size.y)
}
fn poster(path: &std::path::Path) -> Option<Texture2D> {
    if path.metadata().ok()?.len() > 12_000_000 {
        return None;
    }
    let (w, h) = image::image_dimensions(path).ok()?;
    if w.max(h) > 4096 || w.min(h) == 0 {
        return None;
    }
    let src = Image::from_file_with_format(&std::fs::read(path).ok()?, None).ok()?;
    Some(Texture2D::from_image(&src))
}
#[test]
fn prints_preserve_their_full_aspect_ratio() {
    for (w, h, x, y) in [
        (874, 1100, crate::foyer::LEFT_W, 1.24),
        (745, 1280, 0.92, 1.57),
        (850, 769, 1.38, 1.25),
    ] {
        let size = fit(w, h, x, y);
        assert!(size.x <= x + 1e-6 && size.y <= y + 1e-6);
        assert!((size.x / size.y - w as f32 / h as f32).abs() < 1e-6);
    }
}
