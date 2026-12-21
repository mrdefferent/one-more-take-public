//! October cinema, public foyer. All measurements in metres.
//! The hall leaves and the people are animated by the scene owner.
#![allow(clippy::too_many_arguments)] // Geometry calls keep coordinates, dimensions and pigment together.
use crate::{scene::Builder, surfaces::Material as Mat};
use std::f32::consts::PI;

const WALNUT: u32 = 0x76402c;
const DARK: u32 = 0x391e20;
const TRIM: u32 = 0x9b5737;
const BRASS: u32 = 0xd79b56;
const GILT: u32 = 0xffda91;
const VELVET: u32 = 0x832337;
const INK: u32 = 0x261b20;
const IVORY: u32 = 0xffe9b0;

// A wall's local right and inward axes. The origins are on the finished face.
#[derive(Clone, Copy)]
struct Face {
    x: f32,
    z: f32,
    dx: f32,
    dz: f32,
}
impl Face {
    fn front(x: f32, z: f32) -> Self {
        Self {
            x,
            z,
            dx: 1.,
            dz: 0.,
        }
    }
    fn at(self, u: f32, t: f32) -> (f32, f32) {
        (
            self.x + u * self.dx - t * self.dz,
            self.z + u * self.dz + t * self.dx,
        )
    }
    fn offset(self, u: f32, t: f32) -> Self {
        let (x, z) = self.at(u, t);
        Self { x, z, ..self }
    }
    fn size(self, w: f32, d: f32) -> (f32, f32) {
        if self.dx == 0. {
            (d, w)
        } else {
            (w, d)
        }
    }
    fn slab(self, b: &mut Builder, u: f32, y: f32, t: f32, w: f32, h: f32, d: f32, c: u32) {
        let (x, z) = self.at(u, t);
        let (w, d) = self.size(w, d);
        b.box3(x, y, z, w, h, d, c);
    }
    fn lit(self, b: &mut Builder, u: f32, y: f32, t: f32, w: f32, h: f32, d: f32, c: u32) {
        let (x, z) = self.at(u, t);
        let (w, d) = self.size(w, d);
        b.glow(x, y, z, w, h, d, c);
    }
    fn sign(self, b: &mut Builder, y: f32, t: f32, w: f32, h: f32, msg: &str, fg: u32, bg: u32) {
        let (x, z) = self.at(0., t);
        b.sign(x, y, z, w, h, (-self.dz).atan2(self.dx), msg, fg, bg);
    }
    fn frame(self, b: &mut Builder, y: f32, t: f32, w: f32, h: f32, th: f32, c: u32) {
        for s in [-1., 1.] {
            self.slab(b, 0., y + s * h * 0.5, t, w + th, th, th, c);
            self.slab(b, s * w * 0.5, y, t, th, h - th, th, c);
        }
    }
    fn sconce(self, b: &mut Builder, y: f32) {
        self.slab(b, 0., y, 0.09, 0.23, 0.53, 0.15, DARK);
        self.lit(b, 0., y, 0.2, 0.167, 0.45, 0.13, 0xffdc99);
        for dy in [-0.245, 0.245] {
            self.slab(b, 0., y + dy, 0.18, 0.22, 0.05, 0.21, BRASS);
        }
        let (x, z) = self.at(0., 0.37);
        b.light(x, y, z, 2.55, 0xffb273, 1.02);
    }
    fn panel(self, b: &mut Builder, w: f32) {
        let (x, z) = self.at(0., -0.09);
        let (a, d) = self.size(w, 0.18);
        b.mat(Mat::Plaster).wall(x, 1.8, z, a, 3.6, d, 0x7f7260);
        b.mat(Mat::Oak);
        self.slab(b, 0., 0.56, 0.027, w, 1.12, 0.065, 0xe2ba95);
        let n = (w / 0.56).round() as i32;
        for i in 0..n {
            let u = ((i as f32 + 0.5) / n as f32 - 0.5) * w;
            self.slab(b, u, 0.52, 0.07, 0.043, 0.96, 0.037, 0x572c25);
            self.slab(b, u, 2.19, 0.008, 0.018, 2.08, 0.019, 0x716354);
        }
        for (y, h, d, c) in [
            (0.08, 0.16, 0.14, DARK),
            (1.09, 0.115, 0.14, TRIM),
            (1.17, 0.026, 0.16, BRASS),
            (3.43, 0.34, 0.18, WALNUT),
            (3.25, 0.045, 0.2, BRASS),
            (3.53, 0.105, 0.24, DARK),
        ] {
            self.slab(b, 0., y, d * 0.5, w, h, d, c);
        }
    }
}

