//! The old film lab. Both doors lead to the same hall, without loading.
use crate::{
    bridge::*,
    scene::Builder,
    story::{Run, Stage},
    surfaces::Material as Mat,
};
use std::f32::consts::FRAC_PI_2;
const ENAMEL: u32 = 0x58716b;
const IVORY: u32 = 0xe6d8aa;
const IRON: u32 = 0x353435;
const RED: u32 = 0x992320;
const OAK: u32 = 0x774833;
const EXITS: [f32; 2] = [-9.04, -21.5];

pub fn build(b: &mut Builder) {
    // The long wall is cut all the way through, including its skirting.
    for (lo, hi) in [(-26., -22.3), (-20.7, -9.84), (-8.24, -5.)] {
        let z = (lo + hi) * 0.5;
        b.mat(Mat::Plaster)
            .wall(-5.1, 3.5, z, 0.2, 7., hi - lo, 0x52404a);
        b.mat(Mat::Wood)
            .box3(-4.96, 0.58, z, 0.08, 1.16, hi - lo, OAK);
        b.box3(-4.94, 1.17, z, 0.12, 0.07, hi - lo, 0xb17843);
    }
    for z in EXITS {
        b.mat(Mat::Plaster)
            .box3(-5.1, 4.72, z, 0.2, 4.56, 1.6, 0x52404a);
        for s in [-1., 1.] {
            b.mat(Mat::Rust)
                .box3(-5.1, 1.24, z + s * 0.81, 0.37, 2.48, 0.09, ENAMEL);
        }
        b.box3(-5.1, 2.46, z, 0.37, 0.12, 1.73, IRON);
        b.sign(
            -4.87,
            2.7,
            z,
            1.57,
            0.29,
            FRAC_PI_2,
            "ФОТОЛАБОРАТОРИЯ",
            IVORY,
            0x51151a,
        );
        b.sign(
            -5.31,
            2.66,
            z,
            0.91,
            0.25,
            -FRAC_PI_2,
            "ЗАЛ   3",
            IVORY,
            0x174437,
        );
        b.glow(-4.88, 2.97, z, 0.1, 0.095, 0.34, 0xff4931);
        b.light(-4.47, 2.72, z, 2.6, 0xff633c, 1.9);
    }
    b.mat(Mat::Linoleum)
        .box3(-9.6, -0.08, -15., 9.2, 0.16, 16., 0x626358);
    b.mat(Mat::Concrete)
        .box3(-9.6, 3.24, -15., 9.2, 0.18, 16., 0x47454a);
    for z in [-7., -23.] {
        b.mat(Mat::Brick).wall(-9.6, 1.6, z, 9., 3.2, 0.2, 0x785047);
    }
    b.mat(Mat::Plaster)
        .wall(-14.1, 1.6, -15., 0.2, 3.2, 16., 0x898674);
    // Baffles leave a choice of two routes around the drying racks.
    for (x, z, w, d) in [
        (-9., -15., 0.2, 9.6),
        (-7.6, -12., 2.8, 0.18),
        (-6.3, -17.6, 2.6, 0.18),
    ] {
        b.mat(Mat::Plaster).wall(x, 1.575, z, w, 3.15, d, 0x9d9079);
        b.mat(Mat::Metal)
            .box3(x, 0.62, z, w + 0.05, 1.24, d + 0.05, ENAMEL);
    }
    for x in [-6.2, -6.52, -13.5] {
        b.mat(Mat::Rust)
            .rail(x, 2.92, -7., x, 2.92, -23., 0.062, 0x674a39);
        for z in [-9., -14., -18., -21.] {
            b.rail(x, 2.92, z, x, 2.92, z + 0.08, 0.082, IRON);
        }
    }
    // Film boxes and their dated paper sleeves.
    for z in [-10.7, -14.5, -18.3] {
        b.block(-13.58, z, 0.8, 3.);
        for side in [-1., 1.] {
            b.mat(Mat::Rust)
                .box3(-13.6, 1.22, z + side * 1.48, 0.76, 2.44, 0.06, ENAMEL);
        }
        for i in 0..5 {
            let y = 0.18 + 0.54 * i as f32;
            b.mat(Mat::Wood).box3(-13.6, y, z, 0.76, 0.07, 3., OAK);
            for j in 0..5 {
                if (i * 3 + j) % 4 == 0 {
                    continue;
                }
                let at = z - 1.12 + j as f32 * 0.55;
                b.mat(Mat::Metal)
                    .cyl(-13.55, y + 0.105, at, 0.232, 0.14, 0x77776e);
                b.box3(
                    -13.311,
                    y + 0.11,
                    at,
                    0.028,
                    0.08,
                    0.18,
                    if j == i { RED } else { IVORY },
                );
            }
        }
    }
    // Drying line. Frames are translucent-looking strips with two perforated edges.
    b.rail(-10.3, 2.45, -12.5, -10.3, 2.45, -17.5, 0.014, IRON);
    b.block(-10.3, -15., 0.68, 4.92);
    b.mat(Mat::Wood)
        .box3(-10.3, 0.78, -15., 0.72, 0.12, 4.9, OAK);
    for z in [-12.8, -17.2] {
        b.box3(-10.3, 0.38, z, 0.65, 0.76, 0.08, IRON);
    }
    for i in 0..13 {
        let z = -12.76 - i as f32 * 0.37;
        b.box3(-10.3, 2.43, z, 0.06, 0.14, 0.044, IVORY);
        for j in 0..(3 + i % 4) {
            let y = 2.25 - j as f32 * 0.23;
            b.box3(-10.3, y, z, 0.015, 0.235, 0.18, 0x251a15);
            b.box3(
                -10.3,
                y,
                z,
                0.022,
                0.192,
                0.129,
                if i == 7 { 0x914030 } else { 0x534432 },
            );
        }
    }
    for z in [-7.63, -22.38] {
        b.block(-11.7, z, 3.64, 0.94);
        b.mat(Mat::Wood).box3(-11.7, 0.46, z, 3.64, 0.92, 0.94, OAK);
        b.mat(Mat::Metal)
            .box3(-11.7, 0.95, z, 3.72, 0.065, 1., ENAMEL);
        for x in [-12.9, -11.72, -10.54] {
            b.mat(Mat::Metal).box3(x, 1.02, z, 0.9, 0.075, 0.65, IVORY);
            b.box3(x, 1.065, z, 0.83, 0.02, 0.58, 0x392523);
        }
        b.cyl(-11.7, 2.88, z, 0.24, 0.26, IRON);
        b.glow(-11.7, 2.72, z, 0.33, 0.11, 0.33, 0xff4935);
        b.light(-11.7, 2.25, z, 4.8, 0xff503b, 2.1);
    }
    b.sign(
        -11.7,
        1.88,
        -7.12,
        2.8,
        0.4,
        std::f32::consts::PI,
        "ЗАКРЕПИТЕЛЬ    /    5 МИН",
        IVORY,
        IRON,
    );
    b.sign(
        -11.7,
        1.88,
        -22.88,
        2.8,
        0.42,
        0.,
        "КОПИЯ    •    ЗАЛ  3",
        IVORY,
        IRON,
    );
    b.box3(-11.7, 1.09, -7.63, 0.49, 0.02, 0.31, IVORY);
    b.box3(-11.7, 1.11, -7.63, 0.18, 0.02, 0.19, 0x272127);
    for x in [-12.85, -12.61, -10.65] {
        b.cyl(x, 1.24, -22.43, 0.1, 0.33, 0x6e311a);
        b.cyl(x, 1.45, -22.43, 0.05, 0.13, IRON);
        b.cyl(x, 1.23, -22.43, 0.101, 0.12, IVORY);
    }
    for z in [-9., -15., -21.] {
        b.glow(-7.3, 3.04, z, 0.08, 0.065, 1.18, 0xd5ffe4);
        b.light(-7.3, 2.52, z, 4.5, 0x92d6ce, 1.8);
    }
    b.stain(-12., 0.012, -20.7, 1.2, 1.9);
}
pub fn props(r: &Run) {
    let mut b = Builder::default();
    if !r.lab_copy && r.stage < Stage::Power {
        b.cyl(-11.7, 1.15, -22.38, 0.29, 0.135, 0x9b8d75);
        b.cyl(-11.7, 1.224, -22.38, 0.248, 0.016, 0x343637);
        b.box3(-11.7, 1.245, -22.38, 0.31, 0.018, 0.127, IVORY);
    }
    if r.lab_copy && !r.lab_free {
        crate::negative::viewer(&mut b, vec3(-11.76, 0., r.lab_z), 1., 0.8);
    }
    for mesh in b.finish(0.86) {
        draw_mesh(&mesh)
    }
}
impl Run {
    // The print moves while unseen. The racks break its line of approach.
    pub fn lab_tick(&mut self, dt: f32, dir: Vec3) -> Option<&'static str> {
        if !self.lab_copy || self.lab_free {
            return None;
        }
        if self.x > -5. || self.stage > Stage::Power {
            self.lab_free = true;
            return Some("cut");
        }
        if self.x > -10.9 {
            return None;
        }
        let delta = vec2(-11.76, self.lab_z) - self.pos();
        if delta.length() < 1.05 {
            self.move_to(-6., -21.5, FRAC_PI_2);
            self.lab_free = true;
            return Some("shock");
        }
        if self.lamp && dir.xz().dot(delta.normalize_or_zero()) > 0.86 {
            return None;
        }
        let prev = self.lab_z;
        self.lab_z = (prev + (self.z - prev).clamp(-1.67 * dt, 1.67 * dt)).clamp(-21., -8.85);
        ((prev * 1.4).floor() != (self.lab_z * 1.4).floor()).then_some(
            if delta.dot(dir.xz().perp()) > 0. {
                "boot_right"
            } else {
                "boot_left"
            },
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::story::{Device, Page, Spot};

    #[test]
    fn duplicate_is_optional_and_persists() {
        let mut r = Run {
            stage: Stage::First,
            ..Default::default()
        };
        r.interact(Spot::Bath);
        r.interact(Spot::Duplicate);
        let mut saved: Run = serde_json::from_slice(&serde_json::to_vec(&r).unwrap()).unwrap();
        assert_eq!(saved.stage, Stage::Power);
        assert!(saved.lab_photo && saved.lab_copy);
        assert!(matches!(
            saved.interact(Spot::Switch),
            Page::Puzzle(Device::Switch)
        ));
        saved.stage = Stage::Warn;
        saved.interact(Spot::Duplicate);
        assert_eq!(saved.stage, Stage::Warn);
        assert!(matches!(saved.interact(Spot::Alice), Page::Talk(..)));
        assert_eq!(saved.stage, Stage::Archive);
    }
    #[test]
    fn lamp_holds_figure_and_hall_ends_encounter() {
        let mut r = Run {
            stage: Stage::Seats,
            lamp: true,
            ..Default::default()
        };
        r.move_to(-11.76, -20., 0.);
        r.interact(Spot::Duplicate);
        let start = r.lab_z;
        r.lab_tick(0.05, Vec3::Z);
        assert_eq!(start, r.lab_z);
        r.lab_tick(0.05, -Vec3::Z);
        assert!(r.lab_z < start);
        r.x = -4.;
        assert_eq!(r.lab_tick(0.1, Vec3::Z), Some("cut"));
        assert!(r.lab_free);
        assert_eq!(r.lab_tick(0.1, Vec3::Z), None);
    }
    #[test]
    fn both_exits_and_recovery_point_are_clear() {
        let mut b = Builder::default();
        crate::hall::build(&mut b);
        for z in EXITS {
            for step in 0..=65 {
                let p = vec2(-10.8 + step as f32 * 0.1, z);
                assert!(!b.blocks.iter().any(|w| w.hit(p, 0.235)), "{p:?}");
            }
        }
        let mut r = Run {
            stage: Stage::First,
            ..Default::default()
        };
        r.interact(Spot::Duplicate);
        r.move_to(-11.8, -14., 0.);
        assert_eq!(r.lab_tick(0.05, Vec3::Z), Some("shock"));
        assert!(!b.blocks.iter().any(|w| w.hit(r.pos(), 0.235)));
        assert!(r.lab_free && r.lab_copy);
    }
}
