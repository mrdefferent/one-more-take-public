#![allow(clippy::approx_constant)] // Surveyed lengths in metres, not angular constants.
//! Backstage of the October. Three parallel routes through the wing, with
//! sight lines along the aisles and short cuts around the machine rooms.
//! Plan (x, z): paired workrooms west/east of x=40; entry at z=2,
//! generator/archive, recording/editing, then pumps/vault. The tunnel at
//! z=-30 joins the return lanes. Keep the central note and both exits clear.
//! West x=25..38, east x=42..55, spine x=38..42 (4 m).
//! z=-5..2: generator 13×7 west, archive 13×7 east.
//! z=-16..-9: studio 13×7 west, edit suite 13×7 east.
//! z=-26..-20: pump room 13×6 west, vault 13×6 east.
//! z=-32..-26: tunnel 30×6. Cross-aisles z=-7 and -18, patrol x=31/49.
use crate::{scene::Builder, surfaces::Material as Mat};
use std::f32::consts::{FRAC_PI_2 as RIGHT, PI};

const IRON: u32 = 0x394043;
const BLACK: u32 = 0x18181e;
const STEEL: u32 = 0x939893;
const PAPER: u32 = 0xe1cc9c;
const RUST: u32 = 0x803b29;
const WOOD: u32 = 0x674335;
const RED: u32 = 0xb02923;
const JADE: u32 = 0x466460;
const YELLOW: u32 = 0xe3a546;
const ICE: u32 = 0xd7f6e9;
const HEIGHT: f32 = 3.6;

fn lamp(b: &mut Builder, x: f32, z: f32, c: u32, range: f32) {
    for dx in [-0.58, 0.58] {
        b.mat(Mat::Metal)
            .box3(x + dx, 3.32, z, 0.025, 0.56, 0.025, IRON);
    }
    b.mat(Mat::Metal).box3(x, 3.04, z, 1.53, 0.11, 0.38, IRON);
    for dz in [-0.1, 0.1] {
        b.glow(x, 2.968, z + dz, 1.42, 0.05, 0.05, c);
    }
    b.light(x, 2.65, z, range, c, 1.19);
}

// A shared wall profile keeps the painted dado continuous at corners.
// Never span the gap with a collider, even for the overhead beam.
fn partition(b: &mut Builder, along_x: bool, fixed: f32, lo: f32, hi: f32, gap: f32, paint: u32) {
    let geom = |p: f32, w: f32, d: f32| {
        if along_x {
            (p, fixed, w, d)
        } else {
            (fixed, p, d, w)
        }
    };
    for (a, e) in [(lo, gap - 1.), (gap + 1., hi)] {
        let (x, z, w, d) = geom((a + e) * 0.5, e - a, 0.18);
        b.mat(Mat::Plaster).wall(x, 1.8, z, w, HEIGHT, d, 0x827e6a);
        for (y, h, depth, c) in [
            (0.64, 1.28, 0.196, paint),
            (0.07, 0.14, 0.23, IRON),
            (1.29, 0.05, 0.22, BLACK),
            (1.355, 0.045, 0.22, PAPER),
        ] {
            let (x, z, w, d) = geom((a + e) * 0.5, e - a - 0.014, depth);
            b.mat(Mat::Plaster).box3(x, y, z, w, h, d, c);
        }
    }
    for p in [gap - 1., gap + 1.] {
        let (x, z, w, d) = geom(p, 0.13, 0.33);
        b.mat(Mat::Rust).box3(x, 1.28, z, w, 2.56, d, IRON);
    }
    let (x, z, w, d) = geom(gap, 2., 0.18);
    b.mat(Mat::Plaster).box3(x, 3.05, z, w, 1.1, d, 0x827e6a);
    let (x, z, w, d) = geom(gap, 2.16, 0.34);
    b.mat(Mat::Rust).box3(x, 2.51, z, w, 0.14, d, IRON);
    b.mat(Mat::Metal).box3(x, 0.014, z, w, 0.028, d, STEEL);
}