pub fn build(b: &mut Builder) {
    let north = Face::front(0., -5.);
    let south = Face {
        x: 0.,
        z: 6.,
        dx: -1.,
        dz: 0.,
    };
    let west = Face {
        x: -7.,
        z: 0.,
        dx: 0.,
        dz: -1.,
    };
    let east = Face {
        x: 7.,
        z: 0.,
        dx: 0.,
        dz: 1.,
    };
    north.offset(-2.225, 0.).panel(b, 9.55);
    north.offset(5.975, 0.).panel(b, 2.05);
    south.panel(b, 14.);
    east.offset(0.5, 0.).panel(b, 11.);
    west.offset(-0.5, 0.).panel(b, 11.);
    floors_and_lights(b);
    for f in [
        south.offset(-4.65, 0.),
        south.offset(4.65, 0.),
        east.offset(-1.78, 0.),
        west.offset(-4., 0.),
    ] {
        window(b, f);
    }
    entrance(b, south);
    auditorium(b, north.offset(3.75, 0.));
    staff_door(b, east.offset(3.5, 0.));
    b.translated(-3.1, 2.3, kiosk);
    window(b, north.offset(-3.32, 0.));
    b.block(-3.65, -4.32, 1.93, 0.65);
    for x in [-4.29, -3.65, -3.01] {
        for s in [-0.25, 0.25] {
            let a = x + s;
            b.rail(a, 0.02, -4.04, a, 0.47, -4.17, 0.023, BRASS);
            b.rail(a, 0.02, -4.51, a, 0.97, -4.55, 0.023, BRASS);
            b.rail(a, 0.41, -4.09, a, 0.41, -4.56, 0.022, DARK);
        }
        b.mat(Mat::Oak)
            .box3(x, 0.46, -4.3, 0.59, 0.058, 0.47, 0xedbf86);
        for j in 0..4 {
            b.mat(Mat::Oak).box3(
                x,
                0.67 + j as f32 * 0.09,
                -4.53,
                0.59,
                0.083,
                0.045,
                0xf1bf88,
            );
        }
    }
    b.translated(5., 0., wardrobe);
    b.translated(0., 1.65, photobooth);
    telephone(b);
    waiting_area(b);
    // Extend the cloakroom return to carry the adjacent print on the same plane.
    b.mat(Mat::Oak)
        .box3(LEFT_X, 1.8, -4.53, 1.26, 3.6, 0.94, 0x795338);
    b.block(LEFT_X, -4.53, 1.26, 0.94);
    for x in [LEFT_X - 0.605, LEFT_X + 0.605] {
        b.box3(x, 1.8, DISPLAY_Z, 0.032, 3.6, 0.04, BRASS);
    }
    b.box3(LEFT_X, 0.08, DISPLAY_Z, 1.26, 0.16, 0.1, DARK);
    poster(b, north.offset(6.03, 0.), 0.92, 0x8a2d2e);
    poster(b, Face::front(LEFT_X, DISPLAY_Z), LEFT_W, 0x2c5259);
    for f in [
        east.offset(-3.95, 0.),
        east.offset(2.14, 0.),
        west.offset(-2.25, 0.),
        west.offset(0.61, 0.),
    ] {
        f.sconce(b, 2.17);
    }
}

fn floors_and_lights(b: &mut Builder) {
    b.box3(0., -0.075, 0.5, 14., 0.12, 11., 0x433435);
    // Continuous terrazzo with brass expansion joints.
    b.mat(Mat::Terrazzo)
        .box3(0., -0.02, 0.5, 14., 0.04, 11., 0xeadfcd);
    for i in -2..=2 {
        let d = i as f32 * 2.12;
        b.mat(Mat::Brass)
            .box3(d, 0.001, 0.5, 0.018, 0.002, 11., 0xe8be85);
        b.mat(Mat::Brass)
            .box3(0., 0.001, d + 0.5, 14., 0.002, 0.018, 0xe8be85);
    }
    // Runner to the hall.
    {
        let (x, z, w, d) = (3.75, -2.25, 2.37, 5.49);
        b.mat(Mat::Carpet).box3(x, 0.006, z, w, 0.012, d, 0x53242b);
    }
    b.box3(0., 3.655, 0.5, 14., 0.11, 11., 0x9f927d);
    for i in -5..=5 {
        b.box3(i as f32 * 1.26, 3.56, 0.5, 0.082, 0.083, 11., 0xb6a691);
    }
    for j in -4..=4 {
        b.box3(0., 3.55, 0.5 + j as f32 * 1.22, 14., 0.093, 0.084, 0xb6a691);
    }
    for x in [-3.39, 1.33] {
        b.box3(x, 3.51, 0.5, 0.22, 0.18, 11., WALNUT);
        b.box3(x, 3.412, 0.5, 0.085, 0.018, 11., BRASS);
    }
    for z in [-4.23, -0.16, 4.26] {
        b.box3(0., 3.48, z, 14., 0.25, 0.15, WALNUT);
    }
    for x in [-4.94, -1.2, 3.75] {
        for z in [-1.44, 2.62] {
            if (x == -4.94 || x == -1.2) && z < 0. {
                continue;
            }
            b.rail(x, 3.57, z, x, 3.12, z, 0.018, BRASS);
            b.prop(x, 3.11, z, include_bytes!("../assets/models/pendant.quads"));
            b.light(x, 3.1, z, 1.7, 0xffdda0, 0.73);
            b.light(x, 2.53, z, 5.1, 0xffdbac, 0.56);
        }
    }
}

