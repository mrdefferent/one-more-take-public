use super::*;
use bevy::{
    render::{mesh::Indices, render_resource::PrimitiveTopology},
    sprite::Anchor,
};
use std::collections::HashMap;
#[derive(Default)]
pub(super) struct Atlas {
    fonts: Option<[Handle<Font>; 2]>,
    images: HashMap<usize, Handle<Image>>,
    entities: Vec<Entity>,
    white: Option<Handle<ColorMaterial>>,
}
fn color(c: b::Color) -> Color {
    let [r, g, b, a] = c.0;
    Color::srgba_u8(r, g, b, a)
}
pub(super) fn paint(
    _thread: NonSend<Chapter>,
    mut cmds: Commands,
    mut fonts: ResMut<Assets<Font>>,
    mut images: ResMut<Assets<Image>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
    mut atlas: Local<Atlas>,
) {
    let offset = b::FRAME.with_borrow(|f| f.size * 0.5);
    let xy = |p: Vec2| (p - offset) * vec2(1., -1.);
    let faces = atlas
        .fonts
        .get_or_insert_with(|| {
            [
                include_bytes!("../../assets/oswald.ttf").as_slice(),
                include_bytes!("../../assets/text.ttf").as_slice(),
            ]
            .map(|bytes| fonts.add(Font::try_from_bytes(bytes.to_vec()).unwrap()))
        })
        .clone();
    for e in atlas.entities.drain(..) {
        cmds.entity(e).despawn();
    }
    let mut pos = vec![];
    let mut colors = vec![];
    b::HUD.with_borrow_mut(|list| {
        let mut z = 0.;
        for op in list.drain(..) {
            z += 0.01;
            let layer = RenderLayers::layer(2);
            let entity = match op {
                b::Paint::Label(p, s, body, size, c) => cmds
                    .spawn((
                        Text2d::new(s),
                        TextFont {
                            font: faces[body as usize].clone(),
                            font_size: size,
                            ..default()
                        },
                        TextColor(color(c)),
                        Anchor::TopLeft,
                        Transform::from_translation(xy(p).extend(z)),
                        layer,
                    ))
                    .id(),
                b::Paint::Quad(p, size, c, img, angle) => {
                    if size.min_element() <= 0. {
                        continue;
                    }
                    let mut sprite = Sprite::from_color(color(c), size);
                    if let Some(img) = img {
                        let key = std::sync::Arc::as_ptr(&img.0) as usize;
                        sprite.image = atlas
                            .images
                            .entry(key)
                            .or_insert_with(|| images.add(geometry::upload(&img)))
                            .clone();
                    }
                    cmds.spawn((
                        sprite,
                        Transform::from_translation(xy(p + size * 0.5).extend(z))
                            .with_rotation(Quat::from_rotation_z(-angle)),
                        layer,
                    ))
                    .id()
                }
                b::Paint::Tri(points, c) => {
                    for p in points {
                        pos.push(xy(p).extend(z).to_array());
                        colors.push(color(c).to_linear().to_f32_array());
                    }
                    continue;
                }
            };
            atlas.entities.push(entity);
        }
    });
    if !pos.is_empty() {
        let indices = Indices::U32((0..pos.len() as u32).collect());
        let mesh = Mesh::new(PrimitiveTopology::TriangleList, default())
            .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, pos)
            .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colors)
            .with_inserted_indices(indices);
        let white = atlas
            .white
            .get_or_insert_with(|| materials.add(ColorMaterial::from(Color::WHITE)))
            .clone();
        atlas.entities.push(
            cmds.spawn((
                Mesh2d(meshes.add(mesh)),
                MeshMaterial2d(white),
                RenderLayers::layer(2),
            ))
            .id(),
        );
    }
}