fn shell(b: &mut Builder) {
    for (x, z) in [
        (40.5, -3.1),
        (39.4, -10.2),
        (40.9, -21.4),
        (30.8, -7.),
        (50., -18.),
    ] {
        b.stain(x, 0.003, z, 1.35, 1.84);
    }
    // Floor sections have a slightly different aggregate in each workshop.
    b.mat(Mat::Linoleum)
        .box3(40., -0.09, -15., 30., 0.18, 34., 0x625c56);
    b.mat(Mat::Concrete)
        .box3(40., 3.7, -15., 30., 0.2, 34., 0x46423f);
    for x in [25., 55.] {
        b.mat(Mat::Concrete)
            .wall(x, 1.8, -15., 0.18, HEIGHT, 34., 0x626464);
        for y in [0.16, 1.3, 2.98] {
            b.mat(Mat::Metal).box3(x, y, -15., 0.25, 0.14, 34., IRON);
        }
    }
    for z in [2., -32.] {
        b.mat(Mat::Brick)
            .wall(40., 1.8, z, 30., HEIGHT, 0.18, 0x625e57);
        for y in [0.16, 2.98] {
            b.mat(Mat::Metal).box3(40., y, z, 30., 0.26, 0.28, IRON);
        }
    }
    for (left, wall, aisle, names) in [
        (
            25.,
            38.,
            31.,
            ["01   ГЕНЕРАТОРНАЯ", "03   ЗАПИСЬ", "05   НАСОСНАЯ"],
        ),
        (
            42.,
            42.,
            49.,
            ["02   АРХИВ", "04   МОНТАЖ", "06   ХРАНИЛИЩЕ"],
        ),
    ] {
        for (i, (a, e, gap, c)) in [
            (-5., 2., -1., JADE),
            (-16., -9., -13.8, 0x654342),
            (-26., -20., -21.5, 0x4a5666),
        ]
        .into_iter()
        .enumerate()
        {
            b.mat(Mat::Linoleum).rug(
                left + 6.5,
                (a + e) * 0.5,
                12.8,
                e - a - 0.2,
                [0x54524c, 0x47363a, 0x43464c][i],
            );
            partition(b, true, a, left, left + 13., aisle, c);
            if e < 0. {
                partition(b, true, e, left, left + 13., aisle, c);
            }
            partition(b, false, wall, a, e, gap, c);
            let side = if left < 40. { 1. } else { -1. };
            b.sign(
                wall + side * 0.14,
                2.79,
                gap,
                2.37,
                0.39,
                side * RIGHT,
                names[i],
                PAPER,
                BLACK,
            );
            b.sign(aisle, 2.8, a - 0.14, 2.4, 0.4, PI, names[i], PAPER, BLACK);
            if e < 0. {
                b.sign(aisle, 2.8, e + 0.14, 2.4, 0.4, 0., names[i], PAPER, BLACK);
            }
            // Long ceiling conduits run along the old projection route.
            for dx in [-0.55, 0.55] {
                b.mat(Mat::Metal)
                    .box3(aisle + dx, 3.39, (a + e) * 0.5, 0.092, 0.13, e - a, IRON);
            }
        }
    }
    for z in [-7., -18., -28.] {
        for dz in [-1.19, 1.19] {
            b.mat(Mat::Metal)
                .box3(40., 3.39, z + dz, 29.85, 0.21, 0.18, IRON);
            for x in [27., 34., 46., 53.] {
                b.mat(Mat::Metal)
                    .box3(x, 1.7, z + dz, 0.22, 3.4, 0.22, IRON);
                b.block(x, z + dz, 0.22, 0.22);
                for j in 0..4 {
                    b.box3(x, 0.68 + j as f32 * 0.18, z + dz, 0.24, 0.072, 0.24, YELLOW);
                }
            }
        }
        for x in [27.3, 52.7] {
            lamp(b, x, z, if z == -18. { 0xff805b } else { 0x90b8c7 }, 5.6);
        }
    }
    // A broken yellow line leads home in poor light.
    for k in 0..24 {
        let z = 0.3 - k as f32 * 1.24;
        for x in [39.12, 40.88] {
            b.box3(x, 0.009, z, 0.042, 0.018, 0.94, 0xb38948);
        }
    }
    for z in [-2., -8., -14., -20., -26.] {
        b.mat(Mat::Metal).box3(40., 3.27, z, 3.97, 0.25, 0.16, IRON);
        for x in [38.62, 41.38] {
            b.mat(Mat::Metal).box3(x, 3.08, z, 0.25, 0.1, 0.13, STEEL);
        }
    }
    for (x, c) in [(38.6, RUST), (38.83, IRON), (41.4, JADE)] {
        b.rail(x, 3.22, 1.87, x, 3.22, -31.8, 0.094, c);
    }
    for (z, c) in [
        (-1., 0xffbd6f),
        (-10., ICE),
        (-18., 0xff7459),
        (-24., 0xb1e3dd),
    ] {
        lamp(b, 40., z, c, 6.);
    }
    b.mat(Mat::Metal)
        .box3(40., 1.28, 1.85, 2.16, 2.56, 0.16, IRON);
    b.box3(40., 1.22, 1.755, 1.93, 2.44, 0.06, 0x553126);
    b.box3(40., 1.72, 1.71, 1.43, 0.86, 0.055, 0x425558);
    for i in -3..=3 {
        b.mat(Mat::Metal)
            .box3(40. + i as f32 * 0.2, 1.72, 1.67, 0.015, 0.86, 0.025, IRON);
    }
    b.box3(39.3, 1.03, 1.645, 0.076, 0.39, 0.14, YELLOW);
    b.sign(
        40.,
        2.82,
        1.76,
        2.28,
        0.4,
        PI,
        "ФОЙЕ   •   ВЫХОД",
        0xffd894,
        0x452731,
    );
}

fn lockers(b: &mut Builder, x: f32, z: f32, s: f32) {
    // Hollow cabinet: the middle compartment is a real space the player can hide in.
    // Body is built from thin panels instead of one solid block so the camera fits inside.
    let t = 0.03;
    b.block(x, z, 1.68, 0.64);
    b.box3(x, 1.08, z - s * 0.305, 1.68, 2.16, t, BLACK);
    for side in [-1., 1.] {
        b.mat(Mat::Metal)
            .box3(x + side * 0.825, 1.08, z, t, 2.16, 0.64, IRON);
        b.mat(Mat::Metal)
            .box3(x + side * 0.275, 1.08, z, t, 2.16, 0.6, IRON);
    }
    b.mat(Mat::Metal).box3(x, 2.145, z, 1.68, t, 0.64, IRON);
    b.mat(Mat::Metal).box3(x, 0.03, z, 1.68, 0.06, 0.64, IRON);
    for j in [-1, 0, 1] {
        let xx = x + j as f32 * 0.55;
        let dz = z + s * 0.34;
        if j == 0 {
            // Real gaps with an unlit interior.
            b.mat(Mat::Rust)
                .box3(xx, 0.865, dz, 0.515, 1.57, 0.07, 0x66817b);
            b.mat(Mat::Rust)
                .box3(xx, 2.01, dz, 0.515, 0.22, 0.07, 0x66817b);
            for i in 0..4 {
                b.mat(Mat::Rust).box3(
                    xx,
                    1.6925 + i as f32 * 0.055,
                    dz,
                    0.515,
                    0.025,
                    0.04,
                    0x66817b,
                );
            }
        } else {
            b.mat(Mat::Rust).box3(xx, 1.1, dz, 0.515, 2.04, 0.07, JADE);
            for i in 0..5 {
                let y = 1.69 + i as f32 * 0.05;
                b.box3(xx, y, z + s * 0.38, 0.28, 0.02, 0.02, BLACK);
            }
        }
        b.mat(Mat::Metal)
            .box3(xx + 0.145, 1.02, z + s * 0.411, 0.04, 0.19, 0.09, STEEL);
        b.mat(Mat::Paper)
            .box3(xx, 1.51, z + s * 0.38, 0.14, 0.06, 0.014, PAPER);
    }
}

