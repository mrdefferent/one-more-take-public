use crate::{
    alice::Alice,
    backrooms, foyer, hall,
    hunt::Threat,
    negative::{Exposure, Reel},
    scene::{self, Block, Builder},
    story::{Run, Stage},
    usher,
};
use macroquad::prelude::*;
use std::f32::consts::FRAC_PI_2;
pub fn direction(yaw: f32, pitch: f32) -> Vec3 {
    vec3(
        yaw.sin() * pitch.cos(),
        pitch.sin(),
        -yaw.cos() * pitch.cos(),
    )
}
pub fn hinge(side: f32, open: f32) -> (Vec2, Vec2) {
    let angle = FRAC_PI_2 * open;
    let pivot = vec2(3.75 + side * 1.20, -5.06);
    (
        pivot,
        pivot + vec2(-side * angle.cos(), -angle.sin()) * 1.19,
    )
}
pub fn on_door(p: Vec2, open: f32) -> bool {
    if (p.y + 5.).abs() > 1.65 {
        return false;
    }
    [-1., 1.].iter().any(|&side| {
        let (a, b) = hinge(side, open);
        let v = b - a;
        p.distance(a + v * ((p - a).dot(v) / v.length_squared()).clamp(0., 1.)) < 0.305
    })
}
fn door_leaf() -> Vec<Mesh> {
    let mut b = Builder::default();
    b.box3(0., 1.325, 0., 1.19, 2.65, 0.105, 0x884a30);
    for s in [-1., 1.] {
        for (y, h) in [(0.485, 0.57), (1.697, 1.58)] {
            b.box3(0., y, s * 0.055, 0.981, h, 0.02, 0x512b23);
            for i in -9..=9 {
                b.box3(
                    i as f32 * 0.048,
                    y,
                    s * 0.075,
                    0.05,
                    h - 0.072,
                    0.035,
                    if i % 2 == 0 { 0x8a1728 } else { 0x671724 },
                )
            }
            for a in [-1., 1.] {
                b.box3(0., y + h * 0.5 * a, s * 0.079, 0.98, 0.021, 0.021, 0xc79151);
                b.box3(a * 0.49, y, s * 0.079, 0.021, h, 0.021, 0xc79151)
            }
        }
        b.box3(-0.471, 1.21, s * 0.115, 0.088, 0.45, 0.09, 0xe9af62);
        b.box3(-0.464, 1.21, s * 0.168, 0.037, 0.39, 0.036, 0xffdb8f);
        b.box3(0., 0.103, s * 0.062, 1.17, 0.148, 0.024, 0x9d6a3f);
    }
    b.finish(0.945)
}
pub struct View {
    foyer: Vec<Mesh>,
    hall: Vec<Mesh>,
    wing: Vec<Mesh>,
    door: Vec<Mesh>,
    key: Vec<Mesh>,
    reel: Reel,
    usher: usher::Motion,
    ticket: Vec<Mesh>,
    stub: Vec<Mesh>,
    seat: Vec<Mesh>,
    alice: Alice,
    actor: (Option<crate::actor::Actor>, &'static str),
    mat: Material,
    prints: crate::prints::Prints,
    surfaces: crate::surfaces::Tiles,
    film: Material,
    blur: Material,
    glow: RenderTarget,
    last_view: Option<(Vec3, Vec3, bool, bool)>,
    grade: f32,
    smooth: bool,
    quality: u8,
    pub blocks: Vec<Block>,
    target: RenderTarget,
}
pub struct Frame {
    pub cans: Option<[(Vec3, f32); 4]>,
    pub shot: Option<crate::game::Shot>,
    pub pull: f32,
    pub eye: Vec3,
    pub dir: Vec3,
    pub title: bool,
    pub talking: bool,
    pub zoom: bool,
    pub peek: bool,
    /// 0 = plain image, 1 = film look, 2 = split screen for comparing the two.
    pub film: u8,
    /// 0 low, 1 medium, 2 high: render resolution, glow and dust.
    pub quality: u8,
    pub double: bool,
    pub visitors: [Option<Vec2>; 2],
    pub flash: f32,
    pub grip: Option<f32>,
    pub puzzle: bool,
    pub time: f32,
    pub open: f32,
    pub scare: f32,
    pub danger: Threat,
    pub exposure: Exposure,
    pub brightness: f32,
    pub reduced: bool,
}
fn parts(meshes: &[Mesh]) {
    for m in meshes {
        draw_mesh(m)
    }
}
fn transformed(meshes: &[Mesh], transform: Mat4) {
    // Macroquad copies the model matrix into the draw call before returning.
    unsafe {
        get_internal_gl().quad_gl.push_model_matrix(transform);
    }
    parts(meshes);
    unsafe {
        get_internal_gl().quad_gl.pop_model_matrix();
    }
}
impl View {
    pub fn new() -> Self {
        let surfaces = crate::surfaces::Tiles::new();
        let mut blocks = vec![];
        let mut room = |make: fn(&mut Builder), ambient| {
            let mut b = Builder::default();
            make(&mut b);
            blocks.append(&mut b.blocks);
            b.bake(ambient, Some(&surfaces))
        };
        let foyer = room(foyer::build, 0.40);
        let hall = room(hall::build, 0.315);
        let wing = room(backrooms::build, 0.29);
        let mut b = Builder::default();
        foyer::key(&mut b);
        let key = b.finish(1.2);
        let mut b = Builder::default();
        hall::cushion(&mut b, 0., 0., 0xa32635);
        let seat = b.bake(0.51, Some(&surfaces));
        let slip = |stub| {
            let mut b = Builder::default();
            hall::ticket(&mut b, stub);
            b.bake(0.61, Some(&surfaces))
        };
        let target = Self::make_target(1);
        let mat = scene::material();

        Self {
            foyer,
            hall,
            wing,
            key,
            reel: Reel::new(),
            seat,
            ticket: slip(false),
            stub: slip(true),
            usher: usher::Motion::default(),
            door: door_leaf(),
            alice: Alice::new(),
            actor: crate::actor::Actor::alice(),
            mat,
            prints: crate::prints::Prints::new(),
            surfaces,
            film: scene::film(),
            blur: scene::bloom(),
            glow: render_target(480, 270),
            last_view: None,
            grade: 0.5,
            smooth: false,
            quality: 1,
            blocks,
            target,
        }
    }
    /// Internal render size for each quality level.
    pub const SIZES: [(u32, u32); 3] = [(640, 360), (960, 540), (1280, 720)];
    fn make_target(quality: u8) -> RenderTarget {
        let (w, h) = Self::SIZES[quality.min(2) as usize];
        let target = render_target_ex(
            w,
            h,
            RenderTargetParams {
                depth: true,
                sample_count: 1,
            },
        );
        target.texture.set_filter(FilterMode::Nearest);
        target
    }
    pub fn actor_status(&self) -> &'static str {
        self.actor.1
    }
    pub fn reload(&mut self) {
        self.actor = crate::actor::Actor::alice();
    }
    pub fn render(&mut self, r: &Run, f: Frame) {
        let t = f.time;
        let (eye, dir) = if f.title {
            let eye = vec3(
                1.12 + 0.26 * (t * 0.09).sin(),
                1.98,
                -9.1 + 0.35 * (t * 0.12).sin(),
            );
            (eye, (vec3(-0.31, 2.41, -24.) - eye).normalize())
        } else {
            (f.eye, f.dir)
        };
        let aspect = screen_width() / screen_height();
        let (_, h) = Self::SIZES[f.quality as usize];
        let w = (h as f32 * aspect).round().clamp(320., 2560.) as u32;
        if self.quality != f.quality || self.target.texture.width() as u32 != w {
            self.surfaces.filter(f.quality > 0);
            self.quality = f.quality;
            self.target = render_target_ex(
                w,
                h,
                RenderTargetParams {
                    depth: true,
                    sample_count: 1,
                },
            );
            self.target.texture.set_filter(FilterMode::Nearest);
            self.glow = render_target(w / 2, h / 2);
            self.smooth = false;
            self.last_view = None;
        }
        let key = (eye, dir, r.lamp, f.reduced);
        if f.puzzle && self.last_view == Some(key) {
            self.present(r, f);
            return;
        }
        self.last_view = (!f.title).then_some(key);
        let detail = f.quality > 0 && (eye.x > 20. || eye.z < -5.);
        let cam = Camera3D {
            position: eye,
            target: eye + dir,
            up: Vec3::Y,
            aspect: Some(aspect),
            z_near: 0.035,
            z_far: 70.,
            fovy: if f.title {
                0.77
            } else if f.zoom {
                0.66
            } else if f.peek {
                0.92
            } else {
                1.19
            },
            render_target: Some(self.target.clone()),
            ..Default::default()
        };
        let playing = !f.title && r.stage == Stage::Screen && r.zone() == 2;
        if playing {
            self.reel.expose(r, eye, f.exposure, &self.hall);
        }
        set_camera(&cam);
        clear_background(Color::from_hex(0x07060a));
        let wing = eye.x > 20.;
        let dark = eye.z < -5. || wing;
        let flicker = if f.reduced || !dark {
            1.
        } else if f.scare > 0. {
            1. - 0.43 * (f.scare.min(2.) * 1.57).sin().abs()
        } else {
            1.
        };
        let hall_level = match r.stage {
            Stage::Seats => 0.77,
            Stage::Case | Stage::Power => 0.54,
            Stage::Mic => 0.67,
            Stage::Show => 0.49,
            Stage::Screen => 0.23,
            Stage::Stub | Stage::Warn => 0.36,
            _ => 1.,
        };
        self.mat.set_uniform(
            "Night",
            vec4(
                if f.title { 0. } else { 1. },
                hall_level,
                if playing { f.exposure.fade() } else { 0. },
                if r.haunt() { 0.61 } else { 1. },
            ),
        );
        // Fluorescent tubes fail locally as the patrol passes underneath.
        let shadow = if r.haunt() && !r.usher_gone && !f.title && !f.reduced {
            f.danger.pos
        } else {
            vec2(-80., 0.)
        };
        self.mat.set_uniform(
            "Shadow",
            vec4(
                shadow.x,
                shadow.y,
                t,
                if r.stage == Stage::Mic { 1. } else { 0. },
            ),
        );
        let [a, b] = f.visitors.map(|v| v.unwrap_or(vec2(-80., 0.)));
        self.mat.set_uniform("Guests", vec4(a.x, a.y, b.x, b.y));
        let spark = f
            .shot
            .filter(|_| !f.reduced && wing && !f.title)
            .map_or(Vec4::ZERO, |s| {
                s.pos.extend(if s.burst > 0. {
                    s.burst * if s.heavy { 4. } else { 1.4 }
                } else if s.heavy {
                    0.55
                } else {
                    0.3
                })
            });
        self.mat.set_uniform("Spark", spark);
        self.mat.set_uniform("Eye", eye.extend(flicker));
        self.mat
            .set_uniform("Beam", dir.extend(if !f.title && r.lamp { 1. } else { 0. }));
        self.mat.set_uniform(
            "Air",
            if wing {
                vec4(0.009, 0.018, 0.024, 0.0058)
            } else if dark && !f.title {
                vec4(0.013, 0.018, 0.029, 0.0026)
            } else {
                vec4(0.088, 0.055, 0.064, 0.00072)
            },
        );
        self.mat.set_uniform(
            "Detail",
            vec4(
                (f.quality > 0) as u8 as f32,
                detail as u8 as f32,
                playing as u8 as f32,
                f.flash,
            ),
        );
        gl_use_material(&self.mat);
        if wing {
            parts(&self.wing)
        } else {
            if !f.title && (eye.z > -6.6 || f.open > 0.) {
                parts(&self.foyer);
                if r.stage < Stage::First {
                    parts(&self.key)
                }
            }
            if f.title || eye.z < -4.95 || f.open > 0. {
                parts(&self.hall);
                {
                    for (i, (x, z)) in [(5.36, -10.7), (2.14, -15.08), (10.46, -19.46)]
                        .into_iter()
                        .enumerate()
                    {
                        let place = Mat4::from_translation(vec3(x, 0., z));
                        let hinge = vec3(0., 0.474, 0.107);
                        let a = if f.title { 0. } else { f.exposure.folds[i] };
                        let angle = a * a * (3. - 2. * a) * 1.33;
                        transformed(
                            &self.seat,
                            place
                                * Mat4::from_translation(hinge)
                                * Mat4::from_rotation_x(angle)
                                * Mat4::from_translation(-hinge),
                        );
                        if f.title {
                            continue;
                        }
                        if i == 0 && r.stage == Stage::Stub {
                            transformed(&self.stub, place)
                        } else if [r.stage <= Stage::First, r.seats & 1 == 0, r.seats & 2 == 0][i] {
                            transformed(&self.ticket, place)
                        }
                    }
                }
            }
            if !f.title {
                for side in [-1., 1.] {
                    let (a, b) = hinge(side, f.open);
                    let center = (a + b) * 0.5;
                    let yaw = -side * FRAC_PI_2 * f.open
                        + if side < 0. { std::f32::consts::PI } else { 0. };
                    transformed(
                        &self.door,
                        Mat4::from_translation(vec3(center.x, 0., center.y))
                            * Mat4::from_rotation_y(yaw),
                    );
                }
            }
        }
        self.prints.room(wing, eye);
        let visible = !wing && !f.title && (eye.z > -6.6 || f.open > 0.);
        let worry = r.stage >= Stage::Warn && r.stage < Stage::Finish;
        if visible {
            if let Some(a) = &mut self.actor.0 {
                a.draw(eye, t, f.talking, worry);
            }
        }
        if visible && self.actor.0.is_none() {
            self.alice
                .draw(vec3(-1.6, 0., -3.45), eye, t, f.talking, worry);
        }
        gl_use_default_material();
        if wing && !f.title {
            if let Some(cans) = f.cans {
                for (pos, roll) in cans {
                    if eye.distance_squared(pos) > 144. {
                        continue;
                    }
                    let color = if r.lamp { 0x706e65 } else { 0x343539 };
                    draw_cylinder(
                        pos - Vec3::Y * 0.046,
                        0.143,
                        0.143,
                        0.086,
                        None,
                        Color::from_hex(color),
                    );
                    draw_cylinder(
                        pos + Vec3::Y * 0.033,
                        0.148,
                        0.148,
                        0.015,
                        None,
                        Color::from_hex(0x565954),
                    );
                    draw_cube(
                        pos + vec3(0.078 * roll.sin(), 0.05, 0.078 * roll.cos()),
                        vec3(0.058, 0.004, 0.029),
                        None,
                        Color::from_hex(0x9a693f),
                    );
                }
            }
            for (i, p) in f.visitors.iter().enumerate() {
                if let Some(p) = p {
                    usher::visitor(i, *p, eye, t, if r.lamp { 0.83 } else { 0.38 } + f.flash);
                }
            }
            if f.double {
                self.alice.draw(vec3(40., 0., -7.), eye, t, false, true);
            }
        }
        if playing {
            self.reel.project(f.exposure, f.reduced);
        }
        if !f.title && (f.grip.is_some() || (r.haunt() && !r.usher_gone)) {
            let p = f.danger.pos;
            let delta = vec3(p.x, 1.46, p.y) - eye;
            let d = delta.length();
            let beam = if r.lamp {
                ((dir.dot(delta.normalize_or_zero()) - 0.89) / 0.105).clamp(0., 1.)
                    / (1. + 0.021 * d * d)
            } else {
                0.
            };
            let light = (0.19 * (1. - d / 10.).clamp(0., 1.) + beam).min(1.);
            self.usher.grab(f.grip);
            let light = if f.grip.is_some() {
                if f.reduced {
                    0.71
                } else {
                    0.13 + 0.87 * ((f.grip.unwrap_or_default() - 0.49) * 5.).clamp(0., 1.)
                }
            } else if f.peek {
                light.max(0.52)
            } else {
                light
            };
            self.usher
                .draw(vec3(p.x, 0., p.y), f.danger.yaw, t, f.danger.chase, light);
        } else {
            self.usher = usher::Motion::default();
        }
        if wing
            && detail
            && !f.reduced
            && r.stage >= Stage::Tape
            && eye.distance(vec3(28., 1.5, -15.)) < 7.
        {
            for x in [27.637, 28.363] {
                for j in 0..3 {
                    let a = t * 2.8 + j as f32 * 2.094;
                    draw_sphere(
                        vec3(x + a.cos() * 0.179, 1.535 + a.sin() * 0.179, -15.153),
                        0.019,
                        None,
                        Color::from_hex(0x837357),
                    );
                }
            }
        }
        if detail && !f.reduced && r.lamp {
            for i in 0..60 {
                let a = i as f32 * 2.41;
                let p = eye.floor()
                    + vec3(
                        3. * a.sin(),
                        (a * 0.43 + t * 0.06) % 3. - 1.,
                        3. * (a * 3.11).cos(),
                    );
                let v = p - eye;
                if v.length_squared() > 0.24 && dir.dot(v.normalize_or_zero()) > 0.95 {
                    draw_cube(
                        p,
                        vec3(0.006, 0.006, 0.006),
                        None,
                        Color::new(0.76, 0.84, 0.88, 0.33),
                    );
                }
            }
        }
        if detail && !f.reduced && !wing && playing {
            for i in 0..if f.quality == 2 { 92 } else { 48 } {
                let a = i as f32 * 2.339;
                let p = vec3(
                    3.7 + 5.6 * (a * 7.92).sin() + 0.27 * (t * 0.21 + a).cos(),
                    (a + t * 0.055) % 4.9,
                    -10. - (a * 8.6) % 13.,
                );
                draw_cube(
                    p,
                    vec3(0.012, 0.012, 0.011),
                    None,
                    Color::new(1., 0.86, 0.65, 0.37),
                )
            }
        }
        if wing && !f.title && !f.peek && !f.zoom && f.grip.is_none() {
            if let Some(shot) = f.shot {
                usher::projectile(shot, f.reduced);
            }
            usher::hands(r, &f, &self.surfaces);
        }
        if f.quality > 0 {
            let size = vec2(self.glow.texture.width(), self.glow.texture.height());
            let mut cam = Camera2D::from_display_rect(Rect::new(0., 0., size.x, size.y));
            cam.render_target = Some(self.glow.clone());
            set_camera(&cam);
            self.blur
                .set_uniform("StepUV", vec4(1. / size.x, 1. / size.y, 0., 0.));
            gl_use_material(&self.blur);
            draw_texture_ex(
                &self.target.texture,
                0.,
                0.,
                WHITE,
                DrawTextureParams {
                    dest_size: Some(size),
                    flip_y: true,
                    ..Default::default()
                },
            );
            gl_use_default_material();
        }
        self.present(r, f);
    }
    fn present(&mut self, r: &Run, f: Frame) {
        let t = f.time;
        self.film.set_texture("Glow", self.glow.texture.clone());
        set_default_camera();
        clear_background(BLACK);
        // Warm where it is safe, cold where something hunts you. Eased so zone changes fade.
        let goal = if f.title {
            0.5
        } else if f.danger.chase {
            -1.
        } else {
            match r.zone() {
                1 => 0.6,
                2 => 0.25,
                _ => -0.55,
            }
        };
        self.grade += (goal - self.grade) * (1. - (-get_frame_time().min(0.1) * 1.6).exp());
        let smooth = f.film == 1;
        if smooth != self.smooth {
            self.smooth = smooth;
            self.target.texture.set_filter(if smooth {
                FilterMode::Linear
            } else {
                FilterMode::Nearest
            })
        }
        self.film.set_uniform(
            "Scene",
            vec4(
                if f.reduced { 0. } else { t },
                f.title as u8 as f32,
                if f.peek {
                    (f.brightness + 0.37).min(1.)
                } else {
                    f.brightness
                },
                f.film as f32,
            ),
        );
        self.film.set_uniform(
            "Look",
            vec4(
                self.grade,
                1. / self.target.texture.width(),
                1. / self.target.texture.height(),
                if f.reduced { 0. } else { 1. },
            ),
        );
        // Glow is prefiltered at half resolution.
        self.film
            .set_uniform("Fx", vec4((self.quality > 0) as u8 as f32, 0., 0., 0.));
        gl_use_material(&self.film);
        draw_texture_ex(
            &self.target.texture,
            0.,
            0.,
            WHITE,
            DrawTextureParams {
                dest_size: Some(vec2(screen_width(), screen_height())),
                flip_y: true,
                ..Default::default()
            },
        );
        gl_use_default_material();
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn two_leaves_open_towards_opposite_jambs() {
        let mid = vec2(3.75, -5.06);
        assert!(on_door(mid, 0.));
        assert!(!on_door(mid, 1.));
        for s in [-1., 1.] {
            let (a, b) = hinge(s, 1.);
            assert!((a.x - b.x).abs() < 0.0001);
            assert!(b.y < a.y);
            assert!(on_door(b, 1.));
        }
    }
}
