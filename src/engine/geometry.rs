use super::*;
use bevy::{
    image::{ImageAddressMode, ImageSampler, ImageSamplerDescriptor},
    render::{
        mesh::Indices,
        render_resource::{Extent3d, PrimitiveTopology, TextureDimension},
        view::NoFrustumCulling,
    },
};
use std::collections::HashMap;
#[derive(Default)]
pub(super) struct Cache {
    fixed: HashMap<usize, (Handle<Mesh>, Handle<StandardMaterial>)>,
    textures: HashMap<usize, (b::Texture2D, Handle<Image>)>,
    paints: HashMap<(usize, u8, bool), Handle<StandardMaterial>>,
    slots: Vec<Entity>,
}
pub(super) fn upload(img: &b::Texture2D) -> Image {
    let data = &img.0;
    let mut image = Image::new(
        Extent3d {
            width: data.width.into(),
            height: data.height.into(),
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data.bytes.clone(),
        TextureFormat::Rgba8UnormSrgb,
        default(),
    );
    image.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        address_mode_u: ImageAddressMode::Repeat,
        address_mode_v: ImageAddressMode::Repeat,
        ..ImageSamplerDescriptor::linear()
    });
    image
}
fn convert(m: b::Mesh) -> Mesh {
    let mut pos = Vec::new();
    let mut uv = Vec::new();
    let mut color = Vec::new();
    for v in m.vertices {
        pos.push(v.position.to_array());
        uv.push(v.uv.to_array());
        let [r, g, b, _] = v.color;
        let light = if v.normal == Vec4::ZERO || v.normal.w > 0.5 {
            Vec3::ONE
        } else {
            v.normal.truncate().max(Vec3::splat(0.12))
        };
        let rgb = (vec3(r as f32, g as f32, b as f32) / 255. * light).powf(2.2);
        color.push(rgb.extend(1.).to_array());
    }
    Mesh::new(PrimitiveTopology::TriangleList, default())
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, pos)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uv)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, color)
        .with_inserted_indices(Indices::U16(m.indices))
        .with_computed_normals()
}
impl Cache {
    fn batch(
        &mut self,
        m: b::Mesh,
        images: &mut Assets<Image>,
        materials: &mut Assets<StandardMaterial>,
        meshes: &mut Assets<Mesh>,
        film: &Film,
    ) -> (Handle<Mesh>, Handle<StandardMaterial>) {
        let tex = m.texture.as_ref();
        let key = tex.map_or(0, |t| std::sync::Arc::as_ptr(&t.0) as usize);
        let id = m.vertices[0].color[3];
        let unlit = tex.is_some_and(|t| t.0.width == 0)
            || m.vertices
                .iter()
                .all(|v| v.normal == Vec4::ZERO || v.normal.w > 0.5);
        let paint = self
            .paints
            .entry((key, id, unlit))
            .or_insert_with(|| {
                let texture = tex.map(|t| {
                    if t.0.width == 0 {
                        film.0.clone()
                    } else {
                        self.textures
                            .entry(key)
                            .or_insert_with(|| (t.clone(), images.add(upload(t))))
                            .1
                            .clone()
                    }
                });
                materials.add(StandardMaterial {
                    base_color_texture: texture,
                    unlit,
                    cull_mode: None,
                    double_sided: true,
                    perceptual_roughness: match id {
                        5 => 0.39,
                        6 => 0.63,
                        _ => 0.93,
                    },
                    reflectance: 0.1,
                    alpha_mode: match id {
                        11 => AlphaMode::Blend,
                        254 => AlphaMode::Mask(0.45),
                        _ => AlphaMode::Opaque,
                    },
                    ..default()
                })
            })
            .clone();
        (meshes.add(convert(m)), paint)
    }
}
pub(super) fn sync(
    _thread: NonSend<Chapter>,
    mut cmds: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut images: ResMut<Assets<Image>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    film: Res<Film>,
    mut cache: Local<Cache>,
) {
    b::FRAME.with_borrow_mut(|f| {
        let mut n = 0;
        for (pass, id, t, data) in f.draws.drain(..) {
            let (mesh, paint) = if let Some(m) = data {
                if m.indices.is_empty() {
                    continue;
                }
                let pair = cache.batch(m, &mut images, &mut materials, &mut meshes, &film);
                if id != 0 {
                    cache.fixed.insert(id, pair.clone());
                }
                pair
            } else {
                let Some(pair) = cache.fixed.get(&id) else {
                    continue;
                };
                pair.clone()
            };
            let components = (
                Mesh3d(mesh),
                MeshMaterial3d(paint),
                Transform::from_matrix(t),
                RenderLayers::layer(pass),
            );
            if n == cache.slots.len() {
                cache
                    .slots
                    .push(cmds.spawn((components, NoFrustumCulling)).id())
            } else {
                cmds.entity(cache.slots[n]).insert(components);
            }
            n += 1;
        }
        for e in cache.slots.drain(n..) {
            cmds.entity(e).despawn();
        }
    })
}
