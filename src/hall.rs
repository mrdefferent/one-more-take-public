#![allow(clippy::approx_constant)] // Surveyed lengths in metres, not angular constants.
//! Hall three. The projection, three sprung chairs and two door leaves move,
//! so they are drawn separately. The left aisle and the right aisle loop behind
//! every row, even behind the seat that has been torn out.
//! Plan: booth at z=-7.75, rows 8 to 1 heading towards the screen at -25.6.
//! Keep the centre path at x=3.75 and both return aisles clear of debris.
//! Hall bounds x=-5..12.5 z=-26..-5 (17.5×21 m). 8 rows at 1.46 m.
//! Screen at z=-25.6, mic z=-22.72, booth x=0.9, case x=9.1.
use crate::{scene::Builder, surfaces::Material as Mat};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

const MID: f32 = 3.75;
const WOOD: u32 = 0x80402b;
const TRIM: u32 = 0xb17843;
const BRASS: u32 = 0xe5ac5d;
const IVORY: u32 = 0xffedbd;
const DARK: u32 = 0x281c24;
const BLACK: u32 = 0x100e16;
const STEEL: u32 = 0x79817c;
const WINE: u32 = 0x681630;
const RED: u32 = 0xb62d3b;

pub fn build(b: &mut Builder) {
    room(b);
    crate::darkroom::build(b);
    proscenium(b);
    seating(b);
    // Torn programmes caught behind the last row, outside the centre path.
    for i in 0..6 {
        let x = 6.54 + 0.153 * i as f32;
        let z = -10.12 + 0.072 * ((i * 3) % 5) as f32;
        b.box3(x, 0.026, z, 0.118, 0.005, 0.188, 0xaf9876);
        b.mat(Mat::Fabric)
            .box3(x, 0.03, z - 0.043, 0.108, 0.004, 0.026, WINE);
    }
    projector(b);
    film_case(b);
    poster(b);
    breaker(b);
}