// Rain on the windows with distant apartment lights behind the mullions.
fn window(b: &mut Builder, f: Face) {
    f.slab(b, 0., 2.16, 0.048, 3.07, 2.03, 0.077, 0x20314b);
    for u in [-0.75, 0., 0.75] {
        f.slab(b, u, 2.16, 0.147, 0.051, 1.96, 0.045, DARK);
    }
    f.slab(b, 0., 2.67, 0.156, 3.01, 0.064, 0.06, DARK);
    f.frame(b, 2.17, 0.155, 3.05, 1.99, 0.105, WALNUT);
    f.slab(b, 0., 1.19, 0.194, 3.29, 0.088, 0.23, TRIM);
    for i in -10..=10 {
        f.slab(
            b,
            i as f32 * 0.103,
            0.57,
            0.148,
            0.084,
            0.74,
            0.164,
            0xb2ada1,
        );
    }
    for y in [0.29, 0.86] {
        f.slab(b, 0., y, 0.111, 2.31, 0.064, 0.1, 0xa7a297);
    }
    let (x, z) = f.at(0., 0.46);
    b.light(x, 2.12, z, 3.78, 0x799deb, 0.65);
}

fn entrance(b: &mut Builder, f: Face) {
    f.slab(b, 0., 1.46, 0.12, 4.04, 2.92, 0.177, WALNUT);
    for s in [-1., 1.] {
        let p = f.offset(s * 0.98, 0.21);
        p.slab(b, 0., 1.87, 0.014, 1.73, 1.71, 0.026, 0x21344c);
        for u in [-0.42, 0., 0.42] {
            p.slab(b, u, 1.87, 0.056, 0.048, 1.71, 0.05, DARK);
        }
        p.frame(b, 1.87, 0.061, 1.73, 1.71, 0.071, DARK);
        p.frame(b, 0.55, 0.039, 1.72, 0.64, 0.041, TRIM);
        p.slab(b, -s * 0.81, 1.28, 0.129, 0.047, 0.6, 0.089, BRASS);
        f.offset(s * 2.365, 0.).sconce(b, 2.14);
    }
    f.slab(b, 0., 1.46, 0.239, 0.08, 2.91, 0.094, DARK);
    f.slab(b, 0., 3.058, 0.17, 1.53, 0.4, 0.166, BRASS);
    f.sign(b, 3.06, 0.267, 1.46, 0.337, "В Ы Х О Д", IVORY, 0x255044);
    f.sign(b, 1.78, 0.31, 0.98, 0.238, "ЗАКРЫТО", 0x6b292a, 0xdfc6a4);
    b.box3(0., 0.017, 5.14, 3.94, 0.033, 1.19, 0x3b3032);
    for j in 0..9 {
        b.box3(
            0.,
            0.039,
            4.64 + j as f32 * 0.123,
            3.85,
            0.012,
            0.053,
            0x594548,
        );
    }
}

fn auditorium(b: &mut Builder, f: Face) {
    f.slab(b, 0., 3.125, -0.09, 2.4, 0.95, 0.18, WALNUT);
    f.slab(b, 0., 3.064, 0.145, 2.51, 0.59, 0.256, DARK);
    f.frame(b, 3.064, 0.291, 2.36, 0.48, 0.045, BRASS);
    f.sign(
        b,
        3.064,
        0.302,
        2.319,
        0.431,
        "З А Л   3",
        0x59232a,
        0xffd894,
    );
    for s in [-1., 1.] {
        f.slab(b, 1.28 * s, 1.4, 0.014, 0.15, 2.8, 0.43, TRIM);
        f.slab(b, 1.28 * s, 1.4, 0.243, 0.03, 2.8, 0.03, BRASS);
        if s > 0. {
            f.offset(1.583 * s, 0.).sconce(b, 2.26);
        }
    }
    b.light(3.75, 2.8, -4.55, 2.49, 0xffbc79, 0.74);
}

