use super::*;
pub(super) fn piano() -> Clip {
    let mut c = Clip::new(30.);
    for (at, key, touch) in [
        (0.4, 50, 0.71),
        (0.53, 57, 0.43),
        (1.3, 65, 0.88),
        (2.7, 64, 0.68),
        (3.4, 60, 0.5),
        (6.2, 46, 0.55),
        (6.4, 53, 0.36),
        (6.62, 62, 0.9),
        (9.5, 57, 0.44),
        (10.4, 65, 0.5),
        (13.4, 48, 0.56),
        (13.54, 55, 0.43),
        (14.6, 67, 0.85),
        (15.4, 65, 0.53),
        (16.9, 60, 0.55),
        (19.4, 45, 0.68),
        (19.52, 52, 0.4),
        (20.4, 64, 0.73),
        (21.88, 62, 0.52),
        (23.4, 61, 0.32),
        (25.3, 50, 0.53),
        (25.43, 57, 0.31),
        (25.64, 62, 0.64),
    ] {
        let hz = 440. * 2f32.powf((key as f32 - 69.) / 12.);
        let pan = (key as f32 - 57.) / 32.;
        // Slightly detuned paired strings, short bright upper harmonics.
        for (ratio, amp, len) in [
            (1., 0.095, 4.25),
            (1.003, 0.038, 3.6),
            (2.003, 0.028, 2.3),
            (3.01, 0.009, 1.3),
        ] {
            let f = hz * ratio;
            c.tone(at, len, (f, f * 0.999), amp * touch, pan);
        }
        c.noise(at, 0.124, 830., 0.034 * touch, pan);
    }
    c.room(0.054, 0.18);
    c.room(0.131, 0.16);
    c
}

pub(super) fn rain() -> Clip {
    let mut c = Clip::new(6.);
    let mut rng = Noise(0x4d37);
    for pan in [-0.88, 0.88] {
        let (mut air, mut wet) = (0., 0.);
        c.layer(0., 6., pan, |t| {
            let n = rng.next();
            air += 0.052 * (n - air);
            wet += 0.32 * (n - wet);
            let gust = 0.94 + 0.2 * (t * TAU / 6.).sin();
            gust * (air * 0.132 + wet * 0.023)
        });
    }
    for _ in 0..29 {
        let at = 2.84 + 2.81 * rng.next();
        let pan = rng.next();
        let f = 1700. + 600. * rng.next();
        c.noise(at, 0.067, f, 0.052, pan);
        c.tone(at, 0.081, (f, f * 1.17), 0.009, pan);
    }
    c
}

pub(super) fn projector() -> Clip {
    let mut c = Clip::new(3.);
    let mut rng = Noise(3467);
    c.layer(0., 3., -0.33, |t| {
        0.029 * (TAU * 50. * t).sin() + 0.014 * (TAU * 100. * t).sin()
    });
    for i in 0..72 {
        let at = (i as f32 + 0.07 + 0.03 * rng.next()) / 24.;
        let gain = 0.92 + rng.next() * 0.22;
        c.noise(at, 0.021, 2570., 0.24 * gain, -0.4);
        c.noise(at + 0.017, 0.018, 1400., 0.19 * gain, -0.4);
        c.tone(at, 0.031, (482., 447.), 0.052 * gain, -0.37);
    }
    c.room(0.066, 0.28);
    c
}

pub(super) fn pressure() -> Clip {
    // Irregular pressure in the ducts. Slightly detuned bass leaves a slow
    // beat. The upper partials keep it audible on small speakers.
    let mut c = Clip::new(18.7);
    for (at, len, hz, pan) in [
        (0.8, 6.4, 43.7, -0.16),
        (8.6, 2.8, 48.4, 0.3),
        (11.2, 5.3, 41.2, 0.11),
    ] {
        c.layer(at, len, pan, |t| {
            let phase = TAU * hz * t + 0.61 * (t * 2.95).sin();
            let swell = (0.5 * TAU * t / len).sin().powi(2);
            swell
                * (0.095 * phase.sin()
                    + 0.043 * (phase * 1.019).sin()
                    + 0.041 * (phase * 2.004).sin()
                    + 0.025 * (phase * 2.973).sin())
        });
    }
    c
}