fn room(b: &mut Builder) {
    b.stain(4.37, 0.017, -9.8, 0.54, 0.92);
    b.stain(3.19, 0.017, -17.2, 0.72, 0.55);
    b.stain(-4.47, 0.003, -12.4, 0.86, 1.53);
    b.mat(Mat::Linoleum)
        .box3(MID, -0.075, -15.5, 17.5, 0.15, 21., 0x48343b);
    b.box3(MID, 7.07, -15.5, 17.5, 0.14, 21., 0x221d2a);
    b.mat(Mat::Plaster)
        .wall(MID, 3.5, -26.1, 17.5, 7., 0.2, DARK);
    for s in [-1., 1.] {
        let x = MID + s * 8.75;
        if s > 0. {
            b.mat(Mat::Plaster)
                .wall(x + s * 0.1, 3.5, -15.5, 0.2, 7., 21., 0x52404a);
        }
        // The foyer wall already spans the first 18 cm behind the door.
        let end = MID + s * 4.975;
        b.mat(Mat::Plaster)
            .wall(end, 3.5, -5.115, 7.55, 7., 0.20, 0x45323a);
        b.mat(Mat::Wood)
            .box3(end, 0.60, -5.235, 7.55, 1.2, 0.08, WOOD);
        b.mat(Mat::Wood)
            .box3(end, 1.19, -5.29, 7.55, 0.055, 0.065, TRIM);
        b.mat(Mat::Wood)
            .box3(MID + s * 1.30, 1.42, -5.285, 0.19, 2.84, 0.17, WOOD);
        b.box3(MID + s * 1.38, 1.42, -5.384, 0.03, 2.84, 0.035, BRASS);
        if s > 0. {
            b.mat(Mat::Wood)
                .box3(x - s * 0.035, 0.58, -15.5, 0.07, 1.16, 21., WOOD);
        }
        for (y, h, d, c) in [
            (0.12, 0.24, 0.14, DARK),
            (1.16, 0.08, 0.13, TRIM),
            (1.22, 0.022, 0.14, BRASS),
            (5.73, 0.46, 0.28, DARK),
            (5.48, 0.052, 0.34, TRIM),
            (6.60, 0.36, 0.41, WOOD),
        ] {
            if s < 0. && y < 2. {
                continue;
            }
            b.box3(x - s * d * 0.5, y, -15.5, d, h, 21., c);
        }
        for i in 0..5 {
            let z = -6.9 - 4.28 * i as f32;
            b.mat(Mat::Wood)
                .box3(x - s * 0.11, 3.4, z, 0.24, 6.8, 0.52, WOOD);
            for dz in [-0.18, 0.18] {
                b.mat(Mat::Wood)
                    .box3(x - s * 0.242, 3.14, z + dz, 0.04, 4.84, 0.035, TRIM);
            }
            b.mat(Mat::Wood)
                .box3(x - s * 0.19, 5.36, z, 0.38, 0.3, 0.73, TRIM);
            b.box3(x - s * 0.23, 5.50, z, 0.46, 0.08, 0.86, BRASS);
            b.box3(x - s * 0.21, 0.69, z, 0.42, 1.38, 0.65, 0x64352c);
            b.block(x - s * 0.15, z, 0.52, 0.63);
            // Opaque glass, one dead fixture. The darkness frames the torn print.
            let lit = !(i == 2 && s > 0.);
            let lx = x - s * 0.375;
            b.cyl(lx, 2.49, z, 0.115, 0.16, BRASS);
            b.mat(Mat::Wood).cyl(lx, 3.22, z, 0.12, 0.09, TRIM);
            if lit {
                b.glow(lx, 2.87, z, 0.145, 0.62, 0.16, 0xffc27f);
                b.light(lx - s * 0.38, 2.85, z, 4.4, 0xff9b62, 1.46);
            } else {
                b.mat(Mat::Metal)
                    .box3(lx, 2.87, z, 0.145, 0.62, 0.16, STEEL);
                b.rail(
                    lx - 0.078,
                    2.9,
                    z - 0.1,
                    lx - 0.078,
                    2.73,
                    z + 0.1,
                    0.012,
                    BLACK,
                );
            }
            for k in -1..=1 {
                b.mat(Mat::Wood)
                    .cyl(lx - s * 0.09, 2.86, z + k as f32 * 0.072, 0.009, 0.66, TRIM);
            }
            if i < 4 && !(s < 0. && (i == 0 || i == 3)) {
                // Recessed acoustic fabric panels.
                let panel = z - 2.14;
                b.mat(Mat::Fabric)
                    .box3(x - s * 0.035, 3.4, panel, 0.075, 3.66, 3.46, 0x663344);
                for j in -4..=4 {
                    b.mat(Mat::Fabric).box3(
                        x - s * 0.082,
                        3.4,
                        panel + j as f32 * 0.37,
                        0.04,
                        3.64,
                        0.15,
                        0x552737,
                    );
                }
                for k in [-1., 1.] {
                    b.mat(Mat::Wood).box3(
                        x - s * 0.09,
                        3.4,
                        panel + k * 1.75,
                        0.06,
                        3.72,
                        0.05,
                        TRIM,
                    );
                    b.mat(Mat::Wood).box3(
                        x - s * 0.09,
                        3.4 + k * 1.84,
                        panel,
                        0.06,
                        0.05,
                        3.47,
                        TRIM,
                    );
                }
            }
        }
        for z in [-8.6, -14.85, -21.1] {
            let xx = MID + s * 4.42;
            b.mat(Mat::Wood).cyl(xx, 6.48, z, 0.017, 1.10, TRIM);
            b.mat(Mat::Wood).cyl(xx, 5.93, z, 0.44, 0.065, TRIM);
            b.cyl(xx, 5.82, z, 0.34, 0.17, 0xb49c72);
            b.cyl(xx, 5.70, z, 0.21, 0.08, 0xc0ac89);
            b.mat(Mat::Wood).cyl(xx, 5.62, z, 0.066, 0.11, WOOD);
        }
    }
    for z in [-6.9, -11.18, -15.46, -19.74, -24.02] {
        b.box3(MID, 6.85, z, 17.48, 0.31, 0.46, DARK);
        b.mat(Mat::Wood).box3(MID, 6.69, z, 17.48, 0.045, 0.5, TRIM);
    }
    for x in [MID - 2.65, MID + 2.65] {
        b.box3(x, 6.75, -15.45, 0.38, 0.47, 20.8, DARK);
        b.mat(Mat::Wood)
            .box3(x, 6.50, -15.45, 0.13, 0.04, 20.8, TRIM);
    }
    b.mat(Mat::Plaster)
        .box3(MID, 4.825, -5.115, 2.40, 4.35, 0.2, 0x45323a);
    b.mat(Mat::Wood)
        .box3(MID, 2.74, -5.29, 2.43, 0.16, 0.17, WOOD);
    b.box3(MID, 3.14, -5.34, 1.69, 0.45, 0.19, BLACK);
    b.sign(
        MID,
        3.14,
        -5.45,
        1.58,
        0.37,
        PI,
        "В Ы Х О Д",
        0xd1ffd4,
        0x12615a,
    );
    b.light(MID, 2.65, -6.28, 3.3, 0xffbf85, 1.03);

    // Observation windows. The middle pane is lit from somewhere upstairs.
    for n in -1..=1 {
        let x = MID + 2.66 * n as f32;
        b.mat(Mat::Wood)
            .box3(x, 4.65, -5.33, 1.77, 0.96, 0.28, TRIM);
        b.box3(x, 4.65, -5.49, 1.67, 0.87, 0.08, BLACK);
        if n == 0 {
            b.light(x, 4.64, -5.88, 2.15, 0xa3ccef, 0.55);
        }

        b.mat(Mat::Wood).box3(x, 4.15, -5.5, 1.86, 0.11, 0.61, WOOD);
    }
    b.mat(Mat::Carpet).rug(MID, -13.94, 2.32, 17.84, 0x922132);
    for s in [-1., 1.] {
        for (u, w, c) in [
            (1.13, 0.032, TRIM),
            (1.018, 0.072, 0x61202c),
            (0.926, 0.014, BRASS),
        ] {
            b.box3(MID + s * u, 0.021, -13.94, w, 0.008, 17.84, c);
        }
        for i in 0..48 {
            b.box3(
                MID + s * 1.02,
                0.029,
                -5.2 - 0.37 * i as f32,
                0.045,
                0.008,
                0.093,
                0xc8965e,
            );
        }
    }
}