fn staff_door(b: &mut Builder, f: Face) {
    f.slab(b, 0., 1.28, 0.106, 1.55, 2.56, 0.173, 0x553126);
    f.frame(b, 1.31, 0.21, 1.49, 2.62, 0.105, DARK);
    f.frame(b, 0.69, 0.209, 1.18, 0.9, 0.047, TRIM);
    f.slab(b, 0., 1.978, 0.204, 0.89, 0.48, 0.031, 0x425558);
    for m in -3..=3 {
        f.slab(b, m as f32 * 0.115, 1.978, 0.23, 0.012, 0.48, 0.012, INK);
    }
    f.frame(b, 1.978, 0.224, 0.89, 0.48, 0.045, BRASS);
    f.sign(
        b,
        1.496,
        0.228,
        1.09,
        0.238,
        "СЛУЖЕБНЫЙ ВХОД",
        0xffd894,
        0x452731,
    );
    f.slab(b, 0.59, 1.018, 0.253, 0.078, 0.296, 0.107, BRASS);
    f.slab(b, 0.526, 1.05, 0.322, 0.206, 0.046, 0.057, BRASS);
    f.slab(b, 0., 0.124, 0.22, 1.33, 0.194, 0.042, BRASS);
}

fn kiosk(b: &mut Builder) {
    let f = Face::front(-1.6, -2.32);
    b.block(-1.6, -3.6, 4.14, 2.65);
    for (mat, data) in [
        (
            Mat::Oak,
            include_bytes!("../assets/models/till.quads").as_slice(),
        ),
        (
            Mat::Terrazzo,
            include_bytes!("../assets/models/counter.quads").as_slice(),
        ),
        (
            Mat::Brass,
            include_bytes!("../assets/models/rails.quads").as_slice(),
        ),
        (
            Mat::Ribbed,
            include_bytes!("../assets/models/ribs.quads").as_slice(),
        ),
    ] {
        b.mat(mat).prop(-1.6, 0., -2.31, data);
    }
    b.box3(-1.6, 0.51, -2.71, 3.1, 0.98, 0.53, DARK);
    f.slab(b, 0., 2.862, 0.042, 2.34, 0.602, 0.07, DARK);
    f.frame(b, 2.862, 0.097, 2.295, 0.561, 0.038, BRASS);
    f.sign(b, 2.862, 0.12, 2.26, 0.53, "К А С С А", 0x7f2619, 0xffe7b0);
    // Marquee, fluted posts and velvet curtain.
    for s in [-1., 1.] {
        let x = -1.6 + s * 1.909;
        b.box3(x, 0.54, -3.826, 0.17, 1.08, 1.966, WALNUT);
        b.box3(x, 1.06, -3.826, 0.232, 0.092, 1.966, TRIM);
        Face::front(-1.6 + s * 1.554, -4.485).sconce(b, 1.946);
    }
    // Folded velvet with a deeper shadow at the returns.
    for i in 0..96 {
        let x = -1.6 + (i as f32 - 47.5) * 0.04;
        let fold = (i as f32 * PI / 3. + (x * 4.).sin() * 0.55).sin();
        b.mat(Mat::Fabric).box3(
            x,
            1.69,
            -4.68 + fold * 0.064,
            0.041,
            3.348,
            0.086,
            if fold < -0.2 { 0x35172a } else { 0x741e32 },
        );
    }
    b.mat(Mat::Wood)
        .box3(-0.29, 1.288, -2.442, 0.266, 0.40, 0.042, DARK);
    b.box3(-0.29, 1.107, -2.442, 0.291, 0.04, 0.14, BRASS);
    b.box3(-1.6, 2.508, -3.601, 4.021, 0.125, 2.141, DARK);
    b.light(-1.6, 2.849, -1.65, 3.147, 0xffc18a, 0.76);
    b.light(-1.6, 2.274, -3.069, 2.388, 0xffdfba, 0.72);
    b.light(-1.6, 1.858, -4.211, 2.118, 0xff7047, 0.35);

    // Green banker’s lamp, ledger with a pencil and numbered stubs.
    b.cyl(-2.96, 1.115, -2.72, 0.132, 0.054, BRASS);
    b.cyl(-2.96, 1.346, -2.72, 0.022, 0.428, BRASS);
    b.prop(
        -2.96,
        1.49,
        -2.66,
        include_bytes!("../assets/models/opal.quads"),
    );
    b.rail(-3.146, 1.506, -2.66, -2.774, 1.506, -2.66, 0.017, BRASS);
    b.glow(-2.96, 1.491, -2.66, 0.292, 0.017, 0.147, 0xffebac);
    b.rail(-2.837, 1.494, -2.7, -2.837, 1.311, -2.7, 0.006, BRASS);
    b.light(-2.918, 1.397, -2.601, 1.489, 0xffd380, 1.168);
    b.box3(-2.33, 1.105, -2.59, 0.515, 0.033, 0.327, 0x3f2621);
    for x in [-2.451, -2.209] {
        b.box3(x, 1.129, -2.59, 0.231, 0.022, 0.299, 0xf4dcaa);
        for j in 0..9 {
            let w = 0.119 + (j * 13 % 5) as f32 * 0.017;
            b.box3(
                x - 0.097 + w * 0.5,
                1.143,
                -2.705 + j as f32 * 0.027,
                w,
                0.006,
                0.005,
                0x775c4e,
            );
        }
    }
    b.rail(
        -2.322, 1.155, -2.483, -2.142, 1.155, -2.625, 0.009, 0x9d4338,
    );
    b.box3(-1.877, 1.115, -2.614, 0.123, 0.056, 0.165, INK);
    b.cyl(-1.877, 1.19, -2.614, 0.025, 0.115, BRASS);
    b.cyl(-1.877, 1.27, -2.614, 0.046, 0.074, DARK);
    for i in 0..4 {
        let x = -1.696 + (i as f32) * 0.044;
        let z = -2.512 - (i as f32) * 0.035;
        b.box3(
            x,
            1.092 + i as f32 * 0.006,
            z,
            0.147,
            0.007,
            0.083,
            0xe49a6e,
        );
        b.box3(
            x - 0.048,
            1.097 + i as f32 * 0.006,
            z,
            0.007,
            0.003,
            0.078,
            0x91412c,
        );
    }

    // Tea on a saucer and a portable radio with a lit tuning scale.
    b.cyl(-1.04, 1.1, -2.55, 0.112, 0.022, IVORY);
    b.cyl(-1.04, 1.163, -2.55, 0.072, 0.119, 0xf0dbb1);
    b.cyl(-1.04, 1.224, -2.55, 0.065, 0.005, 0x823d22);
    b.cyl(-1.04, 1.19, -2.55, 0.074, 0.018, 0xb94136);
    b.rail(-1.094, 1.197, -2.55, -1.155, 1.176, -2.55, 0.013, IVORY);
    b.rail(-1.155, 1.176, -2.55, -1.105, 1.133, -2.55, 0.013, IVORY);
    b.box3(-0.55, 1.244, -2.68, 0.552, 0.312, 0.188, WALNUT);
    b.box3(-0.55, 1.244, -2.573, 0.506, 0.258, 0.027, INK);
    for i in 0..11 {
        b.box3(
            -0.778 + i as f32 * 0.021,
            1.244,
            -2.551,
            0.009,
            0.218,
            0.018,
            BRASS,
        );
    }
    b.glow(-0.418, 1.296, -2.552, 0.177, 0.05, 0.022, 0xffba70);
    for x in [-0.465, -0.373] {
        b.rail(x, 1.196, -2.559, x, 1.196, -2.508, 0.029, BRASS);
    }
    b.rail(-0.343, 1.39, -2.751, -0.122, 1.912, -2.751, 0.006, 0xb2aa9b);
    // Finish the exposed returns and the reverse of the freestanding ticket booth.
    for side in [-1., 1.] {
        let x = -1.6 + side * 1.997;
        for i in 0..29 {
            b.mat(Mat::Oak).box3(
                x,
                0.55,
                -4.76 + i as f32 * 0.066,
                0.033,
                0.84,
                0.053,
                0xe6b888,
            );
        }
        for y in [0.12, 0.99] {
            b.mat(Mat::Brass)
                .box3(x, y, -3.83, 0.045, 0.027, 1.98, BRASS);
        }
        b.mat(Mat::Ribbed)
            .box3(x, 1.84, -3.81, 0.02, 1.43, 1.8, 0xccddee);
        for z in [-4.73, -3.82, -2.91] {
            b.mat(Mat::Brass)
                .box3(x, 1.84, z, 0.048, 1.53, 0.048, BRASS);
        }
        b.mat(Mat::Oak)
            .box3(x, 2.89, -3.83, 0.09, 0.7, 1.94, 0xd2a372);
    }
    b.mat(Mat::Oak)
        .box3(-1.6, 1.68, -4.84, 4., 3.36, 0.10, 0xb7835a);
    b.mat(Mat::Oak)
        .box3(-1.6, 3.32, -3.72, 4., 0.08, 2.33, 0x945736);
    // Back-facing service door, mouldings and recessed panels.
    for x in [-3.48, -2.35, -1.15, 0.28] {
        b.mat(Mat::Oak)
            .box3(x, 1.66, -4.922, 0.083, 3.26, 0.08, 0xe5b678);
    }
    for y in [0.12, 2.68, 3.19] {
        b.mat(Mat::Brass)
            .box3(-1.6, y, -4.935, 4., 0.044, 0.04, BRASS);
    }
    for (x, w) in [(-2.92, 0.93), (-1.75, 1.04), (-0.44, 1.23)] {
        b.box3(x, 1.31, -4.921, w, 2.42, 0.048, DARK);
        for y in [0.66, 1.84] {
            b.mat(Mat::Oak)
                .box3(x, y, -4.952, w - 0.13, 1.02, 0.028, 0xc49769);
        }
    }
    b.rail(-1.39, 1.16, -4.98, -1.39, 1.16, -5.065, 0.046, BRASS);
    b.rail(-1.39, 1.16, -5.065, -1.59, 1.16, -5.065, 0.025, BRASS);
    b.kiosk_profile();
}

