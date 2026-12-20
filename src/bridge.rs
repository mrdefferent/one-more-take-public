//! CPU batches shared by the authored rooms, characters and the Bevy renderer.
//! Command buffers are local to the main-thread gameplay system.
use bevy::prelude::ButtonInput;
pub use bevy::{
    math::{ivec3, vec2, vec3, vec4, IVec3, Mat3, Mat4, Quat, Vec2, Vec3, Vec3Swizzles, Vec4},
    prelude::{KeyCode, MouseButton},
};
use std::{cell::RefCell, sync::Arc};
mod canvas;
pub use canvas::*;
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Color(pub [u8; 4]);
pub const WHITE: Color = Color([255; 4]);
impl Color {
    pub fn new(r: f32, g: f32, b: f32, a: f32) -> Self {
        Self([r, g, b, a].map(|x| (255. * x).round() as u8))
    }
    pub fn from_rgba(r: u8, g: u8, b: u8, a: u8) -> Self {
        Self([r, g, b, a])
    }
    pub fn from_hex(c: u32) -> Self {
        Self([(c >> 16) as u8, (c >> 8) as u8, c as u8, 255])
    }
}
impl From<Color> for [u8; 4] {
    fn from(c: Color) -> Self {
        c.0
    }
}
#[derive(Clone, Copy)]
pub struct Vertex {
    pub position: Vec3,
    pub uv: Vec2,
    pub color: [u8; 4],
    pub normal: Vec4,
}
impl Vertex {
    pub fn new2(position: Vec3, uv: Vec2, c: Color) -> Self {
        Self {
            position,
            uv,
            color: c.0,
            normal: Vec4::ZERO,
        }
    }
}
#[derive(Clone, Default)]
pub struct Mesh {
    pub vertices: Vec<Vertex>,
    pub indices: Vec<u16>,
    pub texture: Option<Texture2D>,
}
pub use image::ImageFormat;
#[derive(Clone)]
pub struct Image {
    pub width: u16,
    pub height: u16,
    pub bytes: Vec<u8>,
}
impl Image {
    pub fn gen_image_color(width: u16, height: u16, c: Color) -> Self {
        Self {
            width,
            height,
            bytes: c.0.repeat(width as usize * height as usize),
        }
    }
    pub fn from_file_with_format(
        b: &[u8],
        _: Option<ImageFormat>,
    ) -> Result<Self, image::ImageError> {
        let im = image::load_from_memory(b)?.into_rgba8();
        Ok(Self {
            width: im.width() as u16,
            height: im.height() as u16,
            bytes: im.into_raw(),
        })
    }
    pub fn set_pixel(&mut self, x: u32, y: u32, c: Color) {
        let i = 4 * (y * self.width as u32 + x) as usize;
        self.bytes[i..i + 4].copy_from_slice(&c.0)
    }
    #[cfg(test)]
    pub fn get_pixel(&self, x: u32, y: u32) -> Color {
        let i = 4 * (y * self.width as u32 + x) as usize;
        Color(self.bytes[i..i + 4].try_into().unwrap())
    }
    #[cfg(test)]
    pub fn export_png(&self, p: &str) {
        image::save_buffer(
            p,
            &self.bytes,
            self.width.into(),
            self.height.into(),
            image::ColorType::Rgba8,
        )
        .unwrap()
    }
}
#[derive(Clone)]
pub struct Texture2D(pub Arc<Image>);
impl Texture2D {
    pub fn from_rgba8(width: u16, height: u16, b: &[u8]) -> Self {
        Self(Arc::new(Image {
            width,
            height,
            bytes: b.to_vec(),
        }))
    }
    pub fn from_file_with_format(b: &[u8], f: Option<ImageFormat>) -> Self {
        Self(Arc::new(Image::from_file_with_format(b, f).unwrap()))
    }
    pub fn from_image(i: &Image) -> Self {
        Self(Arc::new(i.clone()))
    }
    pub fn projection() -> Self {
        Self::from_rgba8(0, 0, &[])
    }
    pub fn width(&self) -> f32 {
        self.0.width.into()
    }
    pub fn height(&self) -> f32 {
        self.0.height.into()
    }
}
#[derive(Default, Clone, Copy)]
pub struct Lens {
    pub position: Vec3,
    pub target: Vec3,
    pub fovy: f32,
}
#[derive(Default)]
pub struct Buffer {
    pub dt: f32,
    pub size: Vec2,
    pub cursor: Vec2,
    pub delta: Vec2,
    pub wheel: f32,
    pub time: f64,
    pub keys: ButtonInput<KeyCode>,
    pub buttons: ButtonInput<MouseButton>,
    pub fullscreen: Option<bool>,
    pub grab: Option<bool>,
    pub visible: Option<bool>,
    pub lenses: [Option<Lens>; 2],
    pub pass: usize,
    pub draws: Vec<(usize, usize, Mat4, Option<Mesh>)>,
    pub seen: std::collections::HashSet<usize>,
    pub light: (f32, u8, u8, bool, f32, f32, bool),
    pub sounds: Vec<AudioCommand>,
}
thread_local! {pub static FRAME:RefCell<Buffer>=RefCell::default();}
pub fn perspective(l: Lens, film: bool) {
    FRAME.with_borrow_mut(|b| {
        b.pass = film as usize;
        b.lenses[b.pass] = Some(l)
    })
}
pub fn lighting(v: f32, film: u8, q: u8, lamp: bool, flash: f32, scare: f32, puzzle: bool) {
    FRAME.with_borrow_mut(|b| b.light = (v, film, q, lamp, flash, scare, puzzle))
}
pub fn static_mesh(m: &Mesh, t: Mat4) {
    let id = m as *const Mesh as usize;
    FRAME.with_borrow_mut(|b| {
        let data = b.seen.insert(id).then(|| m.clone());
        b.draws.push((b.pass, id, t, data))
    })
}
pub fn draw_mesh(m: &Mesh) {
    FRAME.with_borrow_mut(|b| b.draws.push((b.pass, 0, Mat4::IDENTITY, Some(m.clone()))))
}
pub fn draw_cube(p: Vec3, s: Vec3, _: Option<&Texture2D>, c: Color) {
    primitive(p, s, c, false)
}
pub fn draw_sphere(p: Vec3, r: f32, _: Option<&Texture2D>, c: Color) {
    primitive(p, Vec3::splat(2. * r), c, true)
}
pub fn draw_cylinder(p: Vec3, r: f32, _top: f32, h: f32, _: Option<&Texture2D>, c: Color) {
    primitive(p, vec3(r, h, r), c, true)
}
fn primitive(p: Vec3, s: Vec3, c: Color, round: bool) {
    let mut b = crate::scene::Builder::default();
    let rgb = u32::from_be_bytes(c.0) >> 8;
    if round {
        b.cyl(p.x, p.y, p.z, s.x, s.y, rgb)
    } else {
        b.box3(p.x, p.y, p.z, s.x, s.y, s.z, rgb)
    }
    for m in b.finish(1.) {
        draw_mesh(&m)
    }
}
pub fn is_key_down(k: KeyCode) -> bool {
    FRAME.with_borrow(|b| b.keys.pressed(k))
}
pub fn is_key_pressed(k: KeyCode) -> bool {
    FRAME.with_borrow(|b| b.keys.just_pressed(k))
}
pub fn is_mouse_button_down(k: MouseButton) -> bool {
    FRAME.with_borrow(|b| b.buttons.pressed(k))
}
pub fn is_mouse_button_pressed(k: MouseButton) -> bool {
    FRAME.with_borrow(|b| b.buttons.just_pressed(k))
}
pub fn is_mouse_button_released(k: MouseButton) -> bool {
    FRAME.with_borrow(|b| b.buttons.just_released(k))
}
pub fn mouse_position() -> (f32, f32) {
    FRAME.with_borrow(|b| b.cursor.into())
}
pub fn mouse_delta_position() -> Vec2 {
    FRAME.with_borrow(|b| -b.delta * 2. / b.size)
}
pub fn mouse_wheel() -> (f32, f32) {
    FRAME.with_borrow(|b| (0., b.wheel))
}
pub fn screen_width() -> f32 {
    FRAME.with_borrow(|b| b.size.x)
}
pub fn screen_height() -> f32 {
    FRAME.with_borrow(|b| b.size.y)
}
pub fn get_time() -> f64 {
    FRAME.with_borrow(|b| b.time)
}
pub fn set_fullscreen(v: bool) {
    FRAME.with_borrow_mut(|b| b.fullscreen = Some(v))
}
pub fn set_cursor_grab(v: bool) {
    FRAME.with_borrow_mut(|b| b.grab = Some(v))
}
pub fn show_mouse(v: bool) {
    FRAME.with_borrow_mut(|b| b.visible = Some(v))
}
pub struct Sound(pub Arc<[u8]>);
pub struct PlaySoundParams {
    pub looped: bool,
    pub volume: f32,
}
pub enum AudioCommand {
    Play(Arc<[u8]>, PlaySoundParams),
    Stop(usize),
    Gain(usize, f32),
}
pub fn load_sound_from_bytes(b: &[u8]) -> Result<Sound, ()> {
    Ok(Sound(Arc::from(b)))
}
pub fn play_sound(s: &Sound, p: PlaySoundParams) {
    FRAME.with_borrow_mut(|b| b.sounds.push(AudioCommand::Play(s.0.clone(), p)))
}
pub fn stop_sound(s: &Sound) {
    FRAME.with_borrow_mut(|b| b.sounds.push(AudioCommand::Stop(s.0.as_ptr() as usize)))
}
pub fn set_sound_volume(s: &Sound, g: f32) {
    FRAME.with_borrow_mut(|b| b.sounds.push(AudioCommand::Gain(s.0.as_ptr() as usize, g)))
}
pub fn get_frame_time() -> f32 {
    FRAME.with_borrow(|b| b.dt)
}
