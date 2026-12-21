//! Offline-style vertex light baking, low-resolution sign painter and scene batches.
#![allow(clippy::too_many_arguments)] // Geometry calls keep coordinates, dimensions and pigment together.
use crate::bridge::*;
use crate::surfaces::{Material as Mat, Tiles};
// Below the configured 12k vertex/20k index draw-call caps.
const MAX_VERTS: usize = 9600;

#[derive(Clone, Copy, Debug)]
pub struct Block {
    pub min: Vec2,
    pub max: Vec2,
}
impl Block {
    pub fn hit(self, p: Vec2, r: f32) -> bool {
        p.distance_squared(p.clamp(self.min, self.max)) < r * r
    }
    pub fn cuts(self, p: Vec2, q: Vec2) -> bool {
        let delta = q - p;
        let d = vec2(
            if delta.x.abs() < 1e-6 { 1e-6 } else { delta.x },
            if delta.y.abs() < 1e-6 { 1e-6 } else { delta.y },
        );
        let a = (self.min - p) / d;
        let b = (self.max - p) / d;
        a.min(b).max_element().max(0.) <= a.max(b).min_element().min(1.)
    }
}
// The collision boxes cover whole rows. Use individual furniture volumes for shading.
#[derive(Clone, Copy)]
struct Solid {
    lo: Vec3,
    hi: Vec3,
}
type Grid = std::collections::HashMap<IVec3, Vec<Solid>>;
fn contact_grid(boxes: &[Solid]) -> Grid {
    let mut grid = Grid::new();
    for b in boxes {
        let lo = (b.lo - 0.29).floor().as_ivec3();
        let hi = (b.hi + 0.29).floor().as_ivec3();
        for x in lo.x..=hi.x {
            for y in lo.y..=hi.y {
                for z in lo.z..=hi.z {
                    grid.entry(ivec3(x, y, z)).or_default().push(*b);
                }
            }
        }
    }
    grid
}
fn contact(grid: &Grid, p: Vec3) -> u8 {
    let Some(cell) = grid.get(&p.floor().as_ivec3()) else {
        return 255;
    };
    let mut d = 0.29_f32;
    let mut surfaces = 0;
    for b in cell {
        let dist = p.distance_squared(p.clamp(b.lo, b.hi));
        if dist < 0.000001 {
            surfaces += 1;
            if surfaces > 1 {
                return 183;
            }
        } else if dist < d * d {
            d = dist.sqrt()
        }
    }
    (255. - 72. * (1. - d / 0.29)) as u8
}
struct Label {
    pos: Vec3,
    width: f32,
    height: f32,
    yaw: f32,
    text: String,
    fg: u32,
    bg: u32,
}
#[derive(Default)]
pub struct Builder {
    pub blocks: Vec<Block>,
    solids: Vec<Solid>,
    meshes: std::collections::BTreeMap<Mat, Vec<Mesh>>,
    next: Mat,
    active: Mat,
    lights: Vec<(Vec3, f32, Vec3)>,
    labels: Vec<Label>,
    emissive: bool,
}
fn rgb(c: u32) -> Vec3 {
    vec3((c >> 16) as f32, ((c >> 8) & 255) as f32, (c & 255) as f32) / 255.
}
fn rgba(v: Vec3) -> Color {
    Color::new(v.x, v.y, v.z, 1.)
}
fn mesh() -> Mesh {
    Mesh {
        vertices: vec![],
        indices: vec![],
        texture: None,
    }
}
fn index_quad(m: &mut Mesh) {
    let i = m.vertices.len() as u16;
    m.indices.extend([i, i + 1, i + 2, i, i + 2, i + 3]);
}
impl Builder {
    // Move a complete fixture, including its collision, signage and light sources.
    pub fn translated(&mut self, x: f32, z: f32, build: fn(&mut Self)) {
        let mut part = Self::default();
        build(&mut part);
        let d = vec3(x, 0., z);
        for (mat, mut group) in part.meshes {
            for m in &mut group {
                for v in &mut m.vertices {
                    v.position += d;
                }
            }
            self.meshes.entry(mat).or_default().extend(group);
        }
        for mut s in part.solids {
            s.lo += d;
            s.hi += d;
            self.solids.push(s);
        }
        for mut l in part.labels {
            l.pos += d;
            self.labels.push(l);
        }
        for (p, r, c) in part.lights {
            self.lights.push((p + d, r, c));
        }
        for mut b in part.blocks {
            b.min += vec2(x, z);
            b.max += vec2(x, z);
            self.blocks.push(b);
        }
    }
    // Compress the kiosk around its centre, keeping counter and props at hand height.
    pub fn kiosk_profile(&mut self) {
        let map = |p: Vec3| {
            vec3(
                -1.6 + (p.x + 1.6) * 0.83,
                p.y - (p.y - 1.72).max(0.) * 0.23,
                p.z,
            )
        };
        for group in self.meshes.values_mut() {
            for m in group {
                for v in &mut m.vertices {
                    v.position = map(v.position);
                }
            }
        }
        for l in &mut self.labels {
            l.pos = map(l.pos);
            l.width *= 0.83;
            l.height *= 0.77;
        }
        for l in &mut self.lights {
            l.0 = map(l.0);
        }
        for b in &mut self.blocks {
            b.min.x = -1.6 + (b.min.x + 1.6) * 0.83;
            b.max.x = -1.6 + (b.max.x + 1.6) * 0.83;
        }
    }
    pub fn block(&mut self, x: f32, z: f32, w: f32, d: f32) {
        let center = vec2(x, z);
        let ext = 0.5 * vec2(w, d);
        self.blocks.push(Block {
            min: center - ext,
            max: center + ext,
        })
    }
    pub fn light(&mut self, x: f32, y: f32, z: f32, r: f32, c: u32, power: f32) {
        self.lights.push((vec3(x, y, z), r, rgb(c) * power))
    }
    pub fn sign(
        &mut self,
        x: f32,
        y: f32,
        z: f32,
        width: f32,
        height: f32,
        yaw: f32,
        text: &str,
        fg: u32,
        bg: u32,
    ) {
        self.labels.push(Label {
            pos: vec3(x, y, z),
            width,
            height,
            yaw,
            text: text.into(),
            fg,
            bg,
        });
    }
    pub fn rug(&mut self, x: f32, z: f32, w: f32, d: f32, c: u32) {
        self.box3(x, 0.009, z, w, 0.012, d, c)
    }
    pub fn wall(&mut self, x: f32, y: f32, z: f32, w: f32, h: f32, d: f32, c: u32) {
        self.box3(x, y, z, w, h, d, c);
        self.block(x, z, w, d)
    }
    pub fn glow(&mut self, x: f32, y: f32, z: f32, w: f32, h: f32, d: f32, c: u32) {
        self.emissive = true;
        self.box3(x, y, z, w, h, d, c);
        self.emissive = false
    }
    // Applies to one primitive, including all panels of a box or cylinder.
    pub fn mat(&mut self, m: Mat) -> &mut Self {
        self.next = m;
        self
    }
    fn start(&mut self) {
        self.active = std::mem::take(&mut self.next);
        if self.emissive {
            self.active = Mat::Plain;
        }
    }
    fn quad(&mut self, p: [Vec3; 4], c: u32, shade: f32) {
        let kind = self.active;
        let group = self.meshes.entry(kind).or_default();
        if group.last().is_none_or(|m| m.vertices.len() >= MAX_VERTS) {
            group.push(mesh())
        }
        let m = group.last_mut().unwrap();
        index_quad(m);
        let n = (p[1] - p[0]).cross(p[2] - p[0]).abs();
        for (i, pos) in p.into_iter().enumerate() {
            let uv = if kind == Mat::Stain {
                [Vec2::ZERO, Vec2::X, Vec2::ONE, Vec2::Y][i]
            } else {
                kind.uv(pos, n)
            };
            let mut tint = rgb(c) * shade;
            if matches!(kind, Mat::Plaster | Mat::Brick | Mat::Concrete) && n.y < n.max_element() {
                let ceiling = if pos.x < 20. && pos.z < -5. { 7. } else { 3.6 };
                let edge = pos.y.min(ceiling - pos.y).clamp(0., 1.);
                tint *= 0.74 + 0.26 * edge;
            } else if kind != Mat::Plain && n.y >= n.max_element() && shade == 1. {
                // A thin warm dust coat on upward faces.
                tint = tint.lerp(vec3(0.69, 0.61, 0.48), 0.035);
            }
            let mut v = Vertex::new2(pos, uv, rgba(tint));
            v.normal.w = self.emissive as u8 as f32;
            m.vertices.push(v);
        }
    }
    // Static Blender props share the room's bake, material groups and vertex budget.
    pub fn prop(&mut self, x: f32, y: f32, z: f32, data: &[u8]) {
        const STRIDE: usize = 4 + 4 * 12;
        assert_eq!(data.len() % STRIDE, 0);
        self.start();
        for face in data.chunks_exact(STRIDE) {
            let color = u32::from_le_bytes(face[..4].try_into().unwrap());
            let p = std::array::from_fn(|i| {
                let value = |j: usize| {
                    let offset = 4 + i * 12 + j * 4;
                    f32::from_le_bytes(face[offset..offset + 4].try_into().unwrap())
                };
                vec3(x + value(0), y + value(1), z + value(2))
            });
            self.quad(p, color, 1.);
        }
    }
    pub fn stain(&mut self, x: f32, y: f32, z: f32, w: f32, d: f32) {
        self.mat(Mat::Stain).start();
        let p = vec3(x - w * 0.5, y, z - d * 0.5);
        self.quad(
            [p, p + Vec3::X * w, p + vec3(w, 0., d), p + Vec3::Z * d],
            0x362116,
            0.85,
        );
    }
    fn panel(&mut self, p: Vec3, a: Vec3, b: Vec3, c: u32, shade: f32) {
        let step = if self.active == Mat::Terrazzo && p.y.abs() < 0.01 && a.y == 0. && b.y == 0. {
            0.18
        } else {
            1.12
        };
        let n = (a.length() / step).ceil().max(1.) as i32;
        let m = (b.length() / step).ceil().max(1.) as i32;
        let (u, v) = (a / n as f32, b / m as f32);
        let origin = p - (a + b) * 0.5;
        for i in 0..n {
            for j in 0..m {
                let o = origin + i as f32 * u + j as f32 * v;
                self.quad([o, o + u, o + u + v, o + v], c, shade)
            }
        }
    }
    pub fn box3(&mut self, x: f32, y: f32, z: f32, w: f32, h: f32, d: f32, c: u32) {
        self.start();
        let p = vec3(x, y, z);
        if !self.emissive && w * h * d > 0.036 && (x > 20. || z < -5.) {
            let ext = vec3(w, h, d) * 0.5;
            self.solids.push(Solid {
                lo: p - ext,
                hi: p + ext,
            });
        }
        let (u, v, s) = (Vec3::X * w, Vec3::Y * h, Vec3::Z * d);
        for side in [-0.5, 0.5] {
            self.panel(p + u * side, s, v, c, if side > 0. { 0.81 } else { 0.72 });
            self.panel(p + v * side, u, s, c, if side > 0. { 1.0 } else { 0.67 });
            self.panel(p + s * side, u, v, c, if side > 0. { 0.93 } else { 0.86 });
        }
    }
    pub fn cyl(&mut self, x: f32, y: f32, z: f32, r: f32, h: f32, c: u32) {
        self.rail(x, y - h * 0.5, z, x, y + h * 0.5, z, r, c)
    }
    pub fn rail(&mut self, x: f32, y: f32, z: f32, tx: f32, ty: f32, tz: f32, r: f32, c: u32) {
        self.start();
        let a = vec3(x, y, z);
        let b = vec3(tx, ty, tz);
        let axis = (b - a).normalize_or_zero();
        let u = axis.any_orthonormal_vector() * r;
        let v = u.cross(axis);
        let n = if r < 0.048 { 5 } else { 10 };
        let point = |i: i32| {
            let t = i as f32 * std::f32::consts::TAU / n as f32;
            t.cos() * u + t.sin() * v
        };
        for i in 0..n {
            let s = point(i);
            let e = point(i + 1);
            self.quad(
                [a + s, a + e, b + e, b + s],
                c,
                0.78 + 0.18 * (s.y + s.z * 0.65) / r.max(0.001),
            );
            self.quad([a, a + s, a + e, a], c, 0.77);
            self.quad([b, b + s, b + e, b], c, 0.99)
        }
    }
    pub fn finish(self, ambient: f32) -> Vec<Mesh> {
        self.bake(ambient, None)
    }
    pub fn bake(self, ambient: f32, tiles: Option<&Tiles>) -> Vec<Mesh> {
        let mut meshes = Vec::new();
        let grid = contact_grid(&self.solids);
        for (kind, group) in self.meshes {
            for mut m in group {
                m.texture = tiles.map(|t| t.get(kind));
                for v in &mut m.vertices {
                    let mut light = vec3(0.96, 0.96, 1.16) * ambient;
                    for &(p, r, power) in &self.lights {
                        let d = p.distance_squared(v.position);
                        if d < r * r {
                            light += power * (1. - d.sqrt() / r).powi(2);
                        }
                    }
                    if kind != Mat::Plain {
                        light *= contact(&grid, v.position) as f32 / 255.;
                        v.color[3] = kind as u8; // 255 reserved for Plain, labels and actors.
                    }
                    // Soft contact at furniture feet and skirting, sampled on the floor only.
                    if kind == Mat::Terrazzo && v.position.y.abs() < 0.01 {
                        let p = v.position.xz();
                        let distance = self
                            .blocks
                            .iter()
                            .map(|b| p.distance_squared(p.clamp(b.min, b.max)))
                            .fold(1., f32::min);
                        light =
                            light.max(Vec3::splat(0.54)) * (1. - 0.66 * (-distance * 13.).exp());
                    }
                    v.normal.x = light.x;
                    v.normal.y = light.y;
                    v.normal.z = light.z;
                }
                meshes.push(m);
            }
        }
        if !self.labels.is_empty() {
            let f = fontdue::Font::from_bytes(
                include_bytes!("../assets/oswald.ttf") as &[u8],
                Default::default(),
            )
            .unwrap();
            meshes.extend(self.labels.iter().map(|l| l.paint(&f)));
        }
        meshes
    }
}
impl Label {
    fn paint(&self, f: &fontdue::Font) -> Mesh {
        let w = (self.width * 134.).clamp(96., 640.) as usize;
        let h = (self.height * w as f32 / self.width).clamp(24., 512.) as usize;
        let mut pixels = vec![0; w * h * 4];
        let bg = rgb(self.bg);
        let fg = rgb(self.fg);
        for p in pixels.as_chunks_mut::<4>().0 {
            p.copy_from_slice(&Into::<[u8; 4]>::into(rgba(bg)))
        }
        let lines = self.text.lines().count().max(1);
        let row = h as f32 / lines as f32;
        let width = |s: &str, size: f32| {
            s.chars()
                .map(|l| f.metrics(l, size).advance_width)
                .sum::<f32>()
        };
        let size = self
            .text
            .lines()
            .map(|s| row * 0.84 * (0.90 * w as f32 / width(s, row * 0.84).max(1.)).min(1.))
            .fold(row, f32::min);
        for (n, line) in self.text.lines().enumerate() {
            let mut x = (w as f32 - width(line, size)) * 0.5;
            for l in line.chars() {
                let (m, bits) = f.rasterize(l, size);
                for (i, b) in bits.into_iter().enumerate() {
                    let px = x as i32 + m.xmin + (i % m.width) as i32;
                    let py =
                        ((n as f32 + 0.5) * row + size * 0.37) as i32 - m.ymin - m.height as i32
                            + (i / m.width) as i32;
                    if (0..w as i32).contains(&px) && (0..h as i32).contains(&py) {
                        let a = (py as usize * w + px as usize) * 4;
                        pixels[a..a + 4].copy_from_slice(&Into::<[u8; 4]>::into(rgba(
                            bg.lerp(fg, b as f32 / 255.),
                        )));
                    }
                }
                x += m.advance_width;
            }
        }
        let texture = Texture2D::from_rgba8(w as u16, h as u16, &pixels);

        let mut m = mesh();
        m.texture = Some(texture);
        index_quad(&mut m);
        for (u, v) in [(0., 0.), (1., 0.), (1., 1.), (0., 1.)] {
            let pos = self.pos
                + vec3(self.yaw.cos(), 0., -self.yaw.sin()) * (u - 0.5) * self.width
                + Vec3::Y * (0.5 - v) * self.height;
            let mut vt = Vertex::new2(pos, vec2(u, v), WHITE);
            vt.normal = vec4(0.8, 0.74, 0.68, 0.);
            m.vertices.push(vt)
        }
        m
    }
}
pub fn visible(blocks: &[Block], eye: Vec3, target: Vec3) -> bool {
    let a = eye.xz();
    let b = target.xz();
    if eye.distance(target) > 2.24 {
        return false;
    }
    // Markers sit slightly inside their props. Stop the view ray at the surface.
    let end = b + (a - b).normalize_or_zero() * 0.16;
    !blocks.iter().any(|s| !s.hit(b, 0.18) && s.cuts(a, end))
}