fn wardrobe(b: &mut Builder) {
    let frame = Face::front(-5.37, DISPLAY_Z);
    frame.slab(b, 0., 2.87, 0., 1.49, 1.36, 0.104, DARK);
    frame.frame(b, 2.87, 0.072, 1.42, 1.29, 0.026, BRASS);
    b.block(-5.37, -4.142, 2.864, 1.655);
    b.box3(-5.37, 0.553, -3.69, 2.794, 1.106, 0.577, WALNUT);
    b.box3(-5.37, 1.109, -3.69, 2.894, 0.076, 0.717, TRIM);
    b.box3(-5.37, 0.115, -3.38, 2.795, 0.201, 0.091, DARK);
    for i in 0..34 {
        b.mat(Mat::Oak).box3(
            -6.69 + i as f32 * 0.08,
            0.59,
            -3.385,
            0.068,
            0.88,
            0.045,
            0xe9bb8e,
        );
    }
    for y in [0.17, 1.03] {
        b.mat(Mat::Brass)
            .box3(-5.37, y, -3.35, 2.83, 0.026, 0.038, BRASS);
    }
    for side in [-1., 1.] {
        let x = -5.37 + side * 1.38;
        b.mat(Mat::Oak)
            .box3(x, 1.89, -4.44, 0.093, 1.56, 0.91, 0xdab182);
        b.mat(Mat::Brass)
            .box3(x, 1.89, -3.97, 0.042, 1.56, 0.041, BRASS);
    }
    b.mat(Mat::Oak)
        .box3(-5.37, 0.62, -3.328, 1.96, 0.49, 0.055, 0xaf855a);
    b.box3(-5.37, 0.62, -3.291, 1.86, 0.4, 0.022, BRASS);
    b.sign(
        -5.37,
        0.626,
        -3.274,
        1.798,
        0.329,
        0.,
        "ГАРДЕРОБ",
        IVORY,
        DARK,
    );
    b.box3(-5.37, 1.955, -4.835, 2.782, 1.64, 0.142, DARK);
    b.box3(-5.37, 2.642, -4.522, 2.855, 0.107, 0.938, TRIM);
    b.glow(-5.37, 2.555, -4.379, 1.622, 0.063, 0.06, 0xffce8a);
    b.light(-5.345, 2.269, -4.036, 2.11, 0xffc88c, 0.812);
    for j in 0..2 {
        for i in 0..8 {
            let x = -6.542 + i as f32 * 0.333;
            let y = 2.212 - j as f32 * 0.431;
            b.rail(x, y, -4.784, x, y + 0.036, -4.657, 0.016, BRASS);
            if (i * 13 + j) % 5 != 0 {
                b.box3(x, y - 0.084, -4.693, 0.084, 0.155, 0.026, 0xecc17d);
            }
        }
    }
    for (x, c) in [(-6.476, 0x424142), (-4.416, 0x4c3037)] {
        b.box3(x, 1.64, -4.557, 0.392, 1.134, 0.258, c);
        for s in [-1., 1.] {
            b.rail(
                x + s * 0.125,
                2.084,
                -4.538,
                x + s * 0.261,
                1.341,
                -4.507,
                0.093,
                c,
            );
            b.rail(
                x + s * 0.114,
                2.187,
                -4.425,
                x,
                1.919,
                -4.424,
                0.044,
                0x6c5952,
            );
        }
    }
    b.box3(-5.804, 1.275, -3.754, 0.296, 0.256, 0.063, INK);
    b.box3(-5.804, 1.275, -3.713, 0.264, 0.212, 0.025, 0x7d3529);
}
pub fn key(b: &mut Builder) {
    b.translated(5., 0., coat_key);
}
fn coat_key(b: &mut Builder) {
    b.rail(-5.86, 1.292, -3.683, -5.728, 1.292, -3.683, 0.016, GILT);
    b.rail(-5.729, 1.293, -3.683, -5.729, 1.248, -3.683, 0.015, GILT);
    b.rail(-5.86, 1.292, -3.698, -5.86, 1.292, -3.668, 0.038, GILT);
    b.light(-5.801, 1.561, -3.445, 0.872, 0xffcf7e, 0.92);
}