fn proscenium(b: &mut Builder) {
    // Raised platform and velvet curtains. Keep the screen free for the reel.
    b.mat(Mat::Wood)
        .wall(MID, 0.23, -24.49, 17.48, 0.46, 3.02, 0x693324);
    b.mat(Mat::Wood)
        .box3(MID, 0.46, -24.51, 17.5, 0.037, 3.13, TRIM);
    b.box3(MID, 0.325, -22.968, 17.45, 0.035, 0.043, BRASS);
    for i in -10..=10 {
        b.box3(
            MID + i as f32 * 0.82,
            0.18,
            -22.966,
            0.036,
            0.26,
            0.04,
            TRIM,
        );
    }
    b.box3(MID, 3.17, -25.76, 12.22, 5.33, 0.29, BLACK);
    b.glow(MID, 3.17, -25.57, 11.8, 5.0, 0.06, 0x82909b);
    b.light(MID, 2.9, -24.4, 8.5, 0xabcfff, 1.23);
    for s in [-1., 1.] {
        let x = MID + s * 7.21;
        b.mat(Mat::Fabric)
            .box3(x, 3.40, -25.22, 2.49, 6.0, 1.14, WINE);
        for j in -5..=5 {
            let xx = x + j as f32 * 0.216;
            let palette = [0xbc233c, 0x912334, 0x801428];
            b.mat(Mat::Fabric).box3(
                xx,
                3.37,
                -24.6 + 0.035 * (j % 3) as f32,
                0.18,
                5.74,
                0.22,
                palette[(j + 5) as usize % 3],
            );
        }
        for (dy, h, c) in [(-0.10, 0.038, BRASS), (0., 0.14, TRIM), (0.1, 0.038, BRASS)] {
            b.box3(x, 2.25 + dy, -24.43, 2.44, h, 0.32, c);
        }
        b.cyl(x - s * 0.84, 1.98, -24.23, 0.049, 0.62, BRASS);
        b.mat(Mat::Wood)
            .cyl(x - s * 0.84, 1.58, -24.23, 0.11, 0.24, TRIM);
        b.light(x, 1.0, -23.39, 4.1, 0xff7250, 1.16);
        b.light(x, 5.23, -23.98, 3.1, 0xff9d61, 0.88);
    }
    b.mat(Mat::Fabric)
        .box3(MID, 6.37, -25.15, 17.49, 1.26, 1.22, WINE);
    for i in -35..=35 {
        let hem = 5.82 + 0.115 * (i as f32 * 0.54).cos();
        let x = MID + i as f32 * 0.246;
        b.box3(
            x,
            (6.99 + hem) * 0.5,
            -24.51,
            0.206,
            6.99 - hem,
            0.28,
            if i % 2 == 0 { 0x9f1e33 } else { WINE },
        );
        b.mat(Mat::Wood)
            .box3(x, hem, -24.35, 0.248, 0.052, 0.07, TRIM);
    }
    b.light(MID, 5.99, -23.9, 5.3, 0xff9e79, 0.68);
    for i in -7..=7 {
        let x = MID + i as f32 * 1.1;
        b.box3(x, 0.54, -23.38, 0.25, 0.13, 0.19, BLACK);
        b.glow(x, 0.611, -23.38, 0.17, 0.016, 0.13, 0xffba7d);
    }
    // Unplugged ribbon microphone waiting just off the edge of the stage.
    b.cyl(MID, 0.069, -22.72, 0.19, 0.08, BLACK);
    b.mat(Mat::Metal)
        .cyl(MID, 0.12, -22.72, 0.053, 0.086, STEEL);
    b.mat(Mat::Metal).cyl(MID, 0.71, -22.72, 0.017, 1.22, STEEL);
    b.cyl(MID, 1.069, -22.72, 0.028, 0.084, BRASS);
    b.mat(Mat::Metal)
        .box3(MID, 1.356, -22.72, 0.15, 0.035, 0.06, STEEL);
    b.mat(Mat::Metal)
        .box3(MID, 1.49, -22.72, 0.127, 0.194, 0.104, STEEL);
    for n in -3..=3 {
        b.box3(
            MID,
            1.49 + n as f32 * 0.023,
            -22.663,
            0.113,
            0.013,
            0.011,
            BLACK,
        );
    }
    b.box3(MID, 1.488, -22.653, 0.016, 0.204, 0.014, BRASS);
    b.block(MID, -22.72, 0.20, 0.20);
    b.rail(MID, 1.387, -22.75, MID + 0.14, 0.055, -22.82, 0.01, BLACK);
    b.rail(MID + 0.14, 0.055, -22.82, 5.47, 0.022, -22.21, 0.013, BLACK);
    b.rail(5.47, 0.022, -22.21, 6.9, 0.022, -22.66, 0.013, BLACK);
    b.mat(Mat::Metal)
        .rail(6.9, 0.022, -22.66, 7.09, 0.022, -22.72, 0.022, STEEL);
    b.box3(MID + 0.034, 1.424, -22.67, 0.025, 0.026, 0.038, 0xf32916);
    b.light(MID, 1.78, -22.01, 2.0, 0xffdb9a, 0.97);
}