fn desk(b: &mut Builder, x: f32, z: f32, w: f32) {
    b.block(x, z, w, 0.82);
    for dx in [-w * 0.45, w * 0.45] {
        for dz in [-0.32, 0.32] {
            b.mat(Mat::Metal)
                .box3(x + dx, 0.43, z + dz, 0.08, 0.86, 0.08, IRON);
        }
    }
    b.mat(Mat::Wood).box3(x, 0.827, z, w, 0.089, 0.82, WOOD);
    b.mat(Mat::Wood)
        .box3(x, 0.879, z, w - 0.024, 0.016, 0.796, WOOD);
    for side in [-1., 1.] {
        let edge = x + side * w * 0.45;
        b.mat(Mat::Metal)
            .rail(edge, 0.12, z - 0.32, edge, 0.12, z + 0.32, 0.023, STEEL);
        b.mat(Mat::Metal).rail(
            edge,
            0.34,
            z - 0.32,
            edge - side * 0.3,
            0.78,
            z - 0.32,
            0.017,
            IRON,
        );
    }
    // Drawer and folded iron pull stay inside the desk collision footprint.
    b.mat(Mat::Wood)
        .box3(x, 0.701, z + 0.34, w * 0.56, 0.143, 0.065, WOOD);
    b.mat(Mat::Metal)
        .box3(x, 0.714, z + 0.391, 0.187, 0.021, 0.036, STEEL);
    b.mat(Mat::Metal)
        .box3(x, 0.72, z - 0.23, w - 0.12, 0.16, 0.14, IRON);
    b.mat(Mat::Metal)
        .box3(x, 0.82, z + 0.41, w - 0.02, 0.034, 0.018, STEEL);
}

fn generator(b: &mut Builder) {
    lamp(b, 28.4, -2., 0xffad5b, 6.6);
    lamp(b, 34.4, -2.9, 0xa1d0cb, 5.);
    // Oil spreading out of the cradle toward the fuel drums.
    for (x, z) in [(26.11, 1.07), (27.07, 0.83), (27.81, 1.31)] {
        b.mat(Mat::Rust).cyl(x, 0.49, z, 0.327, 0.947, RUST);
        b.block(x, z, 0.627, 0.627);
        for y in [0.115, 0.34, 0.69, 0.965] {
            b.mat(Mat::Metal).cyl(x, y, z, 0.347, 0.047, IRON);
        }
        b.cyl(x + 0.16, 1.004, z, 0.061, 0.042, BLACK);
    }
    for (x, z, r, h) in [
        (27.91, -1.83, 0.642, 0.038),
        (28.38, -1.69, 0.451, 0.043),
        (28.79, -1.28, 0.178, 0.039),
        (29.15, -1.03, 0.066, 0.034),
    ] {
        b.cyl(x, h * 0.5, z, r, h, 0x292126);
    }
    b.mat(Mat::Metal).wall(28., 0.15, -3., 3.87, 0.3, 1.6, IRON);
    b.mat(Mat::Rust)
        .rail(26.55, 1., -3.1, 29.43, 1., -3.1, 0.67, JADE);
    for i in 0..11 {
        let x = 26.65 + i as f32 * 0.215;
        b.mat(Mat::Metal)
            .rail(x, 1., -3.1, x + 0.065, 1., -3.1, 0.714, IRON);
    }
    b.box3(28., 1., -2.4, 1.14, 0.88, 0.3, BLACK);
    b.box3(28., 1., -2.24, 1.045, 0.75, 0.052, 0x95947c);
    for x in [27.71, 28., 28.29] {
        b.rail(x, 1.12, -2.23, x, 1.12, -2.155, 0.11, BLACK);
        b.mat(Mat::Paper)
            .rail(x, 1.12, -2.155, x, 1.12, -2.14, 0.092, PAPER);
        b.rail(x, 1.065, -2.125, x + 0.05, 1.17, -2.125, 0.012, RED);
    }
    for i in 0..6 {
        b.glow(
            27.65 + i as f32 * 0.14,
            0.8,
            -2.18,
            0.073,
            0.085,
            0.082,
            if i == 2 { 0xf07234 } else { IRON },
        );
    }
    b.box3(29.39, 1., -3., 0.76, 1.47, 1.38, 0xa07937);
    for j in 0..8 {
        b.box3(
            29.39,
            0.63 + j as f32 * 0.105,
            -2.301,
            0.51,
            0.042,
            0.04,
            BLACK,
        );
    }
    for x in [26.8, 27.38] {
        b.mat(Mat::Rust).cyl(x, 2.46, -3.1, 0.159, 1.96, RUST);
        for y in [1.85, 2.84, 3.21] {
            b.mat(Mat::Metal).cyl(x, y, -3.1, 0.213, 0.09, IRON);
        }
    }
    for x in [33., 34., 35.] {
        b.mat(Mat::Rust).wall(
            x,
            1.35,
            -4.69,
            0.95,
            1.85,
            0.36,
            if x == 34. { 0x997739 } else { JADE },
        );
        for y in [0.69, 1.95] {
            b.mat(Mat::Metal)
                .box3(x, y, -4.491, 0.73, 0.13, 0.058, IRON);
        }
        for dx in [-0.23, 0., 0.23] {
            b.box3(x + dx, 1.37, -4.47, 0.15, 0.62, 0.13, BLACK);
            b.mat(Mat::Paper)
                .box3(x + dx, 1.45, -4.382, 0.09, 0.23, 0.076, PAPER);
            b.glow(x + dx, 1.21, -4.375, 0.065, 0.052, 0.081, 0xe54431);
        }
        b.mat(Mat::Metal).cyl(x, 2.91, -4.75, 0.055, 1.35, IRON);
    }
    b.sign(
        34.,
        2.48,
        -4.788,
        2.,
        0.33,
        0.,
        "ЩИТ   •   380 В",
        BLACK,
        YELLOW,
    );
}

