//! Per-material tiles. A separate texture per batch lets hardware repeat and
//! filter across the seam, without neighbouring atlas cells leaking into mips.
use macroquad::{
    miniquad::{MipmapFilterMode, TextureWrap},
    prelude::*,
};
use std::{f32::consts::TAU, io::Write, path::Path};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, PartialOrd, Ord)]
#[repr(u8)]
pub enum Material {
    #[default]
    Plain,
    Plaster,
    Wood,
    Fabric,
    Linoleum,
    Metal,
    Rust,
    Brick,
    Carpet,
    Concrete,
    Paper,
    Stain,
}
use self::Material::*;
const TILES: [Material; 12] = [
    Plain, Plaster, Wood, Fabric, Linoleum, Metal, Rust, Brick, Carpet, Concrete, Paper, Stain,
];
const N: u16 = 128;
impl Material {
    // File stem and number of world metres per repeat.
    fn spec(self) -> (&'static str, f32) {
        match self {
            Plain => ("", 1.),
            Plaster => ("plaster", 2.6),
            Wood => ("wood", 1.12),
            Fabric => ("fabric", 0.43),
            Linoleum => ("linoleum", 2.4),
            Metal => ("metal", 1.),
            Rust => ("rust", 1.3),
            Brick => ("brick", 1.6),
            Carpet => ("carpet", 1.14),
            Concrete => ("concrete", 2.7),
            Paper => ("paper", 0.24),
            Stain => ("stain", 1.),
        }
    }
    pub fn uv(self, p: Vec3, n: Vec3) -> Vec2 {
        let n = n.abs();
        let uv = if n.y >= n.max_element() {
            p.xz()
        } else if n.x >= n.z {
            p.zy()
        } else {
            p.xy()
        };
        uv / self.spec().1
    }
}