fn seating(b: &mut Builder) {
    for r in 1..=8 {
        let z = -10.70 - (8 - r) as f32 * 1.46;
        for s in [-1., 1.] {
            let start = MID + s * 1.61;
            b.block(start + s * 2.55, z, 5.96, 0.68);
            // A narrow stripe of hot amber light under each aisle arm.
            let edge = start - s * 0.427;
            b.glow(edge - s * 0.045, 0.22, z, 0.026, 0.068, 0.157, 0xffb365);
            b.light(edge - s * 0.239, 0.29, z, 1.2, 0xff933f, 0.78);
            b.light(start, 1.94, z + 0.45, 3.46, 0xf9aaa1, 0.29);
            let end = start + s * 5.10;
            b.light(end, 1.7, z, 2.3, 0xed8d64, 0.24);
            for j in 0..=7 {
                let x = edge + s * 0.85 * j as f32;
                b.mat(Mat::Wood)
                    .box3(x, 0.46, z, 0.062, 0.51, 0.34, 0x452425);
                b.mat(Mat::Wood)
                    .box3(x, 0.71, z, 0.091, 0.074, 0.637, 0x935431);
            }
            for j in 0..7 {
                let x = start + s * 0.85 * j as f32;
                let seat = if s > 0. { 8 + j } else { 7 - j };
                let cloth = [RED, 0x9d2634, 0xb52237, 0x971c31, 0xbb3037][(r * 7 + seat * 3) % 5];
                let clue = matches!((r, seat), (8, 8) | (5, 7) | (2, 14));
                b.box3(x, 0.229, z, 0.37, 0.46, 0.318, DARK);
                if (r, seat) == (6, 11) {
                    // Someone pried the upholstered seat from its bolts.
                    b.box3(x, 0.46, z, 0.71, 0.042, 0.51, 0x472627);
                    for u in [-0.26, 0.26] {
                        b.mat(Mat::Metal)
                            .cyl(x + u, 0.522, z + 0.14, 0.016, 0.115, STEEL);
                    }
                    b.box3(x - 0.16, 0.51, z + 0.218, 0.112, 0.048, 0.079, 0x8b1c28);
                    continue;
                }
                if !clue {
                    cushion(b, x, z, cloth);
                }
                b.mat(Mat::Fabric)
                    .box3(x, 0.775, z + 0.235, 0.754, 0.809, 0.142, 0x7a1b2d);
                b.mat(Mat::Fabric)
                    .box3(x, 0.831, z + 0.164, 0.693, 0.686, 0.124, cloth);
                b.mat(Mat::Fabric)
                    .box3(x, 1.151, z + 0.221, 0.712, 0.102, 0.188, cloth);
                b.mat(Mat::Wood)
                    .box3(x, 0.53, z + 0.315, 0.57, 0.037, 0.03, WOOD);
                b.mat(Mat::Wood)
                    .box3(x, 0.981, z + 0.32, 0.195, 0.091, 0.024, TRIM);
                // All aisle tags use the same size. Tickets are small paper slips
                // on their backs, drawn separately so they disappear on pickup.
                if j == 0 || j == 6 {
                    // Piping catches a thin highlight. End seats have worn corners.
                    b.rail(
                        x - 0.332,
                        1.171,
                        z + 0.313,
                        x + 0.332,
                        1.171,
                        z + 0.313,
                        0.011,
                        0x973946,
                    );
                    if (r + seat) % 3 == 0 {
                        for k in 0..3 {
                            b.box3(
                                x + s * (0.21 + k as f32 * 0.025),
                                1.12 - k as f32 * 0.009,
                                z + 0.319,
                                0.022,
                                0.036,
                                0.01,
                                0xb07a59,
                            );
                        }
                    }
                    b.sign(
                        x,
                        0.981,
                        z + 0.337,
                        0.178,
                        0.081,
                        0.,
                        &format!("{seat}"),
                        0x3c231c,
                        TRIM,
                    );
                }
                if j == 0 {
                    b.mat(Mat::Wood)
                        .box3(edge - s * 0.046, 0.52, z, 0.03, 0.158, 0.276, TRIM);
                    b.sign(
                        edge - s * 0.068,
                        0.52,
                        z,
                        0.25,
                        0.137,
                        -s * FRAC_PI_2,
                        &format!("РЯД {r}"),
                        IVORY,
                        0x461521,
                    );
                }
            }
        }
    }
}