pub(super) fn chase() -> Clip {
    let mut c = Clip::new(4.);
    for i in 0..8 {
        let at = 0.5 * i as f32;
        c.tone(at, 0.33, (103., 34.), 0.173, 0.);
        c.tone(at + 0.15, 0.28, (88., 31.), 0.128, 0.);
        c.noise(at, 0.42, 226., 0.45, 0.);
    }
    c.layer(0., 4., 0., |t| {
        let bow = (TAU * 2. * t).cos().abs();
        let scrape = (TAU * t * 145. + 2. * (TAU * 4. * t).sin()).sin();
        bow * (scrape * 0.035 + 0.024 * (TAU * t * 153.5).sin())
    });
    c
}

pub(super) fn foley(key: &str, len: f32) -> Clip {
    if key == "pupue" {
        return decode(include_bytes!("../../assets/pupue.wav")).expect("PUPUE PCM");
    }
    let mut c = Clip::new(len);
    match key {
        "boom" => {
            c.noise(0., 0.21, 2900., 0.54, 0.);
            c.noise(0.03, 1.22, 175., 0.64, 0.);
            c.resonate(0., 0.91, (138., 32.), 0.56, 0.);
            c.noise(0.21, 0.63, 680., 0.18, -0.42);
        }
        "boot_left" | "boot_right" => {
            let p = if key == "boot_left" { -0.78 } else { 0.78 };
            c.noise(0., 0.24, 340., 0.34, p);
            c.resonate(0., 0.26, (92., 36.), 0.24, p);
            c.noise(0.117, 0.23, 1820., 0.14, p);
            c.resonate(0.141, 0.13, (321., 301.), 0.044, p);
            c.head_shadow(p);
            c.room(0.117, 0.49);
        }
        "fold_left" | "fold_right" => {
            let p = if key == "fold_left" { -0.74 } else { 0.74 };
            // Upholstery releases, the hinge sticks halfway, then the seat
            // hits its wood stop. Each smaller squeak accelerates.
            c.noise(0.01, 0.48, 860., 0.19, p);
            let mut rng = Noise(0x11353);
            let mut at = 0.114;
            while at < 1.08 {
                let u = at / 1.08;
                let f = 201. + 157. * u + 18. * rng.next();
                let a = 0.053 + 0.021 * rng.next();
                c.resonate(at, 0.126, (f, f * 0.78), a, p);
                c.resonate(at, 0.087, (f * 2.81, f * 2.65), a * 0.41, p);
                at += 0.077 - 0.055 * u + 0.008 * rng.next();
                if at > 0.43 && at < 0.58 {
                    at = 0.58;
                }
            }
            c.resonate(1.107, 0.40, (135., 69.), 0.15, p);
            c.resonate(1.183, 0.32, (112., 61.), 0.06, p);
            c.noise(1.107, 0.29, 340., 0.42, p);
            c.head_shadow(p);
            c.room(0.082, 0.31);
            c.room(0.149, 0.17);
        }
        "punch" => {
            // Two unequal clicks. The second is the spring snapping back.
            for (at, level) in [(0.017, 1.), (0.222, 0.74)] {
                c.noise(at, 0.054, 3180., 0.35 * level, -0.21);
                for (hz, gain, decay) in [
                    (479., 0.128, 0.08),
                    (1559., 0.08, 0.22),
                    (2413., 0.038, 0.107),
                ] {
                    c.resonate(at, decay, (hz, hz * 0.987), gain * level, -0.21)
                }
            }
            c.room(0.055, 0.23);
        }
        "behind" => {
            // Dry and very close. The inhale passes the ear, cloth catches,
            // the exhale ends abruptly, before the rest of the room returns.
            let mut rng = Noise(0x87beb);
            for (at, duration, p) in [(0.015, 0.51, -0.36), (0.68, 0.87, 0.85)] {
                let (mut low, mut air) = (0., 0.);
                c.layer(at, duration, p, |t| {
                    let n = rng.next();
                    low += 0.042 * (n - low);
                    air += 0.274 * (n - air);
                    let u = t / duration;
                    let breath = (TAU * 0.5 * u).sin() * (1. - u).sqrt();
                    let throat = (TAU * t * (134. - 19. * u) + 0.83 * (t * 83.).sin()).sin();
                    breath * (0.225 * (air - low) + 0.267 * low + 0.028 * throat)
                })
            }
            c.noise(0.518, 0.32, 2140., 0.112, 0.3);
            c.noise(0.566, 0.22, 1367., 0.085, 0.73);
        }
        "cut" => {
            // Film perforations clicking as the shutter coasts to a halt.
            c.resonate(0., 1.32, (95., 17.), 0.116, -0.33);
            let mut at = 0.012;
            for i in 0..14 {
                let u = i as f32 / 14.;
                let f = 475. - 280. * u;
                c.noise(at, 0.053, 2090. - 1440. * u, 0.25 - 0.16 * u, -0.41);
                c.resonate(at, 0.081, (f, f * 0.81), 0.084 - u * 0.042, -0.41);
                at += 1. / 24. + 0.173 * u * u;
            }
            c.resonate(at, 0.25, (99., 46.), 0.113, -0.41);
            c.room(0.082, 0.17);
        }
        "drag_left" | "drag_right" => {
            let p = if key == "drag_left" { -0.78 } else { 0.78 };
            let mut rng = Noise(0x10ab);
            for (at, duration, level) in [(0.025, 0.59, 0.8), (0.97, 0.95, 1.)] {
                c.resonate(at, 0.39, (104., 56.), 0.077 * level, p);
                let mut low = 0.;
                c.layer(at, duration, p, |t| {
                    low += 0.101 * (rng.next() - low);
                    let rub = 0.75 + 0.25 * (t * (117. - t * 42.)).sin();
                    let env = (TAU * 0.5 * t / duration).sin().powi(2);
                    0.258 * low * level * env * rub
                });
            }
            c.head_shadow(p);
            c.room(0.054, 0.4);
            c.room(0.137, 0.28);
        }
        "hush" => {
            let mut rng = Noise(0xbefe);
            let mut air = 0.;
            c.layer(0., 0.62, 0., |t| {
                let u = t / 0.62;
                air += (0.16 - 0.14 * u) * (rng.next() - air);
                let env = (u * 2.).min(1.) * ((1. - u) * 12.).min(1.);
                env * (0.145 * air + 0.087 * (TAU * t * (90. - 34. * u)).sin())
            });
        }
        "answer" => {
            // A microphone test comes back in the wrong register and tempo.
            for (at, length, hz, p) in [
                (0.026, 0.19, 248., -0.1),
                (0.15, 0.15, 256., -0.1),
                (0.944, 0.61, 108., 0.41),
                (1.29, 0.92, 93., 0.34),
            ] {
                c.noise(at, length * 0.48, 810., 0.31, p);
                c.layer(at, length, p, |t| {
                    let u = t / length;
                    let phase = TAU * hz * t * (1. - 0.13 * u) + 1.8 * (45. * t).sin();
                    let env = (t * 147.).min(1.) * (-5.8 * u).exp();
                    env * (0.126 * phase.sin()
                        + 0.054 * (3. * phase).sin()
                        + 0.028 * (phase * 5.02).sin())
                })
            }
            c.room(0.087, 0.31);
            c.room(0.153, 0.16);
        }
        "left" | "right" | "carpet_left" | "carpet_right" => {
            let p = if key.ends_with("left") { -0.23 } else { 0.23 };
            c.noise(0., 0.33, 190., 0.52, p);
            c.noise(0.078, 0.21, 850., 0.10, p);
            c.noise(0.024, 0.19, 94., 0.34, p);
        }
        "click" => {
            c.noise(0., 0.058, 2400., 0.19, 0.);
            c.noise(0.028, 0.07, 540., 0.24, 0.);
        }
        "door" | "locker_open" | "locker_close" => {
            c.noise(0., 0.17, 940., 0.45, -0.15);
            c.resonate(0.03, 0.24, (190., 74.), 0.09, -0.15);
            c.layer(0.087, 0.67, 0.2, |t| {
                let hinge = TAU * t * (305. - 83. * t) + 3. * (52. * t).sin();
                (4.68 * t).sin() * (0.041 * hinge.sin() + 0.019 * (1.97 * hinge).sin())
            });
            c.noise(0.661, 0.36, 170., 0.9, 0.);
            c.resonate(0.661, 0.36, (91., 43.), 0.098, 0.);
        }
        "paper" | "photo" => {
            c.noise(0., 0.117, 2900., 0.21, -0.42);
            c.noise(0.083, 0.31, 3700., 0.16, 0.33);
            if key == "photo" {
                c.noise(0.12, 0.52, 1550., 0.09, -0.21);
                c.noise(0.32, 0.47, 620., 0.11, 0.51);
            }
        }
        "knock" => {
            for at in [0., 0.209, 0.691] {
                c.noise(at, 0.22, 457., 0.52, -0.65);
                c.resonate(at, 0.39, (167., 84.), 0.131, -0.65);
            }
            c.room(0.102, 0.43);
        }
        "heartbeat" => {
            c.resonate(0., 0.35, (94., 42.), 0.154, 0.);
            c.resonate(0.18, 0.38, (81., 38.), 0.123, 0.);
            c.noise(0., 0.31, 103., 0.5, 0.);
        }
        "shock" => {
            c.resonate(0., 1.9, (130., 29.), 0.199, 0.);
            c.resonate(0.04, 1.9, (311., 234.), 0.069, 0.46);
            c.resonate(0.04, 1.7, (315., 289.), 0.072, -0.5);
            c.noise(0., 1.53, 122., 0.86, 0.);
            c.noise(0.047, 1.15, 970., 0.35, 0.);
            c.room(0.123, 0.4);
        }
        "crack" => {
            // Jaw: three dry ratcheting snaps over a low thud.
            c.noise(0., 0.05, 5200., 0.95, 0.);
            c.noise(0.07, 0.06, 3600., 0.8, -0.2);
            c.noise(0.14, 0.05, 4700., 0.7, 0.2);
            c.resonate(0., 0.28, (150., 48.), 0.3, 0.);
            c.resonate(0.07, 0.1, (700., 240.), 0.12, 0.);
            c.room(0.05, 0.25);
        }
        "rasp" => {
            // Wet, rattling breath from far too close, with a low growl underneath.
            let mut rng = Noise(7717);
            let mut low = 0.;
            c.layer(0., 1.35, 0., |t| {
                low += 0.20 * (rng.next() - low);
                let wobble = 0.55 + 0.45 * (t * 31.).sin();
                let swell = (t * 5.).min(1.) * (-1.7 * (t - 0.35).max(0.)).exp();
                low * wobble * swell * 1.35
            });
            c.resonate(0.03, 1.3, (84., 52.), 0.11, 0.);
            c.resonate(0.03, 1.3, (87., 55.), 0.09, 0.);
            c.room(0.09, 0.3);
        }
        "light" => {
            c.noise(0., 0.116, 1230., 0.42, 0.);
            c.noise(0.042, 0.1, 2113., 0.25, 0.);
            c.noise(0.016, 0.13, 320., 0.37, 0.);
        }
        "projector" => {
            c.noise(0., 0.29, 490., 0.46, -0.4);
            c.resonate(0., 0.79, (49., 103.), 0.14, -0.4);
            c.noise(0.17, 0.47, 1710., 0.15, -0.4);
        }
        "rewire" => {
            c.noise(0., 0.127, 4260., 0.25, 0.);
            c.noise(0.103, 0.27, 2100., 0.28, -0.1);
            c.resonate(0.12, 0.78, (97., 96.), 0.133, -0.1);
            c.resonate(0.14, 0.67, (288., 296.), 0.052, 0.14);
        }
        "phone" => {
            for i in 0..12 {
                let at = i as f32 * 0.056;
                let f = if i % 2 == 0 { 791. } else { 943. };
                c.resonate(at, 0.21, (f, f), 0.087, 0.4);
                c.resonate(at, 0.16, (f * 2.72, f * 2.72), 0.031, 0.38);
            }
            c.room(0.087, 0.29);
        }
        "radio" => {
            c.noise(0., 1.2, 3320., 0.179, 0.);
            c.noise(0.05, 0.47, 560., 0.19, 0.);
            c.noise(0.46, 0.48, 4231., 0.135, 0.);
            c.noise(0.47, 0.36, 820., 0.22, 0.);
        }
        "breath" => {
            let mut rng = Noise(722);
            let (mut low, mut high) = (0., 0.);
            c.layer(0., 1.52, 0.74, |t| {
                let n = rng.next();
                low += 0.032 * (n - low);
                high += 0.17 * (n - high);
                let env = (t * 2.057).sin().powi(2);
                env * ((high - low) * 0.117
                    + low * 0.166
                    + 0.019 * (TAU * t * (146. - t * 28.)).sin())
            });
        }
        "metal" => {
            for (at, p) in [(0., 0.77), (0.138, 0.56), (0.48, 0.34)] {
                c.noise(at, 0.15, 970., 0.41, p);
                for (hz, amp) in [(194., 0.099), (365., 0.054), (891., 0.033), (1475., 0.016)] {
                    c.resonate(at, 1.15, (hz, hz - 3.), amp, p);
                }
            }
            c.room(0.073, 0.32);
            c.room(0.163, 0.29);
        }
        "rustle" => {
            let mut rng = Noise(0xac01);
            for i in 0..21 {
                let at = i as f32 / 30. + 0.04 * (1. + rng.next());
                let p = -0.91 + at * 0.65;
                c.noise(
                    at,
                    0.21,
                    1445. + 716. * rng.next(),
                    0.067 + rng.next() * 0.027,
                    p,
                );
            }
        }
        _ => unreachable!("unknown foley"),
    }
    c
}

