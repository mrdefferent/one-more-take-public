use crate::bridge::*;
use crate::{
    alice::Alice,
    backrooms, foyer, hall,
    hunt::Threat,
    negative::{Exposure, Reel},
    scene::{Block, Builder},
    story::{Run, Stage},
    usher,
};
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
    prints: crate::prints::Prints,
    surfaces: crate::surfaces::Tiles,
    pub blocks: Vec<Block>,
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
    /// 0 = neutral, 1 = warm ambient light.
    pub film: u8,
    /// 0 low, 1 shadows, 2 shadows and MSAA.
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
fn parts(ms: &[Mesh]) {
    transformed(ms, Mat4::IDENTITY)
}
fn transformed(ms: &[Mesh], matrix: Mat4) {
    for m in ms {
        static_mesh(m, matrix)
    }
}
fn doors(door: &[Mesh], open: f32) {
    for side in [-1., 1.] {
        let (a, b) = hinge(side, open);
        let center = (a + b) * 0.5;
        let yaw = -side * FRAC_PI_2 * open + if side < 0. { std::f32::consts::PI } else { 0. };
        transformed(
            door,
            Mat4::from_translation(vec3(center.x, 0., center.y)) * Mat4::from_rotation_y(yaw),
        );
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

            prints: crate::prints::Prints::new(),
            surfaces,
            blocks,
        }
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
        let detail = f.quality > 0;
        let cam = Lens {
            position: eye,
            target: eye + dir,
            fovy: if f.title {
                0.77
            } else if f.zoom {
                0.66
            } else if f.peek {
                0.92
            } else {
                1.19
            },
        };
        let playing = !f.title && r.stage == Stage::Screen && r.zone() == 2;
        if playing {
            self.reel.expose(r, eye, f.exposure, &self.hall);
            doors(&self.door, f.exposure.future_open());
        }
        let wing = eye.x > 20.;
        perspective(cam, false);
        lighting(
            f.brightness,
            f.film,
            f.quality,
            r.lamp && !f.title,
            f.flash,
            if f.reduced { 0. } else { f.scare },
            f.puzzle,
        );
        if wing {
            parts(&self.wing)
        } else {
            if !f.title && (eye.z > -6.6 || f.open > 0.) {
                parts(&self.foyer);
                self.prints.foyer();
                if detail && !f.reduced {
                    foyer::rain(t);
                }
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
                doors(&self.door, f.open);
            }
        }
        if !f.title && eye.x < 0. && eye.z < -5. {
            crate::darkroom::props(r)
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
                .draw(vec3(-4.7, 0., -0.84), eye, t, f.talking, worry);
        }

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