fn projector(b: &mut Builder) {
    let x = 0.9;
    let z = -7.75;
    b.block(x, z, 1.06, 1.30);
    // Portable 16 mm machine left on a caretaker's two-tier trolley.
    for dx in [-0.428, 0.428] {
        for dz in [-0.535, 0.535] {
            b.mat(Mat::Metal)
                .box3(x + dx, 0.514, z + dz, 0.053, 0.83, 0.06, STEEL);
            b.rail(
                x + dx - 0.03,
                0.08,
                z + dz,
                x + dx + 0.03,
                0.08,
                z + dz,
                0.08,
                BLACK,
            );
        }
    }
    for y in [0.206, 0.903] {
        b.mat(Mat::Wood).box3(x, y, z, 1.061, 0.081, 1.276, WOOD);
        b.mat(Mat::Metal)
            .box3(x, y - 0.03, z, 1.075, 0.036, 1.295, STEEL);
    }
    b.mat(Mat::Metal)
        .cyl(x - 0.087, 0.308, z + 0.21, 0.30, 0.119, STEEL);
    b.cyl(x - 0.087, 0.38, z + 0.21, 0.32, 0.043, 0xbcb5aa);
    b.cyl(x - 0.084, 0.443, z + 0.21, 0.28, 0.078, 0x606960);
    // Splicing tape and a grease pencil on the projector trolley.
    b.cyl(x - 0.399, 0.964, z + 0.39, 0.087, 0.04, 0xba9f6d);
    b.cyl(x - 0.399, 0.986, z + 0.39, 0.049, 0.004, WOOD);
    b.rail(
        x - 0.42,
        0.953,
        z - 0.3,
        x - 0.36,
        0.953,
        z + 0.09,
        0.009,
        0xb34430,
    );
    b.box3(x, 0.972, z, 0.56, 0.071, 0.94, BLACK);
    b.box3(x, 1.194, z, 0.485, 0.411, 0.81, 0x64716b);
    b.box3(x, 1.402, z, 0.52, 0.04, 0.86, DARK);
    for i in -4..=4 {
        b.box3(
            x + 0.241,
            1.22,
            z + 0.19 + i as f32 * 0.039,
            0.023,
            0.204,
            0.019,
            BLACK,
        );
    }
    b.box3(x + 0.251, 1.23, z - 0.19, 0.04, 0.255, 0.24, BLACK);
    b.mat(Mat::Wood)
        .box3(x + 0.264, 1.228, z - 0.187, 0.03, 0.208, 0.132, TRIM);
    b.rail(
        x + 0.273,
        1.23,
        z - 0.188,
        x + 0.35,
        1.23,
        z - 0.188,
        0.046,
        BLACK,
    );
    b.box3(x, 1.192, z + 0.421, 0.394, 0.297, 0.044, BLACK);
    for i in [-1., 0., 1.] {
        b.rail(
            x + 0.132 * i,
            1.18,
            z + 0.43,
            x + 0.132 * i,
            1.18,
            z + 0.499,
            0.048,
            STEEL,
        );
        b.box3(x + 0.132 * i, 1.205, z + 0.503, 0.009, 0.042, 0.009, IVORY);
    }
    b.sign(
        x,
        1.304,
        z + 0.45,
        0.294,
        0.079,
        0.,
        "К И Н А П",
        IVORY,
        0x273231,
    );
    for dz in [-0.438, 0.438] {
        let rz = z + dz;
        let y = 1.667;
        b.rail(
            x - 0.117,
            1.41,
            z + dz * 0.64,
            x - 0.117,
            y,
            rz,
            0.034,
            STEEL,
        );
        b.rail(x - 0.15, y, rz, x + 0.29, y, rz, 0.042, BRASS);
        b.rail(x + 0.06, y, rz, x + 0.165, y, rz, 0.247, BLACK);
        for dx in [0.041, 0.18] {
            b.rail(
                x + dx - 0.016,
                y,
                rz,
                x + dx + 0.016,
                y,
                rz,
                0.288,
                0xc1b898,
            );
            for i in 0..6 {
                let a = i as f32 * TAU / 6.;
                let (cy, cz) = (y + a.cos() * 0.177, rz + a.sin() * 0.177);
                b.rail(
                    x + dx - 0.021,
                    cy,
                    cz,
                    x + dx + 0.021,
                    cy,
                    cz,
                    0.07,
                    0x1e191b,
                );
            }
        }
        b.mat(Mat::Wood)
            .rail(x + 0.197, y, rz, x + 0.254, y, rz, 0.067, TRIM);
    }
    b.rail(x, 1.26, z - 0.401, x, 1.26, z - 0.553, 0.092, BLACK);
    b.mat(Mat::Wood)
        .rail(x, 1.26, z - 0.546, x, 1.26, z - 0.586, 0.102, TRIM);
    b.rail(x, 1.26, z - 0.585, x, 1.26, z - 0.597, 0.086, 0x798fa1);
    b.glow(x + 0.269, 1.071, z - 0.19, 0.02, 0.042, 0.038, 0xf97b48);
    // Frayed lead crawls toward the breaker along the outer aisle.
    b.rail(
        x - 0.21,
        1.021,
        z + 0.351,
        0.156,
        0.061,
        -6.87,
        0.019,
        BLACK,
    );
    b.rail(0.156, 0.061, -6.87, -3.52, 0.026, -7.98, 0.019, BLACK);
    b.rail(-3.52, 0.026, -7.98, -4.53, 0.026, -9.62, 0.019, BLACK);
    b.rail(-4.53, 0.026, -9.62, -4.79, 0.026, -12.14, 0.019, BLACK);
    b.light(x + 0.94, 2.36, z + 0.71, 3.14, 0xffce8c, 1.62);
}

