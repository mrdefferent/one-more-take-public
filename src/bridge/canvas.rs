use super::*;
pub struct Rect(Vec2, Vec2);
impl Rect {
    pub fn new(x: f32, y: f32, w: f32, h: f32) -> Self {
        Self(vec2(x, y), vec2(x + w, y + h))
    }
    pub fn contains(&self, p: Vec2) -> bool {
        p.cmpge(self.0).all() && p.cmple(self.1).all()
    }
}
pub struct Font(pub fontdue::Font, pub bool);
pub fn load_ttf_font_from_bytes(data: &'static [u8]) -> Result<Font, &'static str> {
    Ok(Font(
        fontdue::Font::from_bytes(data, Default::default())?,
        data == include_bytes!("../../assets/text.ttf"),
    ))
}
pub struct Metrics {
    pub width: f32,
}
pub fn measure_text(s: &str, f: Option<&Font>, size: u16, scale: f32) -> Metrics {
    let f = f.unwrap();
    Metrics {
        width: s
            .chars()
            .map(|c| f.0.metrics(c, size as f32).advance_width * scale)
            .sum(),
    }
}
pub struct TextParams<'a> {
    pub font: Option<&'a Font>,
    pub font_size: u16,
    pub font_scale: f32,
    pub color: Color,
}
#[derive(Default)]
pub struct DrawTextureParams {
    pub dest_size: Option<Vec2>,
    pub rotation: f32,
}
pub enum Paint {
    Quad(Vec2, Vec2, Color, Option<Texture2D>, f32),
    Label(Vec2, String, bool, f32, Color),
    Tri([Vec2; 3], Color),
}
thread_local! {pub static HUD:RefCell<Vec<Paint>>=const{RefCell::new(vec![])};}
pub fn draw_text_ex(s: &str, x: f32, y: f32, p: TextParams) {
    let size = p.font_size as f32 * p.font_scale;
    let body = p.font.unwrap().1;
    HUD.with_borrow_mut(|h| {
        h.push(Paint::Label(
            vec2(x, y - size * if body { 0.94 } else { 1.12 }),
            s.into(),
            body,
            size,
            p.color,
        ))
    })
}
pub fn draw_rectangle(x: f32, y: f32, w: f32, h: f32, c: Color) {
    HUD.with_borrow_mut(|q| q.push(Paint::Quad(vec2(x, y), vec2(w, h), c, None, 0.)))
}
pub fn draw_circle(x: f32, y: f32, r: f32, c: Color) {
    draw_rectangle(x - r, y - r, 2. * r, 2. * r, c)
}
pub fn draw_texture_ex(t: &Texture2D, x: f32, y: f32, c: Color, p: DrawTextureParams) {
    HUD.with_borrow_mut(|q| {
        q.push(Paint::Quad(
            vec2(x, y),
            p.dest_size.unwrap(),
            c,
            Some(t.clone()),
            p.rotation,
        ))
    })
}
pub fn draw_triangle(a: Vec2, b: Vec2, c: Vec2, t: Color) {
    HUD.with_borrow_mut(|q| q.push(Paint::Tri([a, b, c], t)))
}