fn shelves(b: &mut Builder, x: f32, z: f32, reels: bool) {
    b.block(x, z, 2.92, 0.69);
    for dx in [-1.42, 1.42] {
        for dz in [-0.3, 0.3] {
            b.mat(Mat::Metal)
                .box3(x + dx, 1.18, z + dz, 0.057, 2.36, 0.057, IRON);
        }
    }
    for level in 0..5 {
        let y = 0.19 + level as f32 * 0.514;
        b.mat(Mat::Metal).box3(x, y, z, 2.92, 0.067, 0.69, IRON);
        if level == 4 {
            break;
        }
        for j in 0..4 {
            if (j + level * 2) % 7 == 0 {
                continue;
            }
            let xx = x - 1.04 + j as f32 * 0.695;
            if reels {
                for k in 0..(j + level) % 3 + 1 {
                    let yy = y + 0.093 + k as f32 * 0.136;
                    b.cyl(
                        xx,
                        yy,
                        z,
                        0.259,
                        0.122,
                        if k % 2 == 0 { STEEL } else { JADE },
                    );
                    b.mat(Mat::Metal).cyl(xx, yy + 0.045, z, 0.265, 0.018, IRON);
                }
            } else {
                b.box3(
                    xx,
                    y + 0.221,
                    z,
                    0.635,
                    0.37,
                    0.55,
                    [0x936846, 0xa38862, 0x796457][(j + level) % 3],
                );
                b.box3(xx, y + 0.405, z, 0.65, 0.056, 0.572, 0xc49f70);
                for dz in [-0.28, 0.28] {
                    b.mat(Mat::Paper)
                        .box3(xx, y + 0.226, z + dz, 0.24, 0.105, 0.024, PAPER);
                }
            }
        }
    }
}

fn archive(b: &mut Builder) {
    lamp(b, 51.9, -3.2, 0xffd49b, 6.);
    desk(b, 52., -4.46, 3.66);
    // First-aid bottle, cardboard index box, divider cards and a pencil.
    b.cyl(51.4, 0.975, -4.28, 0.054, 0.176, 0x57281a);
    b.mat(Mat::Paper)
        .cyl(51.4, 0.97, -4.28, 0.055, 0.081, PAPER);
    b.cyl(51.4, 1.082, -4.28, 0.031, 0.04, BLACK);
    b.box3(51.4, 0.97, -4.222, 0.031, 0.009, 0.005, RED);
    b.box3(51.4, 0.97, -4.222, 0.009, 0.031, 0.005, RED);
    b.mat(Mat::Wood)
        .box3(50.82, 0.984, -4.48, 0.49, 0.19, 0.42, WOOD);
    for i in 0..10 {
        b.mat(Mat::Paper).box3(
            50.82,
            1.094,
            -4.63 + i as f32 * 0.032,
            0.431,
            if i % 3 == 0 { 0.1 } else { 0.055 },
            0.012,
            PAPER,
        );
    }
    b.rail(52.46, 0.901, -4.29, 52.56, 0.901, -4.51, 0.009, RED);
    b.box3(52., 0.907, -4.45, 0.74, 0.046, 0.47, BLACK);
    for x in [51.83, 52.17] {
        b.mat(Mat::Paper)
            .box3(x, 0.944, -4.45, 0.32, 0.034, 0.43, PAPER);
        for i in 0..7 {
            b.mat(Mat::Metal)
                .box3(x, 0.968, -4.59 + i as f32 * 0.044, 0.218, 0.014, 0.01, IRON);
        }
    }
    for i in 0..6 {
        b.box3(
            53.27,
            0.932 + i as f32 * 0.08,
            -4.46,
            0.48,
            0.072,
            0.36,
            if i % 2 == 0 { RUST } else { PAPER },
        );
    }
    b.mat(Mat::Wood)
        .box3(52., 1.92, -4.834, 2.68, 1.48, 0.112, WOOD);
    // The same group photograph was pinned up repeatedly, with one face inked out.
    for j in 0..4 {
        let x = 51.13 + j as f32 * 0.58;
        for y in [1.59, 2.19] {
            b.mat(Mat::Paper)
                .box3(x, y, -4.757, 0.475, 0.524, 0.023, PAPER);
            b.box3(x, y + 0.216, -4.72, 0.031, 0.03, 0.104, RED);
        }
    }
    shelves(b, 45.33, -3.84, false);
    shelves(b, 45.78, -1.42, false);
    shelves(b, 52.89, -0.33, false);
}

// Low voltage test generators. White speaker cones stand out even in a blackout.
fn noise_machine(b: &mut Builder, x: f32, z: f32, s: f32) {
    b.mat(Mat::Wood).wall(x, 0.81, z, 0.53, 1.62, 0.78, WOOD);
    let f = x + s * 0.283;
    b.box3(f, 0.8, z, 0.054, 1.5, 0.661, BLACK);
    for y in [0.52, 1.18] {
        b.mat(Mat::Metal)
            .rail(f, y, z, f + s * 0.068, y, z, 0.235, IRON);
        b.mat(Mat::Paper)
            .rail(f + s * 0.068, y, z, f + s * 0.087, y, z, 0.195, PAPER);
        b.rail(f + s * 0.087, y, z, f + s * 0.124, y, z, 0.105, BLACK);
    }
    for j in -3..=3 {
        b.box3(
            f + s * 0.152,
            0.79,
            z + j as f32 * 0.091,
            0.021,
            1.42,
            0.019,
            IRON,
        );
    }
    b.glow(f + s * 0.035, 1.48, z, 0.072, 0.042, 0.24, 0xed9833);
    b.light(f + s * 0.6, 1.5, z, 2.97, 0xf5a353, 0.8);
    b.sign(
        x + s * 0.338,
        1.85,
        z,
        1.46,
        0.28,
        s * RIGHT,
        "ТЕСТ СИРЕНЫ",
        BLACK,
        YELLOW,
    );
    b.mat(Mat::Metal)
        .box3(x + s * 0.323, 1.85, z, 0.018, 0.31, 1.5, IRON);
    b.mat(Mat::Metal).cyl(x, 1.86, z, 0.031, 0.48, STEEL);
}