fn film_case(b: &mut Builder) {
    let (x, z) = (9.10, -7.15);
    b.block(x, z, 1.52, 0.756);
    for u in [-0.64, 0.64] {
        for dz in [-0.29, 0.29] {
            b.mat(Mat::Wood)
                .box3(x + u, 0.328, z + dz, 0.085, 0.656, 0.085, WOOD);
        }
    }
    b.mat(Mat::Wood).box3(x, 0.636, z, 1.52, 0.119, 0.747, WOOD);
    b.mat(Mat::Wood)
        .box3(x, 0.702, z, 1.527, 0.038, 0.752, TRIM);
    b.box3(x, 0.927, z, 1.047, 0.431, 0.648, 0x35403e);
    b.box3(x, 1.073, z, 1.083, 0.113, 0.666, 0x495a4e);
    b.mat(Mat::Wood)
        .box3(x, 1.003, z, 1.097, 0.039, 0.677, TRIM);
    for u in [-0.438, 0.438] {
        b.box3(x + u, 0.934, z, 0.071, 0.434, 0.675, 0x75442e);
        b.box3(x + u, 0.972, z + 0.345, 0.091, 0.085, 0.028, BRASS);
        b.box3(x + u, 0.972, z + 0.36, 0.047, 0.043, 0.014, BLACK);
    }
    b.box3(x, 0.927, z + 0.375, 0.185, 0.131, 0.061, BRASS);
    for i in -1..=1 {
        b.box3(
            x + 0.047 * i as f32,
            0.927,
            z + 0.405,
            0.028,
            0.085,
            0.016,
            BLACK,
        );
    }
    b.box3(x + 0.08, 1.157, z - 0.036, 0.47, 0.021, 0.262, IVORY);
    b.box3(x + 0.15, 1.176, z + 0.061, 0.27, 0.018, 0.06, 0x7c2d2a);
    b.sign(
        x - 0.234,
        0.881,
        z + 0.339,
        0.21,
        0.108,
        0.,
        "ЗАЛ 3",
        IVORY,
        0x65232e,
    );
    b.light(x - 0.641, 1.98, z + 0.731, 3.18, 0xf9c28a, 1.28);
}