// Short vowels: vary the strength of each harmonic around two formants.
// Max, Alice and the imitation have different vocal ranges and pitch curves.
pub(super) fn syllable(actor: usize, emotion: usize, vowel: usize, variant: usize) -> Clip {
    let other = actor == 2;
    let len = if other {
        0.128
    } else {
        [0.081, 0.092, 0.063][emotion]
    };
    let mut c = Clip::new(if other { 0.38 } else { len });
    let hz = [118., 201., 86.][actor] * [1., 1.052, 1.164][emotion] * [0.971, 1.039][variant];
    let (a, b) = [(735., 1340.), (385., 1930.), (475., 965.)][vowel];
    let scale = [1., 1.14, 0.8][actor];
    let pitch_delta = [0.056, 0.12, -0.18][emotion] + [-0.1, 0.01][variant];
    for n in 1..=18 {
        let f = hz * n as f32;
        let peak = |freq: f32, width: f32| 1. / (1. + ((f - freq * scale) / width).powi(2));
        let level = (0.189 * peak(a, 196.) + 0.114 * peak(b, 271.) + 0.059) / n as f32;
        c.layer(0., len, 0., |t| {
            let phase = TAU * f * t * (1. + pitch_delta * 0.5 * t / len);
            let env = (t / 0.009).min(1.) * (1. - t / len);
            level * phase.sin() * env
        });
    }
    c.noise(0., len, 2190., 0.061, 0.);
    if other {
        c.tone(0.048, 0.22, (hz * 1.44, 69.), 0.057, -0.42);
        c.tone(0.089, 0.26, (hz * 0.94, hz * 0.55), 0.088, 0.52);
        c.room(0.075, 0.35);
    }
    c
}

// Optional assets/sfx/<key>.wav (PCM16) or .ogg (Vorbis), 44.1 kHz.
// Each second column is the target duration in seconds. Loops: rain 6, projector_loop 3.