fn recording(b: &mut Builder) {
    lamp(b, 28.35, -14.1, 0xa4e4c7, 6.);
    b.light(35., 1.65, -10.56, 4.5, 0xff4e32, 1.26);
    desk(b, 28., -15.36, 4.07);
    b.mat(Mat::Metal)
        .box3(28., 1.385, -15.49, 1.6, 0.99, 0.4, IRON);
    b.box3(28., 1.384, -15.278, 1.5, 0.892, 0.04, 0xb1ae93);
    for x in [27.637, 28.363] {
        b.rail(x, 1.535, -15.291, x, 1.535, -15.2, 0.272, BLACK);
        b.mat(Mat::Metal)
            .rail(x, 1.535, -15.206, x, 1.535, -15.165, 0.251, STEEL);
        b.mat(Mat::Metal)
            .rail(x, 1.535, -15.18, x, 1.535, -15.13, 0.053, IRON);
        for i in 0..5 {
            let a = i as f32 * PI * 0.4;
            let dx = x + a.cos() * 0.155;
            let y = 1.535 + a.sin() * 0.155;
            b.rail(dx, y, -15.17, dx, y, -15.155, 0.067, BLACK);
        }
        b.rail(x, 1.249, -15.125, 28., 1.17, -15.125, 0.013, BLACK);
    }
    for j in 0..7 {
        b.box3(
            27.59 + j as f32 * 0.132,
            1.028,
            -15.232,
            0.1,
            0.072,
            0.115,
            if j == 5 { RED } else { BLACK },
        );
    }
    for x in [26.64, 29.36] {
        b.mat(Mat::Wood)
            .box3(x, 1.17, -15.46, 0.5, 0.56, 0.54, WOOD);
        b.rail(x, 1.17, -15.245, x, 1.17, -15.146, 0.19, BLACK);
        b.mat(Mat::Metal)
            .rail(x, 1.17, -15.19, x, 1.17, -15.12, 0.06, IRON);
    }
    for dx in 0..16 {
        b.box3(
            32.4 + dx as f32 * 0.342,
            1.69,
            -15.851,
            0.24,
            2.78,
            0.16,
            if dx % 3 == 0 { 0x362d35 } else { 0x493239 },
        );
    }
    // An empty booth, three microphones set at different heights, a fourth
    // one set against the window, facing the observer on the other side.
    b.mat(Mat::Wood)
        .wall(34.9, 0.515, -11.62, 4.44, 1.03, 0.2, WOOD);
    b.mat(Mat::Wood)
        .box3(34.9, 3.18, -11.62, 4.44, 0.84, 0.2, WOOD);
    for x in [32.74, 34.9, 37.06] {
        b.mat(Mat::Metal)
            .box3(x, 1.89, -11.62, 0.095, 1.74, 0.18, IRON);
    }
    for x in [32.74, 37.06] {
        b.mat(Mat::Wood).wall(x, 1.8, -10.37, 0.17, 3.6, 2.49, WOOD);
    }
    b.box3(34.9, 1.8, -9.16, 4.35, 3.6, 0.18, BLACK);
    b.sign(
        34.9,
        3.03,
        -11.73,
        1.58,
        0.36,
        PI,
        "ИДЁТ ЗАПИСЬ",
        PAPER,
        0x87201f,
    );
    b.glow(34.9, 2.77, -11.73, 1.98, 0.05, 0.06, 0xff3b25);
    for (x, z, h, s) in [
        (33.46, -10.2, 1.85, -1.),
        (34.55, -10.05, 1.47, -1.),
        (35.69, -10.3, 1.01, -1.),
        (36.5, -11.15, 1.87, 1.),
    ] {
        b.mat(Mat::Metal).cyl(x, 0.09, z, 0.21, 0.14, IRON);
        b.mat(Mat::Metal).cyl(x, h * 0.5, z, 0.028, h, STEEL);
        b.mat(Mat::Metal)
            .rail(x, h, z, x, h + 0.09, z + 0.34 * s, 0.058, IRON);
        b.rail(
            x,
            h + 0.09,
            z + 0.34 * s,
            x,
            h + 0.106,
            z + 0.442 * s,
            0.087,
            STEEL,
        );
    }
    // Black acoustic drapery behind the mixer desk.
    for i in 0..15 {
        b.box3(
            26.3 + i as f32 * 0.289,
            1.74,
            -9.21,
            0.29,
            3.48,
            0.21 + (i % 2) as f32 * 0.12,
            if i % 2 == 0 { 0x4c1c2b } else { 0x361621 },
        );
    }
    desk(b, 28.4, -9.91, 3.71);
    b.mat(Mat::Metal)
        .box3(28.4, 0.958, -9.91, 3.27, 0.134, 0.767, IRON);
    for i in 0..16 {
        let x = 27. + i as f32 * 0.187;
        b.box3(x, 1.036, -9.92, 0.037, 0.024, 0.42, BLACK);
        b.box3(
            x,
            1.066,
            -9.78 - (i * 7 % 15) as f32 * 0.021,
            0.128,
            0.078,
            0.066,
            PAPER,
        );
        b.glow(
            x,
            1.044,
            -9.62,
            0.04,
            0.03,
            0.05,
            if i % 3 == 1 { 0xd14f32 } else { 0x31966d },
        );
    }
}