fn poster(b: &mut Builder) {
    let (x, z) = (12.31, -16.6);
    b.box3(x + 0.03, 1.57, z, 0.088, 1.746, 1.201, DARK);
    b.mat(Mat::Wood)
        .box3(x - 0.027, 1.57, z, 0.049, 1.687, 1.134, TRIM);
    b.box3(x - 0.064, 1.58, z, 0.031, 1.604, 1.061, 0x927353);
    b.box3(x - 0.087, 1.885, z, 0.023, 0.978, 1.05, 0x85252c);
    b.sign(
        x - 0.113,
        2.23,
        z,
        1.045,
        0.248,
        -FRAC_PI_2,
        "ТРОЙНОЙ СЕАНС",
        IVORY,
        0x85252c,
    );
    // Torn strips of paper beneath the printed programme.
    for j in -6..=6 {
        let dz = j as f32 * 0.079;
        let h = 0.04 + 0.11 * ((j + 6) * 7 % 5) as f32;
        b.box3(
            x - 0.087,
            1.399 - h * 0.5,
            z + dz,
            0.024,
            h,
            0.079,
            0x85252c,
        );
        b.box3(x - 0.103, 1.383 - h, z + dz, 0.025, 0.029, 0.079, 0xe2bd8c);
    }
    // Three titles are legible from the aisle, even before inspecting the print.
    let ink = 0x270e17;
    let paper = 0xffdb84;
    let dz = z - 0.371;
    for (i, title) in ["Открытый глаз", "Луна за окном", "Ключ от его комнаты"]
        .iter()
        .enumerate()
    {
        let y = 1.96 - i as f32 * 0.26;
        b.sign(
            x - 0.114,
            y,
            z + 0.134,
            0.726,
            0.164,
            -FRAC_PI_2,
            title,
            IVORY,
            0x85252c,
        );
        b.box3(x - 0.122, y + 0.124, z, 0.015, 0.009, 0.949, paper);
    }
    for j in -3..=3 {
        let h = 0.143 - (j as f32).abs() * 0.034;
        b.box3(
            x - 0.114,
            1.96,
            dz + 0.031 * j as f32,
            0.015,
            h,
            0.031,
            paper,
        );
    }
    b.rail(x - 0.123, 1.96, dz, x - 0.137, 1.96, dz, 0.058, ink);
    b.box3(x - 0.143, 1.984, dz - 0.014, 0.009, 0.027, 0.027, IVORY);
    b.rail(x - 0.102, 1.7, dz, x - 0.122, 1.7, dz, 0.094, paper);
    b.rail(
        x - 0.124,
        1.724,
        dz + 0.036,
        x - 0.138,
        1.724,
        dz + 0.036,
        0.082,
        0x85252c,
    );
    b.rail(
        x - 0.102,
        1.44,
        dz - 0.065,
        x - 0.122,
        1.44,
        dz - 0.065,
        0.059,
        paper,
    );
    b.rail(
        x - 0.123,
        1.44,
        dz - 0.065,
        x - 0.136,
        1.44,
        dz - 0.065,
        0.023,
        ink,
    );
    b.box3(x - 0.117, 1.44, dz + 0.042, 0.017, 0.031, 0.149, paper);
    for i in 0..2 {
        b.box3(
            x - 0.12,
            1.4,
            dz + 0.047 + i as f32 * 0.049,
            0.02,
            0.059,
            0.023,
            paper,
        );
    }
    b.box3(x - 0.116, 1.086, z + 0.176, 0.043, 0.327, 0.511, IVORY);
    b.box3(x - 0.142, 1.102, z + 0.176, 0.017, 0.254, 0.47, 0x292327);
    b.box3(x - 0.157, 1.101, z + 0.176, 0.017, 0.151, 0.401, 0x816e5f);
    b.box3(x - 0.173, 1.126, z + 0.176, 0.017, 0.018, 0.412, 0x42322f);
    for j in -1..=1 {
        b.box3(
            x - 0.182,
            1.10,
            z + 0.176 + j as f32 * 0.039,
            0.019,
            0.06,
            0.028,
            ink,
        );
    }
    b.block(12.36, z, 0.36, 1.15);
    b.light(11.52, 1.91, z - 0.23, 2.22, 0xa1d2ff, 1.36);
}