fn photobooth(b: &mut Builder) {
    let f = Face {
        x: -5.204,
        z: 1.,
        dx: 0.,
        dz: -1.,
    };
    b.block(-6.092, 1., 1.772, 1.955);
    b.box3(-6.102, 0.092, 1., 1.791, 0.184, 1.952, DARK);
    for s in [-1., 1.] {
        b.box3(-6.088, 1.31, 1. + s * 0.903, 1.795, 2.617, 0.142, WALNUT);
        for i in 0..7 {
            f.slab(
                b,
                s * (0.495 + i as f32 * 0.059),
                1.291,
                -0.126 + (i % 2) as f32 * 0.043,
                0.063,
                2.203,
                0.091,
                if i % 2 == 0 { VELVET } else { 0x561625 },
            );
        }
    }
    b.box3(-6.063, 2.561, 1., 1.881, 0.535, 2.021, DARK);
    f.sign(b, 2.561, 0.096, 1.887, 0.407, "Ф О Т О", 0x722533, IVORY);
    b.sign(
        -6.062,
        2.561,
        2.028,
        1.784,
        0.407,
        0.,
        "Ф О Т О",
        0x722533,
        IVORY,
    );
    b.sign(
        -6.057,
        1.512,
        2.002,
        1.062,
        0.583,
        0.,
        "4 СНИМКА\nЗА 1 МИНУТУ",
        IVORY,
        0x692638,
    );
    b.box3(-6.101, 1.554, 0.223, 1.374, 1.342, 0.134, 0x493f3d);
    b.rail(-6.097, 1.453, 0.292, -6.097, 1.453, 0.407, 0.208, INK);
    b.rail(-6.097, 1.453, 0.412, -6.097, 1.453, 0.426, 0.132, 0x6188a0);
    b.cyl(-6.021, 0.46, 1.37, 0.058, 0.61, BRASS);
    b.cyl(-6.021, 0.793, 1.37, 0.263, 0.127, 0xa03a38);
    b.glow(-6.021, 2.252, 0.917, 0.822, 0.108, 0.253, 0xffe4b4);
    b.light(-5.889, 1.992, 0.943, 1.862, 0xffcb93, 0.949);
}

