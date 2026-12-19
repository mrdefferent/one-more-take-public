use macroquad::prelude::*;
pub const CREAM: u32 = 0xffebcd;
pub const GOLD: u32 = 0xeebb82;
pub const FADE: u32 = 0xb19b8d;
pub fn tint(c: u32, a: f32) -> Color {
    Color::new(
        ((c >> 16) & 255) as f32 / 255.,
        ((c >> 8) & 255) as f32 / 255.,
        (c & 255) as f32 / 255.,
        a,
    )
}
// Bounded raster sizes prevent unbounded atlas growth during resizes.
// Glyphs are scaled to the exact requested logical size when drawn.
fn raster(size: f32) -> u16 {
    if size <= 22. {
        24
    } else if size <= 35. {
        34
    } else {
        60
    }
}
pub struct Ui {
    flash: Texture2D,
    negative: Texture2D,
    pub scale: f32,
    pub o: Vec2,
    pub mouse: Vec2,
    font: Font,
    body: Font,
    pub photo: Texture2D,
    warmed: std::cell::Cell<u32>,
}
impl Ui {
    pub fn new() -> Self {
        let font = load_ttf_font_from_bytes(include_bytes!("../../assets/oswald.ttf")).unwrap();
        let body = load_ttf_font_from_bytes(include_bytes!("../../assets/text.ttf")).unwrap();
        let photo = Texture2D::from_file_with_format(
            include_bytes!("../../assets/after-hours.png"),
            Some(ImageFormat::Png),
        );
        photo.set_filter(FilterMode::Linear);
        Self {
            flash: Texture2D::from_file_with_format(
                include_bytes!("../../assets/prints/flash.png"),
                Some(ImageFormat::Png),
            ),
            negative: Texture2D::from_file_with_format(
                include_bytes!("../../assets/prints/visitor1.png"),
                Some(ImageFormat::Png),
            ),
            scale: 1.,
            o: Vec2::ZERO,
            mouse: Vec2::ZERO,
            font,
            body,
            photo,
            warmed: std::cell::Cell::new(0),
        }
    }
    pub fn warm(&self) {
        let dpi = macroquad::miniquad::window::dpi_scale();
        if self.warmed.replace(dpi.to_bits()) == dpi.to_bits() {
            return;
        }
        let glyphs: Vec<_> = (' '..='~')
            .chain('А'..='я')
            .chain("ёЁ—–−«»…•№°×→".chars())
            .collect();
        for size in [24., 34., 60.] {
            self.font
                .populate_font_cache(&glyphs, (size * dpi).ceil() as u16);
        }
        self.body
            .populate_font_cache(&glyphs, (24. * dpi).ceil() as u16);
    }
    pub fn resize(&mut self) {
        self.scale = (screen_width() / 1280.)
            .min(screen_height() / 720.)
            .max(0.05);
        self.o = (vec2(screen_width(), screen_height()) - vec2(1280., 720.) * self.scale) * 0.5;
        self.mouse = (Vec2::from(mouse_position()) - self.o) / self.scale;
    }
    pub fn hover(&self, x: f32, y: f32, w: f32, h: f32) -> bool {
        Rect::new(x, y, w, h).contains(self.mouse)
    }
    pub fn rect(&self, x: f32, y: f32, w: f32, h: f32, c: u32, a: f32) {
        draw_rectangle(
            self.o.x + x * self.scale,
            self.o.y + y * self.scale,
            w * self.scale,
            h * self.scale,
            tint(c, a),
        );
    }
    pub fn shade(&self, a: f32) {
        draw_rectangle(0., 0., screen_width(), screen_height(), tint(0x080607, a))
    }
    pub fn panel(&self, x: f32, y: f32, w: f32, h: f32) {
        self.rect(x, y, w, h, 0x9d7050, 0.8);
        self.rect(x + 1., y + 1., w - 2., h - 2., 0x180f10, 0.99);
        for dx in [x + 12., x + w - 40.] {
            for dy in [y + 12., y + h - 13.] {
                self.rect(dx, dy, 28., 1., GOLD, 0.62)
            }
        }
    }
    pub fn width(&self, v: &str, sz: f32) -> f32 {
        let px = raster(sz);
        measure_text(v, Some(&self.font), px, sz / f32::from(px)).width
    }
    fn print(&self, x: f32, y: f32, v: &str, size: f32, c: u32, font: &Font) {
        draw_text_ex(
            v,
            (self.o.x + x * self.scale).round(),
            (self.o.y + (y + size * 0.86) * self.scale).round(),
            TextParams {
                font: Some(font),
                font_size: raster(size),
                font_scale: size * self.scale / f32::from(raster(size)),
                color: tint(c, 1.),
                ..Default::default()
            },
        );
    }
    pub fn txt(&self, x: f32, y: f32, v: &str, sz: f32, c: u32) {
        self.print(x, y, v, sz, c, &self.font)
    }
    pub fn center(&self, x: f32, y: f32, v: &str, sz: f32, c: u32) {
        self.txt(x - self.width(v, sz) * 0.5, y, v, sz, c)
    }
    pub fn wrap(&self, x: f32, mut y: f32, w: f32, text: &str, sz: f32, c: u32) -> f32 {
        for para in text.split('\n') {
            let mut line = String::new();
            for word in para.split_whitespace() {
                let candidate = format!("{line} {word}");
                if !line.is_empty()
                    && measure_text(
                        &candidate,
                        Some(&self.body),
                        raster(sz),
                        sz * self.scale / f32::from(raster(sz)),
                    )
                    .width
                        > w * self.scale
                {
                    self.print(x, y, &line, sz, c, &self.body);
                    y += sz * 1.45;
                    line.clear()
                }
                if !line.is_empty() {
                    line.push(' ')
                }
                line.push_str(word);
            }
            self.print(x, y, &line, sz, c, &self.body);
            y += sz * 1.45;
        }
        y
    }
    pub fn btn(&self, x: f32, y: f32, w: f32, h: f32, label: &str) -> bool {
        let over = self.hover(x, y, w, h);
        self.rect(x, y, w, h, if over { 0xf7bd7e } else { 0x97755c }, 0.86);
        self.rect(
            x + 1.,
            y + 1.,
            w - 2.,
            h - 2.,
            if over { 0x823a2c } else { 0x221819 },
            0.98,
        );
        if over {
            self.rect(x, y, 4., h, GOLD, 1.)
        }
        let mut sz = (h * 0.54).min(25.);
        sz = (sz * ((w - 12.) / self.width(label, sz).max(1.)).min(1.))
            .floor()
            .max(10.);
        self.center(
            x + w * 0.5,
            y + (h - sz) * 0.46,
            label,
            sz,
            if over { 0xfff6e1 } else { CREAM },
        );
        over && is_mouse_button_pressed(MouseButton::Left)
    }
    pub fn image(&self) {
        let tex = &self.photo;
        let size = vec2(tex.width(), tex.height());
        let fit = (920. / size.x).min(502. / size.y);
        let v = size * fit;
        self.rect(
            630. - v.x * 0.5,
            303. - v.y * 0.5,
            v.x + 20.,
            v.y + 32.,
            0xedd5ac,
            1.,
        );
        draw_texture_ex(
            tex,
            self.o.x + (640. - v.x * 0.5) * self.scale,
            self.o.y + (313. - v.y * 0.5) * self.scale,
            WHITE,
            DrawTextureParams {
                dest_size: Some(v * self.scale),
                ..Default::default()
            },
        )
    }
    pub fn slider(&self, y: f32, label: &str, v: &mut f32) {
        self.txt(406., y, label, 22., CREAM);
        if self.hover(635., y - 5., 248., 40.) && is_mouse_button_down(MouseButton::Left) {
            *v = ((self.mouse.x - 643.) / 228.).clamp(0., 1.)
        }
        self.rect(643., y + 13., 228., 4., 0x654746, 1.);
        self.rect(643., y + 13., 228. * *v, 4., GOLD, 1.);
        self.rect(639. + 228. * *v, y + 5., 8., 21., CREAM, 1.)
    }
}
mod dead;
mod hud;
mod journal;
mod menus;
mod puzzle;
mod settings;
mod title;
use crate::{game::Game, story::*};