fn breaker(b: &mut Builder) {
    let (x, z) = (-4.78, -12.);
    b.block(x, z, 0.36, 0.55);
    b.box3(x - 0.033, 1.42, z, 0.174, 0.918, 0.611, 0x4b5752);
    b.mat(Mat::Metal)
        .box3(x + 0.062, 1.42, z, 0.042, 0.803, 0.562, STEEL);
    b.box3(x + 0.097, 1.426, z, 0.036, 0.475, 0.297, BLACK);
    for dz in [-0.103, 0.103] {
        b.rail(
            x + 0.109,
            1.52,
            z + dz,
            x + 0.281,
            1.34,
            z + dz,
            0.021,
            STEEL,
        );
    }
    b.rail(
        x + 0.281,
        1.34,
        z - 0.158,
        x + 0.281,
        1.34,
        z + 0.158,
        0.035,
        RED,
    );
    b.sign(
        x + 0.108,
        1.742,
        z,
        0.497,
        0.116,
        FRAC_PI_2,
        "ПИТАНИЕ",
        0x301720,
        0xe7b367,
    );
    b.glow(x + 0.101, 1.097, z, 0.027, 0.052, 0.082, 0xff592a);
    for dz in [-0.124, 0.124] {
        b.cyl(x - 0.021, 0.51, z + dz, 0.025, 0.96, BLACK);
        b.cyl(x - 0.06, 3.643, z + dz, 0.026, 3.56, BLACK);
    }
    b.light(x + 0.853, 1.89, z, 2.18, 0xff9e66, 1.22);
}

pub fn cushion(b: &mut Builder, x: f32, z: f32, cloth: u32) {
    b.mat(Mat::Fabric)
        .box3(x, 0.474, z - 0.061, 0.738, 0.16, 0.513, cloth);
    b.mat(Mat::Fabric)
        .box3(x, 0.424, z - 0.319, 0.72, 0.096, 0.04, WINE);
}
pub fn ticket(b: &mut Builder, stub: bool) {
    let paper = if stub { 0xffd9a1 } else { 0xddc9a4 };
    b.mat(Mat::Paper)
        .box3(0., 1.046, 0.352, 0.23, 0.112, 0.011, paper);
    for y in [1.009, 1.078] {
        b.box3(0., y, 0.36, 0.20, 0.006, 0.005, 0x8b4134)
    }
    b.box3(-0.062, 1.044, 0.36, 0.047, 0.047, 0.005, 0x862a24);
    b.box3(0.038, 1.045, 0.36, 0.104, 0.013, 0.005, 0x6b3b2b);
    if stub {
        for n in -4..=4 {
            b.box3(
                n as f32 * 0.024,
                1.086,
                0.368,
                0.014,
                0.015,
                0.009,
                0x201016,
            );
        }
    }
}