#[test]
#[ignore = "local CPU benchmark, no label textures"]
fn time_static_lighting() {
    for make in [crate::hall::build, crate::backrooms::build] {
        let mut times = Vec::new();
        for _ in 0..7 {
            let mut b = Builder::default();
            make(&mut b);
            b.labels.clear();
            let t = std::time::Instant::now();
            let meshes = std::hint::black_box(b.finish(0.31));
            times.push(t.elapsed().as_micros());
            drop(meshes);
        }
        times.sort();
        println!("median {} us", times[3]);
    }
}
#[test]
fn room_batches_stay_inside_limits() {
    for (build, solid) in [
        (crate::hall::build as fn(&mut Builder), true),
        (crate::backrooms::build, true),
        (crate::foyer::build, false),
    ] {
        let mut b = Builder::default();
        build(&mut b);
        if solid {
            assert!(!b.solids.is_empty());
        }
        assert!(!b.meshes.is_empty());
        assert!(!b.blocks.is_empty());
        let mut count = 0;
        for m in b.meshes.values().flatten() {
            assert!(m.vertices.len() <= 9600 && m.indices.len() <= 20000);
            assert!(m.indices.iter().all(|&i| (i as usize) < m.vertices.len()));
            count += m.vertices.len();
        }
        println!(
            "{} static vertices, {} batches",
            count,
            b.meshes.values().map(Vec::len).sum::<usize>()
        );
    }
}

#[cfg(test)]
mod tests;
