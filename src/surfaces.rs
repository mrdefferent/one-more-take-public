//! Seamless 128 px tiles: plaster, brick, timber, upholstery, lino and oxidised steel.
use macroquad::prelude::*;
pub fn atlas() -> Texture2D {
    let mut image = Image::gen_image_color(128, 768, WHITE);
    let mut seed = 93811u32;
    for y in 0..768 {
        for x in 0..128 {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            let dust = (seed >> 16) as f32 / 65536. - 0.5;
            let v = y % 128;
            let a = x as f32 * std::f32::consts::TAU / 128.;
            let b = v as f32 * std::f32::consts::TAU / 128.;
            let stain = (3. * a + b.sin() * 2.).sin() * (2. * b + a.sin()).cos();
            let mut tint = Vec3::ONE;
            let l = match y / 128 {
                0 => 0.82 + 0.18 * dust + 0.055 * stain,
                1 => {
                    if v % 16 < 2 || (x + (v / 16 % 2) * 16) % 32 < 2 {
                        0.51
                    } else {
                        0.81 + 0.18 * dust + 0.06 * stain
                    }
                }
                2 => {
                    0.81 + 0.066 * (b * 14. + stain * 3. + a.sin()).sin()
                        + dust * 0.11
                        + 0.085 * stain
                }
                3 => 0.82 + 0.068 * ((x + v) % 3) as f32 + 0.13 * dust,
                4 => {
                    if x % 64 == 0 || v % 64 == 0 {
                        0.63
                    } else {
                        0.84 + 0.08 * stain + dust * 0.13
                    }
                }
                _ => {
                    if stain + dust * 0.55 > 0.74 {
                        tint = vec3(1., 0.64, 0.44)
                    }
                    0.84 + 0.13 * dust + 0.09 * stain
                }
            };
            let c = tint * l;
            image.set_pixel(x, y, Color::new(c.x, c.y, c.z, 1.));
        }
    }
    let tex = Texture2D::from_image(&image);
    tex.set_filter(FilterMode::Linear);
    tex
}
pub fn kind(c: u32) -> u8 {
    match c {
        0x625e57 | 0x626464 => 1,
        0x80402b | 0x935431 | 0x674335 | 0xb17843 | 0x452425 => 2,
        0x7a1b2d | 0xb62d3b | 0x9d2634 | 0xb52237 | 0x971c31 | 0xbb3037 | 0x681630 | 0xa32635 => 3,
        0x54524c | 0x47363a | 0x43464c | 0x625c56 => 4,
        0x939893 | 0x79817c | 0x394043 | 0x66817b | 0x803b29 | 0x466460 => 5,
        _ => 0,
    }
}