fn cutting_room(b: &mut Builder) {
    lamp(b, 51.93, -14.23, 0xf6d69f, 5.6);
    lamp(b, 45.2, -10.2, 0xd45044, 4.7);
    desk(b, 52., -15.374, 4.24);
    b.box3(52., 0.938, -15.37, 1.62, 0.1, 0.73, BLACK);
    b.glow(52., 0.996, -15.37, 1.525, 0.025, 0.679, 0x617165);
    for x in [50.57, 53.43] {
        b.mat(Mat::Metal).cyl(x, 0.984, -15.4, 0.346, 0.19, IRON);
        b.mat(Mat::Metal).cyl(x, 1.085, -15.4, 0.362, 0.03, STEEL);
        b.cyl(x, 1.118, -15.4, 0.057, 0.054, BLACK);
        for i in 0..6 {
            let a = i as f32 * PI / 3.;
            b.cyl(
                x + 0.24 * a.cos(),
                1.109,
                -15.4 + 0.24 * a.sin(),
                0.076,
                0.024,
                BLACK,
            );
        }
    }
    b.box3(52., 1.028, -15.31, 2.34, 0.028, 0.173, BLACK);
    // The editing viewer and ruler.
    b.mat(Mat::Metal)
        .box3(52., 1.573, -15.702, 1.104, 0.779, 0.297, IRON);
    b.mat(Mat::Metal)
        .box3(52., 1.209, -15.74, 0.529, 0.636, 0.222, IRON);
    b.box3(52., 1.576, -15.534, 0.989, 0.661, 0.066, BLACK);
    b.light(52., 1.8, -15.01, 2.7, 0xc1f3fb, 0.36);
    shelves(b, 45.27, -15.16, true);
    shelves(b, 45.27, -12.58, true);
    // Racks of unspooled film strips hung to dry. A continuous cut-out
    // silhouette spans several disconnected frames.
    b.mat(Mat::Metal)
        .rail(50.1, 2.61, -9.59, 54.75, 2.61, -9.59, 0.024, STEEL);
    for x in [50.1, 54.75] {
        b.mat(Mat::Metal).cyl(x, 3.11, -9.59, 0.027, 0.996, IRON);
    }
    b.box3(52.47, 1.7, -9.15, 4.2, 2.39, 0.1, 0x9f856d);
    for i in 0..10 {
        let x = 50.59 + i as f32 * 0.401;
        let h = 1.56 + (i * 3 % 7) as f32 * 0.104;
        b.box3(x, 2.62 - h * 0.5, -9.59, 0.266, h, 0.023, BLACK);
        b.mat(Mat::Metal)
            .box3(x, 2.58, -9.59, 0.088, 0.18, 0.047, STEEL);
        for k in 0..6 {
            let y = 2.389 - k as f32 * 0.252;
            let ink = match k {
                1 | 2 => (4..=5).contains(&i),
                3..=5 => (2..=7).contains(&i),
                _ => false,
            };
            b.box3(
                x,
                y,
                -9.61,
                0.208,
                0.21,
                0.024,
                if ink { 0x491920 } else { 0x978378 },
            );
        }
    }
    b.block(52.4, -9.59, 4.63, 0.14);
    b.light(52.4, 2., -10.6, 4., 0xff715a, 0.82);
}

fn pumps(b: &mut Builder) {
    lamp(b, 31.6, -24.47, 0x84dfda, 7.);
    b.light(28.2, 1.2, -24.91, 4., 0xffb27e, 1.08);
    // The water mains climb over the doorway, leaving the north route open.
    for (a, e, riser) in [(25.28, 29.68, 29.68), (32.32, 37.65, 32.32)] {
        b.mat(Mat::Metal)
            .rail(a, 0.621, -25.52, e, 0.621, -25.52, 0.297, IRON);
        b.block((a + e) * 0.5, -25.52, e - a + 0.32, 0.62);
        b.mat(Mat::Metal)
            .cyl(riser, 1.79, -25.52, 0.296, 2.84, IRON);
    }
    b.mat(Mat::Metal)
        .rail(29.68, 3.06, -25.52, 32.32, 3.06, -25.52, 0.284, IRON);
    for (x, c, label) in [
        (28.98, 0x3477bd, "СИНИЙ   2"),
        (33.08, RED, "КРАСНЫЙ   5"),
        (34.82, 0xdcaf3d, "ЖЁЛТЫЙ   3"),
    ] {
        b.mat(Mat::Metal).cyl(x, 2.06, -25.52, 0.189, 3., c);
        for y in [1.03, 1.326, 2.67, 3.39] {
            b.mat(Mat::Metal).cyl(x, y, -25.52, 0.23, 0.098, STEEL);
        }
        b.box3(x, 2., -25.314, 1.62, 0.45, 0.069, c);
        b.sign(x, 2., -25.264, 1.45, 0.38, 0., label, PAPER, BLACK);
        b.mat(Mat::Metal)
            .rail(x, 1.18, -25.52, x, 1.18, -25.193, 0.234, IRON);
        b.mat(Mat::Paper)
            .rail(x, 1.18, -25.193, x, 1.18, -25.177, 0.192, PAPER);
        b.rail(x, 1.11, -25.151, x + 0.097, 1.289, -25.151, 0.017, RED);
    }
    b.mat(Mat::Rust).cyl(28., 1.98, -25.49, 0.256, 3.3, JADE);
    b.mat(Mat::Metal)
        .rail(28., 1.26, -25.47, 28., 1.26, -25.074, 0.129, IRON);
    for i in 0..12 {
        let a = i as f32 * PI / 6.;
        let point = |v: f32| (28. + 0.453 * v.cos(), 1.26 + 0.453 * v.sin());
        let (x, y) = point(a);
        let (xx, yy) = point(a + PI / 6.);
        b.rail(x, y, -25.05, xx, yy, -25.05, 0.053, RED);
        if i % 3 == 0 {
            b.rail(28., 1.26, -25.05, x, y, -25.05, 0.043, RED);
        }
    }
    b.rail(28., 1.26, -25.14, 28., 1.26, -24.961, 0.136, YELLOW);
    for x in [26.38, 28.21, 33.7] {
        b.mat(Mat::Rust).cyl(x, 1.41, -21.26, 0.8, 2.75, JADE);
        b.block(x, -21.26, 1.42, 1.42);
        for y in [0.19, 1.9, 2.68] {
            b.mat(Mat::Metal).cyl(x, y, -21.26, 0.832, 0.116, IRON);
        }
        b.mat(Mat::Rust).cyl(x, 3.15, -21.26, 0.172, 0.89, RUST);
        b.mat(Mat::Metal)
            .box3(x, 1.34, -22.047, 0.51, 0.36, 0.076, STEEL);
    }
    for j in 0..19 {
        b.box3(
            26.26 + j as f32 * 0.17,
            0.031,
            -23.38,
            0.09,
            0.034,
            0.43,
            BLACK,
        );
    }
}

