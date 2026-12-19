//! Blender glTF 2.0 character. Skin into persistent vertex buffers on the CPU:
//! this keeps the same scene lighting and GL ES 2 pipeline as the static props.
use base64::Engine;
use gltf::animation::{util::ReadOutputs, Interpolation};
use macroquad::prelude::*;
use std::{fs, path::Path};

fn data(root: &Path, uri: &str) -> Option<Vec<u8>> {
    if uri.starts_with("data:") {
        let (_, s) = uri.split_once(";base64,")?;
        return base64::engine::general_purpose::STANDARD.decode(s).ok();
    }
    let p = root.join(uri).canonicalize().ok()?;
    if !p.starts_with(root.canonicalize().ok()?) || p.metadata().ok()?.len() > 64 << 20 {
        return None;
    }
    fs::read(p).ok()
}
#[derive(Clone, Copy)]
struct Pose {
    p: Vec3,
    r: Quat,
    s: Vec3,
}
impl Pose {
    fn mix(self, b: Self, k: f32) -> Self {
        Self {
            p: self.p.lerp(b.p, k),
            r: self.r.slerp(b.r, k),
            s: self.s.lerp(b.s, k),
        }
    }
    fn matrix(self) -> Mat4 {
        Mat4::from_scale_rotation_translation(self.s, self.r, self.p)
    }
}
enum Values {
    Translate(Vec<Vec3>),
    Scale(Vec<Vec3>),
    Rotate(Vec<Quat>),
}
struct Track {
    node: usize,
    keys: Vec<f32>,
    step: bool,
    values: Values,
}
impl Track {
    fn sample(&self, t: f32, out: &mut Pose) {
        let a = self.keys.partition_point(|x| *x <= t).saturating_sub(1);
        let b = (a + 1).min(self.keys.len() - 1);
        let k = if self.step || a == b {
            0.
        } else {
            ((t - self.keys[a]) / (self.keys[b] - self.keys[a])).clamp(0., 1.)
        };
        match &self.values {
            Values::Translate(v) => out.p = v[a].lerp(v[b], k),
            Values::Scale(v) => out.s = v[a].lerp(v[b], k),
            Values::Rotate(v) => out.r = v[a].slerp(v[b], k),
        }
    }
}
struct Clip {
    name: String,
    tracks: Vec<Track>,
    length: f32,
}
struct Point {
    pos: Vec3,
    n: Vec3,
    j: [u16; 4],
    w: [f32; 4],
}
struct Batch {
    mesh: Mesh,
    points: Vec<Point>,
    node: usize,
    skin: Option<usize>,
    rough: f32,
    metal: f32,
}
struct Skin {
    bind: Vec<(usize, Mat4)>,
    palette: Vec<Mat4>,
}
pub struct Actor {
    rest: Vec<Pose>,
    pose: Vec<Pose>,
    previous: Vec<Pose>,
    world: Vec<Mat4>,
    order: Vec<(usize, Option<usize>)>,
    skins: Vec<Skin>,
    parts: Vec<Batch>,
    clips: Vec<Clip>,
    current: usize,
    start: f32,
}
fn walk(
    n: gltf::Node,
    parent: Option<usize>,
    order: &mut Vec<(usize, Option<usize>)>,
    seen: &mut [bool],
    depth: usize,
) -> Option<()> {
    if depth > 128 || std::mem::replace(&mut seen[n.index()], true) {
        return None;
    }
    order.push((n.index(), parent));
    for c in n.children() {
        walk(c, Some(n.index()), order, seen, depth + 1)?
    }
    Some(())
}
impl Actor {
    pub fn alice() -> (Option<Self>, &'static str) {
        let exe = std::env::current_exe().ok();
        for root in exe
            .as_deref()
            .and_then(Path::parent)
            .into_iter()
            .chain([Path::new(".")])
        {
            for ext in ["glb", "gltf"] {
                let path = root.join(format!("assets/models/characters/alice.{ext}"));
                if path.is_file() {
                    if let Some(actor) = Self::load(&path) {
                        let label = if actor.clips.is_empty() {
                            "Внешняя модель"
                        } else {
                            "Модель с анимацией"
                        };
                        return (Some(actor), label);
                    }
                    return (None, "Ошибка модели · резерв");
                }
            }
        }
        (None, "Встроенная модель")
    }
    fn load(path: &Path) -> Option<Self> {
        let root = path.parent()?;
        if path.metadata().ok()?.len() > 64 << 20 {
            return None;
        }
        let g = gltf::Gltf::open(path).ok()?;
        let mut buffers = vec![];
        for b in g.buffers() {
            let bytes = match b.source() {
                gltf::buffer::Source::Bin => g.blob.clone()?,
                gltf::buffer::Source::Uri(u) => data(root, u)?,
            };
            if bytes.len() < b.length() {
                return None;
            }
            buffers.push(bytes);
        }
        for v in g.views() {
            buffers
                .get(v.buffer().index())?
                .get(v.offset()..v.offset().checked_add(v.length())?)?;
        }
        // Bound accessor reads before constructing gltf iterators.
        for a in g.accessors() {
            let view = a.view()?;
            let stride = view.stride().unwrap_or(a.size());
            if a.count() == 0
                || stride < a.size()
                || a.sparse().is_some()
                || a.offset()
                    .checked_add((a.count() - 1).checked_mul(stride)?)?
                    .checked_add(a.size())?
                    > view.length()
            {
                return None;
            }
        }
        let buf = |b: gltf::Buffer| buffers.get(b.index()).map(Vec::as_slice);
        let mut textures = vec![];
        let mut pixels_left = 32_000_000u32;
        for i in g.images() {
            let external;
            let bytes = match i.source() {
                gltf::image::Source::View { view, .. } => {
                    &buf(view.buffer())?[view.offset()..view.offset() + view.length()]
                }
                gltf::image::Source::Uri { uri, .. } => {
                    external = data(root, uri)?;
                    &external[..]
                }
            };
            let (w, h) = ::image::io::Reader::new(std::io::Cursor::new(bytes))
                .with_guessed_format()
                .ok()?
                .into_dimensions()
                .ok()?;
            if w > 4096 || h > 4096 || w * h == 0 {
                return None;
            }
            pixels_left = pixels_left.checked_sub(w * h)?;
            let im = ::image::load_from_memory(bytes).ok()?.into_rgba8();
            textures.push(Texture2D::from_rgba8(w as u16, h as u16, &im));
        }
        let rest: Vec<_> = g
            .nodes()
            .map(|n| {
                let (p, r, s) = n.transform().decomposed();
                Pose {
                    p: p.into(),
                    s: s.into(),
                    r: Quat::from_array(r).normalize(),
                }
            })
            .collect();
        let mut order = vec![];
        let mut seen = vec![false; rest.len()];
        for n in g.default_scene().or_else(|| g.scenes().next())?.nodes() {
            walk(n, None, &mut order, &mut seen, 0)?
        }
        let mut skins = vec![];
        for s in g.skins() {
            let mut bind: Vec<_> = s.joints().map(|n| (n.index(), Mat4::IDENTITY)).collect();
            if let Some(m) = s.reader(buf).read_inverse_bind_matrices() {
                if m.len() != bind.len() {
                    return None;
                }
                for (j, a) in bind.iter_mut().zip(m) {
                    j.1 = Mat4::from_cols_array_2d(&a)
                }
            }
            skins.push(Skin {
                palette: vec![Mat4::IDENTITY; bind.len()],
                bind,
            });
        }
        let mut parts = vec![];
        for node in g.nodes().filter(|n| seen[n.index()]) {
            let Some(mesh) = node.mesh() else { continue };
            let skin = node.skin().map(|s| s.index());
            for p in mesh.primitives() {
                if p.mode() != gltf::mesh::Mode::Triangles {
                    continue;
                }
                let rd = p.reader(buf);
                let mut points: Vec<_> = rd
                    .read_positions()?
                    .map(|v| Point {
                        pos: v.into(),
                        n: Vec3::Y,
                        j: [0; 4],
                        w: [1., 0., 0., 0.],
                    })
                    .collect();
                if let Some(normals) = rd.read_normals() {
                    for (pt, n) in points.iter_mut().zip(normals) {
                        pt.n = n.into()
                    }
                }
                if let Some(s) = skin {
                    let joints = rd.read_joints(0)?.into_u16();
                    let weights = rd.read_weights(0)?.into_f32();
                    if joints.len() != points.len() || weights.len() != points.len() {
                        return None;
                    }
                    for ((pt, j), w) in points.iter_mut().zip(joints).zip(weights) {
                        if j.iter()
                            .any(|&i| i as usize >= skins.get(s).map_or(0, |v| v.bind.len()))
                        {
                            return None;
                        }
                        pt.j = j;
                        pt.w = w;
                    }
                }
                let mat = p.material().pbr_metallic_roughness();
                let info = mat.base_color_texture();
                let tex = info
                    .as_ref()
                    .map(|i| textures[i.texture().source().index()].clone());
                let uv = rd
                    .read_tex_coords(info.map_or(0, |i| i.tex_coord()))
                    .map(|i| i.into_f32().collect::<Vec<_>>())
                    .unwrap_or_else(|| vec![[0.; 2]; points.len()]);
                let color = rd
                    .read_colors(0)
                    .map(|i| i.into_rgba_f32().collect::<Vec<_>>())
                    .unwrap_or_else(|| vec![[1.; 4]; points.len()]);
                let ids = rd
                    .read_indices()
                    .map(|i| i.into_u32().collect::<Vec<_>>())
                    .unwrap_or_else(|| (0..points.len() as u32).collect());
                // Keep whole triangles, with local indices under both macroquad draw limits.
                for chunk in ids.chunks(9600) {
                    let mut mesh = Mesh {
                        vertices: vec![],
                        indices: vec![],
                        texture: tex.clone(),
                    };
                    let mut map = std::collections::HashMap::new();
                    let mut subset = vec![];
                    for &id in chunk {
                        let i = id as usize;
                        let local = if let Some(&l) = map.get(&i) {
                            l
                        } else {
                            let pt = points.get(i)?;
                            let l = subset.len() as u16;
                            map.insert(i, l);
                            subset.push(Point { ..*pt });
                            let c = Vec4::from_array(mat.base_color_factor())
                                * Vec4::from_array(*color.get(i)?);
                            let rgb = c.truncate().powf(1. / 2.2);
                            let mut v = Vertex::new2(
                                pt.pos,
                                (*uv.get(i)?).into(),
                                Color::new(rgb.x, rgb.y, rgb.z, 1.),
                            );
                            v.color[3] = 254;
                            mesh.vertices.push(v);
                            l
                        };
                        mesh.indices.push(local);
                    }
                    parts.push(Batch {
                        mesh,
                        points: subset,
                        node: node.index(),
                        skin,
                        rough: mat.roughness_factor(),
                        metal: mat.metallic_factor(),
                    });
                }
            }
        }
        if parts.is_empty() {
            return None;
        }
        let mut clips = vec![];
        for anim in g.animations() {
            let mut tracks = vec![];
            let mut length = 0.001_f32;
            for channel in anim.channels() {
                let mode = channel.sampler().interpolation();
                if mode == Interpolation::CubicSpline {
                    continue;
                }
                let rd = channel.reader(buf);
                let keys: Vec<_> = rd.read_inputs()?.collect();
                length = length.max(*keys.last()?);
                let values = match rd.read_outputs()? {
                    ReadOutputs::Translations(v) if v.len() == keys.len() => {
                        Values::Translate(v.map(Vec3::from).collect())
                    }
                    ReadOutputs::Scales(v) if v.len() == keys.len() => {
                        Values::Scale(v.map(Vec3::from).collect())
                    }
                    ReadOutputs::Rotations(v) => {
                        let rot: Vec<_> = v
                            .into_f32()
                            .map(|q| Quat::from_array(q).normalize())
                            .collect();
                        if rot.len() != keys.len() {
                            return None;
                        }
                        Values::Rotate(rot)
                    }
                    _ => continue,
                };
                tracks.push(Track {
                    node: channel.target().node().index(),
                    keys,
                    values,
                    step: mode == Interpolation::Step,
                });
            }
            if !tracks.is_empty() {
                // Blender often exports frame 1 at 1/fps instead of zero.
                let offset = tracks
                    .iter()
                    .map(|tr| tr.keys[0])
                    .fold(f32::INFINITY, f32::min);
                for tr in &mut tracks {
                    for k in &mut tr.keys {
                        *k -= offset
                    }
                }
                length = (length - offset).max(0.001);
                clips.push(Clip {
                    name: anim.name().unwrap_or("").to_lowercase(),
                    tracks,
                    length,
                })
            }
        }
        Some(Self {
            pose: rest.clone(),
            previous: rest.clone(),
            world: vec![Mat4::IDENTITY; rest.len()],
            rest,
            order,
            parts,
            skins,
            clips,
            current: usize::MAX,
            start: 0.,
        })
    }
    fn animate(&mut self, t: f32, state: &str) {
        let find = |name: &str| self.clips.iter().position(|c| c.name.contains(name));
        let index = find(state).or_else(|| find("idle")).unwrap_or(0);
        if self.current != index || t < self.start {
            self.previous.clone_from(&self.pose);
            self.start = t;
            self.current = index;
        }
        let elapsed = t - self.start;
        self.pose.clone_from(&self.rest);
        if let Some(c) = self.clips.get(index) {
            for tr in &c.tracks {
                tr.sample(elapsed % c.length, &mut self.pose[tr.node]);
            }
        }
        let k = (elapsed / 0.22).min(1.);
        for &(i, parent) in &self.order {
            if k < 1. {
                self.pose[i] = self.previous[i].mix(self.pose[i], k * k * (3. - 2. * k))
            }
            self.world[i] =
                parent.map_or(Mat4::IDENTITY, |p| self.world[p]) * self.pose[i].matrix();
        }
        for s in &mut self.skins {
            for (m, (i, b)) in s.palette.iter_mut().zip(&s.bind) {
                *m = self.world[*i] * *b
            }
        }
    }
    fn place(&mut self, base: Mat4, eye: Vec3) {
        let key = vec3(0.44, 0.75, 0.52).normalize();
        for part in &mut self.parts {
            let palette = part.skin.map(|i| &self.skins[i].palette);
            for (p, v) in part.points.iter().zip(&mut part.mesh.vertices) {
                let m = if let Some(bones) = palette {
                    let mut m = Mat4::ZERO;
                    for (i, w) in p.j.iter().zip(p.w) {
                        if w > 0. {
                            m += bones[*i as usize] * w
                        }
                    }
                    m
                } else {
                    self.world[part.node]
                };
                let m = base * m;
                v.position = m.transform_point3(p.pos);
                let n = m.transform_vector3(p.n).normalize_or_zero();
                let h = (key + (eye - v.position).normalize_or_zero()).normalize_or_zero();
                let shine = n.dot(h).max(0.).powf(8. + 64. * (1. - part.rough))
                    * (0.08 + 0.26 * part.metal);
                let l = vec3(0.46, 0.42, 0.49)
                    + vec3(0.62, 0.49, 0.35) * n.dot(key).max(0.)
                    + Vec3::splat(shine);
                v.normal = l.extend(0.);
            }
        }
    }
    pub fn draw(&mut self, eye: Vec3, t: f32, talk: bool, worried: bool) {
        self.animate(
            t,
            if talk {
                "talk"
            } else if worried {
                "worry"
            } else {
                "idle"
            },
        );
        let pos = vec3(-1.6, 0., -3.45);
        let d = eye - pos;
        self.place(
            Mat4::from_translation(pos)
                * Mat4::from_rotation_y(d.x.atan2(d.z).clamp(-0.93, 0.93) * 0.35),
            eye,
        );
        for p in &self.parts {
            draw_mesh(&p.mesh)
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn blender_rig_crossfade_and_skin() {
        let mut a = Actor::load(Path::new("tests/fixtures/rig.glb")).unwrap();
        assert_eq!(a.clips.len(), 2);
        assert_eq!(a.skins.len(), 1);
        let mut at = |t, name| {
            a.animate(t, name);
            a.place(Mat4::IDENTITY, Vec3::Z);
            a.parts[0].mesh.vertices[0].position.x
        };
        let rest = at(0., "idle");
        assert_eq!(rest, at(1., "talk"));
        assert!((at(1.5, "talk") - rest - 0.5).abs() < 0.01);
        let start = at(1.5, "idle");
        assert!((start - rest - 0.5).abs() < 0.01);
        assert!((at(1.61, "idle") - rest - 0.25).abs() < 0.01);
        assert_eq!(at(1.8, "idle"), rest);
    }
    #[test]
    fn external_resources_are_scoped_to_model_folder() {
        assert!(data(Path::new("tests/fixtures"), "../../Cargo.toml").is_none());
        assert_eq!(
            data(Path::new("."), "data:application/octet-stream;base64,AAEC").unwrap(),
            [0, 1, 2]
        );
    }
}