fn telephone(b: &mut Builder) {
    let f = Face {
        x: 5.926,
        z: 0.8,
        dx: 0.,
        dz: 1.,
    };
    b.block(6.317, 0.8, 1.247, 1.124);
    b.box3(6.431, 0.543, 0.8, 0.951, 1.086, 0.98, WALNUT);
    b.box3(6.317, 1.076, 0.8, 1.166, 0.106, 1.113, TRIM);
    f.frame(b, 0.554, -0.011, 0.771, 0.691, 0.042, BRASS);
    f.slab(b, 0., 1.253, -0.19, 0.466, 0.248, 0.351, 0x252225);
    f.slab(b, 0., 1.202, -0.038, 0.518, 0.149, 0.152, INK);
    b.rail(5.883, 1.244, 0.8, 5.852, 1.244, 0.8, 0.103, BRASS);
    b.rail(5.85, 1.244, 0.8, 5.84, 1.244, 0.8, 0.059, 0x473030);
    for i in 0..10 {
        let a = i as f32 * 0.56;
        f.slab(
            b,
            a.sin() * 0.08,
            1.244 + a.cos() * 0.08,
            0.081,
            0.024,
            0.023,
            0.012,
            INK,
        );
    }
    b.rail(6.049, 1.471, 0.558, 6.049, 1.471, 1.042, 0.046, INK);
    for z in [0.565, 1.035] {
        b.cyl(6.049, 1.427, z, 0.075, 0.137, 0x3b3031);
    }
    b.rail(6.049, 1.469, 1.079, 5.862, 1.203, 1.202, 0.012, INK);
    b.rail(5.862, 1.203, 1.202, 5.65, 0.71, 1.202, 0.012, INK);
    b.rail(5.65, 0.71, 1.202, 5.648, 1.158, 0.995, 0.012, INK);
    b.rail(5.648, 1.158, 0.995, 5.998, 1.195, 1.001, 0.012, INK);
    f.sign(b, 2.137, -0.885, 1.293, 0.32, "ТЕЛЕФОН", IVORY, 0x334442);
    f.offset(0., -0.908).sconce(b, 2.676);
}