fn vault(b: &mut Builder) {
    lamp(b, 51.6, -24.08, 0xfb784b, 5.9);
    shelves(b, 44.41, -25.17, true);
    shelves(b, 52.38, -20.89, true);
    b.mat(Mat::Metal)
        .wall(52., 1., -25.408, 1.83, 2., 0.875, IRON);
    b.box3(52., 1., -24.96, 1.597, 1.758, 0.123, BLACK);
    b.mat(Mat::Rust)
        .box3(52., 1., -24.9, 1.505, 1.687, 0.101, JADE);
    for y in [0.39, 1.64] {
        b.mat(Mat::Metal)
            .cyl(52.767, y, -24.807, 0.067, 0.29, STEEL);
    }
    for (r, z, c) in [
        (0.322, -24.78, BLACK),
        (0.229, -24.69, STEEL),
        (0.138, -24.61, IRON),
    ] {
        b.rail(52., 1.08, z - 0.12, 52., 1.08, z, r, c);
    }
    for k in 0..12 {
        let a = k as f32 * PI / 6.;
        let x = 52. + 0.263 * a.cos();
        let y = 1.08 + 0.263 * a.sin();
        b.mat(Mat::Paper)
            .box3(x, y, -24.767, 0.039, 0.039, 0.043, PAPER);
    }
    b.box3(51.435, 1.08, -24.774, 0.09, 0.52, 0.292, YELLOW);
    b.sign(
        52.,
        2.36,
        -25.814,
        2.28,
        0.371,
        0.,
        "НИТРАТНАЯ ПЛЁНКА",
        PAPER,
        0x64211b,
    );
    for i in 0..4 {
        let x = 43.42 + i as f32 * 0.6;
        b.cyl(x, 0.614, -20.61, 0.203, 1.135, RED);
        b.mat(Mat::Metal).cyl(x, 1.266, -20.61, 0.093, 0.19, IRON);
        b.mat(Mat::Metal)
            .rail(x, 1.34, -20.61, x + 0.17, 1.34, -20.61, 0.041, STEEL);
        b.mat(Mat::Paper).cyl(x, 0.75, -20.61, 0.21, 0.31, PAPER);
    }
    b.block(44.32, -20.61, 2.29, 0.42);
    b.light(44.27, 1.38, -21.7, 4.23, 0xa7b5d7, 0.85);
}

fn tunnel(b: &mut Builder) {
    // Heavy ribs, black water and lengths of exposed cable below the plenum.
    b.box3(40., 3.21, -30.04, 29.8, 0.764, 3.8, 0x25272a);
    for k in 0..10 {
        let x = 25.32 + k as f32 * 3.;
        b.mat(Mat::Metal)
            .box3(x, 2.75, -30.024, 0.231, 0.216, 3.81, IRON);
        // Offset the wall rib beside the letter instead of intersecting the paper.
        let rib = if k == 5 { 41.02 } else { x };
        b.mat(Mat::Metal)
            .wall(rib, 1.41, -31.7, 0.317, 2.82, 0.352, IRON);
        if k % 3 == 0 {
            b.glow(x, 2.389, -31.476, 0.157, 0.281, 0.102, 0xff3b25);
            b.light(x, 2.176, -30.81, 4.36, 0xf03721, 1.05);
        }
        for i in 0..4 {
            let dx = i as f32 * 0.75;
            let point = |d: f32| (x + d, 2.68 - (d * PI / 3.).sin() * 0.31, -29.79);
            let (x0, y0, z) = point(dx);
            let (x1, y1, _) = point(dx + 0.75);
            b.rail(x0, y0, z, x1, y1, z, 0.021, BLACK);
        }
    }
    for h in [0.37, 0.714, 2.497] {
        b.mat(Mat::Rust)
            .rail(25.22, h, -31.574, 54.78, h, -31.574, 0.126, RUST);
    }
    // Recessed storm drain, welded frame with sediment along the sill.
    b.box3(25.165, 1.28, -29.36, 0.134, 2.569, 2.35, BLACK);
    for j in -5..=5 {
        b.mat(Mat::Metal)
            .cyl(25.291, 1.231, -29.36 + j as f32 * 0.214, 0.036, 2.46, IRON);
    }
    for h in [0.09, 1.24, 2.46] {
        b.mat(Mat::Metal)
            .box3(25.324, h, -29.36, 0.056, 0.078, 2.36, IRON);
        for z in [-30.46, -28.26] {
            b.mat(Mat::Rust)
                .box3(25.361, h, z, 0.026, 0.036, 0.036, RUST);
        }
    }
    for i in 0..11 {
        let h = 0.04 + ((i * 5) % 7) as f32 * 0.023;
        b.box3(
            25.314,
            0.13 + h * 0.5,
            -30.43 + i as f32 * 0.214,
            0.034,
            h,
            0.028,
            RUST,
        );
    }
    b.light(25.974, 1.34, -29.36, 3., 0xc39c7b, 0.76);
    // A camera faces the note, set so its lens lines up with the long aisle.
    b.box3(40., 1.44, -31.818, 1.45, 1.16, 0.107, BLACK);
    for y in [0.89, 1.99] {
        b.mat(Mat::Metal)
            .box3(40., y, -31.69, 1.49, 0.072, 0.092, IRON);
    }
    for side in [-1., 1.] {
        for i in 0..4 {
            let x = 40. + side * (0.323 + i as f32 * 0.127);
            b.mat(Mat::Metal).cyl(x, 1.44, -31.69, 0.023, 1.1, STEEL);
            b.mat(Mat::Rust).cyl(x, 0.963, -31.69, 0.026, 0.076, RUST);
        }
    }
    b.mat(Mat::Metal)
        .box3(40., 1.80, -31.75, 0.69, 0.053, 0.042, IRON);
    b.mat(Mat::Paper)
        .box3(40., 1.45, -31.746, 0.526, 0.784, 0.04, PAPER);
    for j in 0..10 {
        b.box3(
            40.,
            1.69 - j as f32 * 0.053,
            -31.711,
            0.318 + (j % 3) as f32 * 0.027,
            0.013,
            0.012,
            if j == 8 { RED } else { IRON },
        );
    }
    b.box3(40., 1.8, -31.702, 0.036, 0.034, 0.104, RED);
    b.box3(40., 2.39, -31.24, 0.427, 0.247, 0.528, BLACK);
    b.mat(Mat::Metal)
        .rail(40., 2.382, -31.04, 40., 2.382, -30.89, 0.088, STEEL);
    b.glow(39.852, 2.402, -30.937, 0.042, 0.043, 0.102, 0xff2121);
    b.light(40., 1.8, -30.917, 3.48, 0xf9dfae, 1.);
    // A boot track abruptly becomes a trail of hand prints near the siren.
    for i in 0..9 {
        let x = 43.5 + i as f32 * 0.91;
        let sign = if i % 2 == 0 { 1. } else { -1. };
        let z = -30.48 + sign * 0.17;
        let c = 0x401d20;
        if i < 4 {
            b.box3(x, 0.009, z, 0.157, 0.018, 0.114, c);
            b.box3(x - 0.134, 0.009, z, 0.074, 0.018, 0.092, c);
        } else {
            b.box3(x, 0.01, z, 0.136, 0.02, 0.107, c);
            for k in -2..=2 {
                let len = 0.15 - (k as f32).abs() * 0.024;
                b.box3(
                    x + 0.071 + len * 0.5,
                    0.012,
                    z + k as f32 * 0.032,
                    len,
                    0.024,
                    0.019,
                    c,
                );
            }
        }
    }
    b.mat(Mat::Rust)
        .wall(54.627, 1.386, -30., 0.418, 1.432, 1.28, RUST);
    b.box3(54.39, 1.389, -30., 0.081, 1.223, 1.088, BLACK);
    b.mat(Mat::Metal)
        .rail(54.38, 1.45, -30., 54.299, 1.45, -30., 0.334, STEEL);
    b.rail(54.323, 1.45, -30., 54.196, 1.45, -30., 0.246, RED);
    b.sign(
        54.77,
        2.412,
        -30.,
        2.154,
        0.368,
        -RIGHT,
        "АВАРИЙНАЯ СИРЕНА",
        PAPER,
        0x802624,
    );
    b.glow(54.334, 0.968, -30., 0.033, 0.051, 0.599, 0xe3462a);
    b.light(53.671, 1.788, -30., 4., 0xff8464, 1.03);
}