// Periodic lattice, also for the neighbouring sample at the tile boundary.
fn noise(p: Vec2, n: i32) -> f32 {
    let q = p * n as f32;
    let i = q.floor().as_ivec2();
    let t = q - q.floor();
    let t = t * t * (3. - 2. * t);
    let h = |x: i32, y: i32| {
        let a = (i.x + x).rem_euclid(n) as u32;
        let b = (i.y + y).rem_euclid(n) as u32;
        let mut v = (a + 257 * b + 17).wrapping_mul(0x9e3779b9);
        v = (v ^ (v >> 16)).wrapping_mul(0x7feb352d);
        (v ^ (v >> 15)) as f32 / u32::MAX as f32 - 0.5
    };
    let row = |y| h(0, y) * (1. - t.x) + h(1, y) * t.x;
    row(0) * (1. - t.y) + row(1) * t.y
}
fn sample(m: Material, p: Vec2) -> Color {
    let (x, y) = (p.x, p.y);
    let grit = noise(p, 113);
    let blot = noise(p, 4) + 0.48 * noise(p, 9) + 0.23 * noise(p, 21) + 0.12 * noise(p, 47);
    let groove = (1. - (noise(p, 6) + grit * 0.064).abs() * 36.).max(0.);
    let streak = noise(p * vec2(9., 1.), 6);
    let mut tint = Vec3::ONE;
    let mut alpha = 1.;
    let level = match m {
        Plain => return WHITE,
        Plaster => {
            0.86 + 0.19 * blot + 0.17 * grit - 0.21 * (streak + blot - 0.12).max(0.) - 0.1 * groove
        }
        Brick => {
            let row = (y * 12.).floor();
            let joint = (x * 6. + row * 0.5).fract() < 0.058 || (y * 12.).fract() < 0.1;
            if joint {
                0.55 + 0.16 * grit
            } else {
                0.84 + 0.24 * blot + 0.21 * grit + 0.05 * (row * TAU / 3.).sin()
            }
        }
        Wood => {
            0.82 + 0.19 * blot
                + 0.1 * grit
                + 0.099 * (TAU * y * 21. + blot * 9. + (TAU * x).sin()).sin()
        }
        Fabric => {
            0.855
                + 0.14 * grit
                + 0.14 * blot
                + 0.087 * (TAU * x * 49.).cos() * (TAU * y * 44.).cos()
        }
        Linoleum => {
            let tile = p * 4.;
            let joint = tile.x.fract().min(tile.y.fract()) < 0.032;
            let check = (tile.x.floor() + tile.y.floor()) % 2.;
            0.875 - 0.10 * check - 0.23 * (joint as u8 as f32) + 0.15 * blot + 0.11 * grit
                - 0.072 * groove
        }
        Carpet => {
            0.79 + 0.3 * grit
                + 0.19 * blot
                + 0.055 * (TAU * (x + y) * 34.).sin()
                + 0.06 * (TAU * x * 4.).cos() * (TAU * y * 4.).cos()
        }
        Metal | Rust => {
            if m == Rust {
                let oxide = ((blot + grit * 0.46 - 0.12) * 3.3).clamp(0., 1.);
                tint = Vec3::ONE.lerp(vec3(1., 0.54, 0.31), oxide)
            }
            0.82 + 0.12 * grit + 0.18 * blot + 0.17 * streak - 0.15 * groove
        }
        Concrete => 0.83 + 0.25 * blot + 0.19 * grit - 0.26 * groove,
        Paper => 0.89 + 0.13 * grit + 0.11 * blot + 0.05 * streak,
        Stain => {
            let edge = (1. - (p - Vec2::splat(0.5)).length() * 2.).max(0.);
            alpha = (edge * (0.62 + blot + groove * 1.55)).clamp(0., 0.87);
            0.68 + 0.22 * grit
        }
    };
    let c = (tint * level).clamp(Vec3::ZERO, Vec3::ONE);
    Color::new(c.x, c.y, c.z, alpha)
}
fn generate(m: Material) -> Image {
    if m == Plain {
        return Image::gen_image_color(1, 1, WHITE);
    }
    let mut img = Image::gen_image_color(N, N, WHITE);
    for y in 0..N {
        for x in 0..N {
            let uv = vec2(x as f32, y as f32) / (N - 1) as f32;
            img.set_pixel(x as u32, y as u32, sample(m, uv - uv.floor()));
        }
    }
    img
}
fn png(path: &Path) -> Option<Image> {
    let f = std::fs::File::open(path).ok()?;
    if f.metadata().ok()?.len() > 2_000_000 {
        return None;
    }
    let bytes = std::fs::read(path).ok()?;
    if !bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        return None;
    }
    let n = u32::from_be_bytes(bytes.get(16..20)?.try_into().ok()?);
    if n > 512 || !n.is_power_of_two() || bytes.get(20..24)? != n.to_be_bytes() {
        return None;
    }
    Image::from_file_with_format(&bytes, Some(ImageFormat::Png)).ok()
}
pub struct Tiles(Vec<Texture2D>);
impl Tiles {
    pub fn new() -> Self {
        let start = std::time::Instant::now();
        let exe = std::env::current_exe().ok();
        let mut size = 0;
        let images: Vec<_> = TILES
            .iter()
            .map(|&m| {
                let file = format!("assets/tex/{}.png", m.spec().0);
                let img = if m == Plain {
                    generate(m)
                } else {
                    exe.as_ref()
                        .and_then(|e| png(&e.parent()?.join(&file)))
                        .or_else(|| png(Path::new(&file)))
                        .unwrap_or_else(|| generate(m))
                };
                size += img.bytes.len();
                img
            })
            .collect();
        let elapsed = start.elapsed().as_secs_f64() * 1000.;
        if std::env::var("SEANS_PERF").as_deref() == Ok("1") {
            if let Ok(mut log) = std::fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open("perf.log")
            {
                let _ = writeln!(
                    log,
                    "textures: {elapsed:.2} ms (CPU), {} bytes including mipmaps (upper estimate)",
                    size * 4 / 3 + TILES.len()
                );
            }
        }
        let tiles = Self(
            images
                .iter()
                .map(|img| {
                    let tex = Texture2D::from_image(img);
                    let id = tex.raw_miniquad_id();
                    // SAFETY: on the render thread before drawing, no other GL borrows.
                    unsafe {
                        let ctx = get_internal_gl().quad_context;
                        ctx.texture_set_wrap(id, TextureWrap::Repeat, TextureWrap::Repeat);
                        ctx.texture_generate_mipmaps(id);
                    }
                    tex
                })
                .collect(),
        );
        tiles.filter(true);
        tiles
    }
    pub fn get(&self, m: Material) -> Texture2D {
        self.0[m as usize].clone()
    }
    pub fn filter(&self, smooth: bool) {
        for tex in &self.0 {
            let id = tex.raw_miniquad_id();
            // SAFETY: render thread, before submitting meshes for this frame.
            unsafe {
                get_internal_gl().quad_context.texture_set_filter(
                    id,
                    FilterMode::Linear,
                    if smooth {
                        MipmapFilterMode::Linear
                    } else {
                        MipmapFilterMode::Nearest
                    },
                );
            }
        }
    }
}
#[test]
fn seamless_tiles() {
    for (id, m) in TILES.into_iter().enumerate() {
        assert_eq!(m as usize, id);
        let img = generate(m);
        let end = img.width as u32 - 1;
        for i in 0..=end {
            assert_eq!(img.get_pixel(i, 0), img.get_pixel(i, end), "{m:?}");
            assert_eq!(img.get_pixel(0, i), img.get_pixel(end, i), "{m:?}");
        }
    }
}

#[test]
fn custom_png_is_optional_and_decoded() {
    let dir = std::env::temp_dir().join(format!("seans-tex-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("wood.png");
    std::fs::write(&path, b"invalid image").unwrap();
    assert!(png(&path).is_none());
    Image::gen_image_color(128, 128, WHITE).export_png(path.to_str().unwrap());
    let img = png(&path).unwrap();
    assert_eq!(img.width, 128);
    assert_eq!(img.get_pixel(15, 20), WHITE);
    std::fs::remove_file(&path).unwrap();
    assert!(png(&path).is_none());
    std::fs::remove_dir(dir).unwrap();
}