fn waiting_area(b: &mut Builder) {
    // A worn couch, paired cup tables, coat stand and plants below the windows.
    b.block(5.911, -1.913, 1.631, 3.094);
    b.box3(6.298, 0.279, -1.922, 1.048, 0.343, 2.746, DARK);
    b.box3(6.721, 0.737, -1.922, 0.279, 0.873, 2.739, 0x562331);
    for i in 0..3 {
        let z = -2.736 + i as f32 * 0.818;
        b.box3(6.173, 0.527, z, 0.818, 0.195, 0.804, 0x8f3644);
        b.box3(6.541, 0.873, z, 0.166, 0.532, 0.799, 0x74283b);
        for k in [-1., 1.] {
            b.rail(
                6.45,
                0.87,
                z + 0.172 * k,
                6.433,
                0.87,
                z + 0.172 * k,
                0.022,
                0xae504e,
            );
        }
    }
    for s in [-1., 1.] {
        b.box3(
            6.222,
            0.593,
            -1.922 + s * 1.293,
            0.973,
            0.366,
            0.147,
            0x632033,
        );
        b.box3(6.211, 0.774, -1.922 + s * 1.293, 0.997, 0.061, 0.164, TRIM);
    }
    b.box3(5.442, 0.23, -1.962, 0.57, 0.447, 1.357, WALNUT);
    b.box3(5.442, 0.491, -1.962, 0.686, 0.085, 1.53, TRIM);
    for i in 0..3 {
        b.box3(
            5.465 + i as f32 * 0.02,
            0.542 + i as f32 * 0.019,
            -2.211 + i as f32 * 0.024,
            0.271,
            0.018,
            0.335,
            [IVORY, 0xae7e60, 0x42595e][i],
        );
    }
    b.cyl(5.339, 0.557, -1.681, 0.114, 0.056, 0x69605b);
    b.cyl(5.339, 0.589, -1.681, 0.084, 0.009, INK);
    b.rail(5.281, 0.602, -1.665, 5.371, 0.601, -1.64, 0.009, 0xceaa85);
    for (x, z) in [
        (-2.24, -4.22),
        (6.42, -3.91),
        (-6.204, 5.118),
        (5.927, 5.163),
    ] {
        b.block(x, z, 0.744, 0.744);
        b.cyl(x, 0.005, z, 0.379, 0.01, 0x513a35);
        b.cyl(x, 0.26, z, 0.269, 0.52, 0xb55835);
        b.cyl(x, 0.517, z, 0.311, 0.115, TRIM);
        b.cyl(x, 0.576, z, 0.271, 0.012, DARK);
        b.prop(
            x,
            0.,
            z,
            include_bytes!("../assets/models/aspidistra.quads"),
        );
    }
    let x = -4.018;
    let z = 5.076;
    b.block(x, z, 0.638, 0.638);
    b.cyl(x, 0.052, z, 0.269, 0.104, DARK);
    b.cyl(x, 1.026, z, 0.039, 2.034, WALNUT);
    b.cyl(x, 1.877, z, 0.066, 0.155, BRASS);
    for i in 0..6 {
        let a = i as f32 * PI / 3.;
        b.rail(
            x,
            1.602,
            z,
            x + a.sin() * 0.306,
            1.859,
            z + a.cos() * 0.306,
            0.025,
            WALNUT,
        );
        b.cyl(
            x + a.sin() * 0.306,
            1.883,
            z + a.cos() * 0.306,
            0.036,
            0.077,
            BRASS,
        );
    }
}

pub const DISPLAY_Z: f32 = -4.06;
pub const LEFT_X: f32 = 1.71;
pub const LEFT_W: f32 = 0.98;

fn poster(b: &mut Builder, f: Face, width: f32, c: u32) {
    let height = if width == LEFT_W { 1.24 } else { 1.57 };
    f.slab(b, 0., 2.117, 0.05, width + 0.119, height + 0.123, 0.063, c);
    f.frame(b, 2.117, 0.106, width + 0.105, height + 0.113, 0.074, DARK);
    f.frame(b, 2.117, 0.131, width + 0.03, height + 0.03, 0.023, BRASS);
    // Hooded picture light above the print.
    f.slab(b, 0., 2.235 + height * 0.5, 0.18, 0.73, 0.065, 0.27, BRASS);
    f.lit(b, 0., 2.193 + height * 0.5, 0.24, 0.65, 0.024, 0.09, IVORY);
    b.light(f.x, 2.87, f.z + 0.41, 1.45, 0xffda91, 0.87);
}
// One moving mesh for all four windows. Each streak stays within its own pane.
pub fn rain(time: f32) {
    use crate::bridge::*;
    let mut mesh = Mesh::default();
    for (n, (center, right)) in [
        (vec3(-3.32, 0., -4.86), Vec3::X),
        (vec3(6.867, 0., -1.78), Vec3::Z),
        (vec3(-6.867, 0., 4.), -Vec3::Z),
        (vec3(4.65, 0., 5.867), -Vec3::X),
        (vec3(-4.65, 0., 5.867), -Vec3::X),
    ]
    .into_iter()
    .enumerate()
    {
        for i in 0..68 {
            let seed = (n * 68 + i) as f32;
            let u = 2.89 * (seed * 0.618034).fract() - 1.445;
            let v =
                1.29 + (seed * 1.72 - time * (0.35 + 0.26 * (seed * 2.7).sin())).rem_euclid(1.71);
            let tip = center + right * u + Vec3::Y * v;
            let end = tip + Vec3::Y * (0.034 + 0.06 * (seed * 0.37).fract()) + right * 0.005;
            let j = mesh.vertices.len() as u16;
            for p in [tip, tip + right * 0.006, end + right * 0.002, end] {
                mesh.vertices
                    .push(Vertex::new2(p, Vec2::ZERO, Color::from_hex(0x607e98)));
            }
            mesh.indices.extend([j, j + 1, j + 2, j, j + 2, j + 3]);
        }
    }
    draw_mesh(&mesh);
}