pub fn build(b: &mut Builder) {
    shell(b);
    traces(b);
    for x in [25.15, 54.85] {
        let side = if x < 40. { 1. } else { -1. };
        for i in 0..7 {
            let h = 2.07 + i as f32 * 0.15;
            b.rail(
                x,
                h,
                -31.86,
                x + side * (3.2 - h) * 0.64,
                3.19,
                -31.86,
                0.006,
                0x958a7a,
            );
        }
        for j in 0..11 {
            let h = 0.12 + ((j * 7) % 11) as f32 * 0.029;
            b.box3(
                x,
                0.17 + h / 2.,
                -27. - j as f32 * 0.112,
                0.124,
                h,
                0.115,
                0x55453a,
            );
        }
    }
    lockers(b, 35., 1.53, -1.);
    lockers(b, 45., 1.53, -1.);
    lockers(b, 37., -20.45, -1.);
    lockers(b, 47., -20.45, -1.);
    noise_machine(b, 37.6, -12., -1.);
    noise_machine(b, 42.4, -23., 1.);
    generator(b);
    archive(b);
    recording(b);
    cutting_room(b);
    pumps(b);
    vault(b);
    tunnel(b);
}

// Mould follows the leaks around the service racetrack. The same tall
// scratch pattern occurs outside the studio and near the final hiding spot.
fn traces(b: &mut Builder) {
    for (x, z, s) in [
        (36.35, -5.14, -1.),
        (44., -8.86, 1.),
        (51.83, -16.14, -1.),
        (34.2, -19.86, 1.),
        (47., -26.14, -1.),
    ] {
        for i in 0..17 {
            let h = 0.28 + ((i * 157 + i * i * 7) % 19) as f32 * 0.055;
            let c = if i % 3 == 0 { 0x443434 } else { 0x493c35 };
            b.box3(
                x - 0.875 + i as f32 * 0.097,
                3.59 - h * 0.5,
                z - 0.038 * s,
                0.099,
                h,
                0.014,
                c,
            );
        }
    }
    for (x, z) in [(33.91, -16.12), (44.02, -26.12)] {
        for i in -2..=2 {
            let dx = i as f32 * 0.082;
            let y = 1.49 - (i as f32).abs() * 0.089;
            let hx = x + dx;
            b.rail(hx, y, z, hx + 0.115, y + 0.578, z, 0.018, 0x501715);
            b.rail(
                hx + 0.115,
                y + 0.578,
                z,
                hx + 0.144,
                y + 0.882,
                z,
                0.012,
                0x651714,
            );
        }
    }
    // Return markers face a player coming from the tunnel.
    for z in [-5., -16.] {
        b.sign(
            37.05,
            1.81,
            z - 0.116,
            1.39,
            0.3,
            PI,
            "<   ФОЙЕ",
            PAPER,
            0x23413c,
        );
        b.sign(
            42.95,
            1.81,
            z - 0.116,
            1.39,
            0.3,
            PI,
            "ФОЙЕ   >",
            PAPER,
            0x23413c,
        );
    }
    for x in [35., 45.] {
        b.light(x, 1.93, 0.6, 3.35, 0x81c9c1, 0.78);
    }
    for x in [37., 47.] {
        b.light(x, 1.93, -21.61, 3.35, 0x81c9c1, 0.78);
    }
    // Emergency wall lights at the far ends of the cross passages.
    for x in [25.15, 54.85] {
        for z in [-7., -18.] {
            b.mat(Mat::Metal).box3(x, 1.67, z, 0.17, 0.73, 0.325, IRON);
            b.glow(x, 1.67, z, 0.214, 0.57, 0.216, 0xff8a53);
            for i in -2..=2 {
                b.mat(Mat::Metal)
                    .box3(x, 1.67 + i as f32 * 0.112, z, 0.232, 0.029, 0.264, IRON);
            }
            b.light(x, 1.67, z, 2.84, 0xfb673f, 0.876);
        }
    }
}
