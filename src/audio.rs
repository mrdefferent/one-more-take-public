//! Original score and foley. Generate once at startup, then use the native
//! mixer for playback. Optional WAV/Vorbis overrides are decoded before gameplay.
use macroquad::audio::{
    load_sound_from_bytes, play_sound, set_sound_volume, stop_sound, PlaySoundParams, Sound,
};
use std::f32::consts::TAU;

// quad-snd mixes interleaved stereo at this rate on Windows and Linux.
const RATE: u32 = 44_100;
const SR: f32 = RATE as f32;

struct Noise(u32);

impl Noise {
    fn next(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        self.0 as i32 as f32 / i32::MAX as f32
    }
}

struct Clip(Vec<[f32; 2]>);

impl Clip {
    fn new(seconds: f32) -> Self {
        Self(vec![[0.; 2]; (SR * seconds).round() as usize])
    }

    fn layer(&mut self, start: f32, length: f32, pan: f32, mut sample: impl FnMut(f32) -> f32) {
        let offset = (SR * start) as usize;
        let left = (1. - pan).sqrt();
        let right = (1. + pan).sqrt();
        for (i, frame) in self
            .0
            .iter_mut()
            .skip(offset)
            .take((SR * length) as usize)
            .enumerate()
        {
            let s = sample(i as f32 / SR);
            frame[0] += s * left;
            frame[1] += s * right;
        }
    }

    // Linear pitch sweep with phase integral, short attack, exponential decay.
    fn tone(&mut self, at: f32, len: f32, pitch: (f32, f32), gain: f32, pan: f32) {
        let slope = (pitch.1 - pitch.0) / (2. * len);
        self.layer(at, len, pan, |t| {
            let env = (t * 230.).min(1.) * (-6.5 * t / len).exp();
            gain * env * (TAU * t * (pitch.0 + t * slope)).sin()
        });
    }

    // Short impacts excite a damped noisy resonator, not a keyboard oscillator.
    fn resonate(&mut self, at: f32, len: f32, pitch: (f32, f32), gain: f32, pan: f32) {
        let mut rng = Noise(0x11cf15 ^ pitch.0.to_bits());
        let (mut x, mut y) = (0., 0.);
        self.layer(at, len, pan, |t| {
            let f = pitch.0 + (pitch.1 - pitch.0) * t / len;
            let angle = TAU * f / SR;
            let (sin, cos) = angle.sin_cos();
            let loss = (angle * 0.13).clamp(0.002, 0.12);
            let drive = rng.next() * (loss * 2.).sqrt();
            (x, y) = (
                (cos * x - sin * y) * (1. - loss) + drive,
                (sin * x + cos * y) * (1. - loss),
            );
            y * gain * (t * 310.).min(1.) * (-5. * t / len).exp()
        })
    }
    fn noise(&mut self, at: f32, len: f32, hz: f32, gain: f32, pan: f32) {
        let mut rng = Noise(2437 ^ (hz * SR + at * 500.) as u32);
        let alpha = 1. - (-TAU * hz / SR).exp();
        let mut low = 0.;
        self.layer(at, len, pan, |t| {
            low += alpha * (rng.next() - low);
            low * gain * (t * 450.).min(1.) * (-6. * t / len).exp()
        });
    }

    fn room(&mut self, seconds: f32, reflection: f32) {
        // A few quiet cross-channel reflections, attenuated each round trip.
        let delay = (SR * seconds) as usize;
        for i in delay..self.0.len() {
            let [l, r] = self.0[i - delay];
            self.0[i][0] += r * reflection;
            self.0[i][1] += l * reflection;
        }
    }

    // For lateral cues the farther ear receives a delayed, less bright copy.
    // Apply before the reflected paths, which arrive from the opposite side.
    fn head_shadow(&mut self, side: f32) {
        let ear = usize::from(side < 0.);
        let mut delay = [0.; 19]; // 0.43 ms at 44.1 kHz
        let mut low = 0.;
        for (i, frame) in self.0.iter_mut().enumerate() {
            let slot = i % delay.len();
            low += 0.34 * (frame[ear] - low);
            frame[ear] = std::mem::replace(&mut delay[slot], low);
        }
    }

    fn wav(&self) -> Vec<u8> {
        let data_size = self.0.len() as u32 * 4;
        let mut bytes = Vec::with_capacity(44 + data_size as usize);
        bytes.extend(b"RIFF");
        bytes.extend((36 + data_size).to_le_bytes());
        bytes.extend(b"WAVEfmt ");
        bytes.extend(16u32.to_le_bytes());
        bytes.extend(1u16.to_le_bytes()); // PCM
        bytes.extend(2u16.to_le_bytes()); // stereo
        bytes.extend(RATE.to_le_bytes());
        bytes.extend((4 * RATE).to_le_bytes());
        bytes.extend(4u16.to_le_bytes());
        bytes.extend(16u16.to_le_bytes());
        bytes.extend(b"data");
        bytes.extend(data_size.to_le_bytes());
        for (i, frame) in self.0.iter().enumerate() {
            // Quiet edges for loop boundaries and truncated tails.
            let edge = i.min(self.0.len() - 1 - i).min(200) as f32 / 200.;
            for channel in frame {
                let value = (channel.clamp(-1., 1.) * edge * 32767.) as i16;
                bytes.extend(value.to_le_bytes());
            }
        }
        bytes
    }

    async fn load(self) -> Sound {
        load_sound_from_bytes(&self.wav())
            .await
            .expect("generated PCM audio")
    }
}

include!(concat!(env!("OUT_DIR"), "/sfx.rs"));

fn decode(data: &[u8]) -> Option<Clip> {
    let mut r = audrey::Reader::new(std::io::Cursor::new(data)).ok()?;
    let desc = r.description();
    let channels = desc.channel_count() as usize;
    if desc.sample_rate() != RATE || !(1..=2).contains(&channels) {
        return None;
    }
    let mut samples = r.samples::<f32>();
    let mut frames = Vec::new();
    while let Some(sample) = samples.next() {
        let l = sample.ok()?;
        let r = if channels == 1 {
            l
        } else {
            samples.next()?.ok()?
        };
        if !l.is_finite() || !r.is_finite() || frames.len() >= RATE as usize * 30 {
            return None;
        }
        frames.push([l, r]);
    }
    (frames.len() > 1).then_some(Clip(frames))
}

fn recorded(key: &str) -> Option<Clip> {
    BANK.iter()
        .find(|(k, _)| *k == key)
        .and_then(|(_, data)| decode(data))
}

impl Clip {
    fn pitched(&self, rate: f32) -> Self {
        let n = ((self.0.len() - 1) as f32 / rate) as usize;
        Self(
            (0..n)
                .map(|i| {
                    let t = i as f32 * rate;
                    let k = t as usize;
                    std::array::from_fn(|c| {
                        self.0[k][c] + (self.0[k + 1][c] - self.0[k][c]) * t.fract()
                    })
                })
                .collect(),
        )
    }
}

fn piano() -> Clip {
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

fn rain() -> Clip {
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

fn projector() -> Clip {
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

fn pressure() -> Clip {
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

fn chase() -> Clip {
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

fn foley(key: &str, len: f32) -> Clip {
    let mut c = Clip::new(len);
    match key {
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
fn syllable(actor: usize, emotion: usize, vowel: usize, variant: usize) -> Clip {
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
const STEPS: [&str; 6] = [
    "left",
    "right",
    "boot_left",
    "boot_right",
    "carpet_left",
    "carpet_right",
];
const EFFECTS: &[(&str, f32)] = &[
    ("boot_left", 0.72),
    ("boot_right", 0.72),
    ("left", 0.33),
    ("right", 0.33),
    ("click", 0.11),
    ("door", 1.06),
    ("locker_open", 1.06),
    ("locker_close", 1.06),
    ("carpet_left", 0.33),
    ("carpet_right", 0.33),
    ("paper", 0.41),
    ("knock", 1.55),
    ("heartbeat", 0.58),
    ("shock", 2.3),
    ("light", 0.17),
    ("photo", 1.05),
    ("projector", 0.81),
    ("rewire", 0.92),
    ("phone", 1.05),
    ("radio", 1.2),
    ("breath", 1.54),
    ("metal", 1.96),
    ("rustle", 1.02),
    ("fold_left", 1.95),
    ("fold_right", 1.95),
    ("punch", 0.63),
    ("behind", 1.61),
    ("cut", 1.68),
    ("drag_left", 2.72),
    ("drag_right", 2.72),
    ("hush", 0.76),
    ("answer", 2.79),
    ("crack", 0.55),
    ("rasp", 1.4),
];

const INCIDENTS: [&str; 3] = ["rustle", "drag_left", "drag_right"];

fn mix(zone: u8, distance: f32) -> [f32; 5] {
    // Piano, rain, motor, drone, heartbeat. In the booth we're always safe.
    let near = (1. - distance / 13.).clamp(0., 1.);
    match zone {
        0 => [0.88, 0.72, 0.29, 0.11, 0.],
        1 => [1., 0.94, 0.074, 0., 0.],
        // No proximity meter before the player has been spotted.
        2 => [0., 0.10, 0.19, 0.46, 0.],
        3 => [0., 0.055, 0.036, 0.67, 0.],
        _ => [0., 0., 0.07, 0.68, 0.44 + near * 0.25],
    }
}

fn ambience_gain(zone: u8, tension: f32) -> f32 {
    if zone < 2 {
        1.
    } else {
        (1. - tension).powi(2)
    }
}

pub struct Audio {
    beds: [Sound; 5],
    gains: [f32; 5],
    effects: Vec<Vec<Sound>>,
    last_step: [usize; STEPS.len()],
    voices: Vec<Sound>,
    effects_gain: f32,
    voice_gain: f32,
    tension: f32,
    zone: u8,
    incident_in: f32,
    incident: usize,
    rng: Noise,
    left: bool,
    step_in: f32,
    voice_in: f32,
    variant: usize,
}

impl Audio {
    pub async fn new() -> Self {
        let beds = [
            piano().load().await,
            recorded("rain").unwrap_or_else(rain).load().await,
            recorded("projector_loop")
                .unwrap_or_else(projector)
                .load()
                .await,
            pressure().load().await,
            recorded("chase").unwrap_or_else(chase).load().await,
        ];
        let mut effects = Vec::with_capacity(EFFECTS.len());
        for &(key, len) in EFFECTS {
            let clip = recorded(key).unwrap_or_else(|| foley(key, len));
            let mut variants = Vec::new();
            if STEPS.contains(&key) {
                for (n, rate) in [(2, 0.953), (3, 1.047)] {
                    let source = recorded(&format!("{key}_{n}"));
                    variants.push(source.as_ref().unwrap_or(&clip).pitched(rate).load().await);
                }
            }
            variants.insert(0, clip.load().await);
            effects.push(variants);
        }
        let mut voices = Vec::with_capacity(54);
        for actor in 0..3 {
            for emotion in 0..3 {
                for vowel in 0..3 {
                    for variant in 0..2 {
                        voices.push(syllable(actor, emotion, vowel, variant).load().await);
                    }
                }
            }
        }
        Self {
            beds,
            gains: [0.; 5],
            effects,
            last_step: [0; STEPS.len()],
            voices,
            effects_gain: 0.,
            voice_gain: 0.,
            tension: 0.,
            zone: 0,
            incident_in: 5.,
            incident: 0,
            rng: Noise(0x15c336),
            left: true,
            step_in: 0.,
            voice_in: 0.,
            variant: 0,
        }
    }

    /// Call before tick. At full tension, keep only dialogue and live foley.
    pub fn tension(&mut self, value: f32) {
        self.tension = value.clamp(0., 1.);
    }

    /// Zone 0 title, 1 safe room, 2 auditorium, 3 dark wing, 4 pursuit.
    /// Faders are master, score, effects and voices.
    pub fn tick(&mut self, zone: u8, volumes: [f32; 4], distance: f32, dt: f32) {
        let [master, music, effects, voices] = volumes.map(|v| v.clamp(0., 1.));
        let dt = dt.clamp(0., 0.2);
        self.step_in -= dt;
        self.voice_in -= dt;
        if zone != self.zone {
            self.zone = zone;
            self.incident_in = 23. + self.rng.next() * 6.;
            if zone < 2 {
                for name in INCIDENTS.into_iter().chain([
                    "boot_left",
                    "boot_right",
                    "fold_left",
                    "fold_right",
                    "punch",
                    "behind",
                    "cut",
                    "hush",
                    "answer",
                    "heartbeat",
                    "breath",
                    "shock",
                    "metal",
                    "knock",
                ]) {
                    for sound in self.sounds(name) {
                        stop_sound(sound);
                    }
                }
            }
        }
        if self.effects_gain != master * effects {
            self.effects_gain = master * effects;
            for sound in self.effects.iter().flatten() {
                set_sound_volume(sound, self.effects_gain);
            }
        }
        if self.voice_gain != master * voices {
            self.voice_gain = master * voices;
            for voice in &self.voices {
                set_sound_volume(voice, self.voice_gain);
            }
        }

        for (i, level) in mix(zone, distance).into_iter().enumerate() {
            let fader = if i == 0 || i == 3 {
                music * master
            } else {
                self.effects_gain
            };
            let target = fader * level * ambience_gain(zone, self.tension);
            let old = self.gains[i];
            if target == old {
                continue;
            }
            let speed = if self.tension > 0. && target < old {
                16.
            } else if i == 4 || (i == 3 && zone < 2) {
                10.
            } else {
                2.65
            };
            let next = if fader == 0. || (old - target).abs() < 0.001 {
                target
            } else {
                old + (target - old) * (1. - (-speed * dt).exp())
            };
            let track = &self.beds[i];
            if next == 0. {
                stop_sound(track);
            } else if old == 0. {
                play_sound(
                    track,
                    PlaySoundParams {
                        looped: true,
                        volume: next,
                    },
                );
            } else {
                set_sound_volume(track, next);
            }
            self.gains[i] = next;
        }

        if zone == 3 && self.tension < 0.1 {
            self.incident_in -= dt;
            if self.incident_in <= 0. {
                // Never play the same noise twice in a row.
                let offset = if self.rng.next() < 0. { 1 } else { 2 };
                self.incident = (self.incident + offset) % INCIDENTS.len();
                self.fx(INCIDENTS[self.incident]);
                self.incident_in = 35. + self.rng.next() * 12.;
            }
        }
    }

    fn sounds(&self, key: &str) -> &[Sound] {
        EFFECTS
            .iter()
            .position(|(name, _)| *name == key)
            .map_or(&[], |i| self.effects[i].as_slice())
    }
    fn effect(&mut self, key: &str) -> Option<&Sound> {
        let Some(index) = STEPS.iter().position(|k| *k == key) else {
            return self.sounds(key).first();
        };
        let variant = (self.last_step[index] + 1 + usize::from(self.rng.next() > 0.)) % 3;
        self.last_step[index] = variant;
        self.sounds(key).get(variant)
    }
    pub fn footfall(&mut self, right: bool, gain: f32) {
        let volume = self.effects_gain * gain * (0.76 + 0.08 * self.rng.next());
        if gain > 0. && self.effects_gain > 0. {
            if let Some(sound) = self.effect(if right { "boot_right" } else { "boot_left" }) {
                play_sound(
                    sound,
                    PlaySoundParams {
                        looped: false,
                        volume,
                    },
                );
            }
        }
    }
    /// Cut every sound at once. Used for the silence after the usher's grab.
    pub fn hush_all(&mut self) {
        for track in &self.beds {
            stop_sound(track)
        }
        self.gains = [0.; 5];
        for sound in self.effects.iter().flatten() {
            stop_sound(sound)
        }
        for voice in &self.voices {
            stop_sound(voice)
        }
    }
    pub fn fx(&mut self, key: &str) {
        if self.effects_gain <= 0. || (key == "heartbeat" && self.zone != 4) {
            return;
        }
        let name = match key {
            "step" | "carpet_step" => {
                if self.step_in > 0. {
                    return;
                }
                self.step_in = 0.135;
                self.left = !self.left;
                match (key, self.left) {
                    ("carpet_step", true) => "carpet_left",
                    ("carpet_step", false) => "carpet_right",
                    (_, true) => "left",
                    (_, false) => "right",
                }
            }
            "ticket" => "paper",
            "choice" => "click",
            "start" => "projector",
            _ => key,
        };
        let volume = self.effects_gain
            * if matches!(key, "step" | "carpet_step") {
                0.54 + 0.08 * self.rng.next()
            } else {
                1.
            };
        if let Some(sound) = self.effect(name) {
            play_sound(
                sound,
                PlaySoundParams {
                    looped: false,
                    volume,
                },
            );
        }
    }

    pub fn blip(&mut self, who: &str, glyph: char, emotion: u8) {
        if self.voice_gain <= 0. || self.voice_in > 0. || !glyph.is_alphabetic() {
            return;
        }
        let actor = match who {
            "Алиса" => 1,
            "Максим" => 0,
            _ => 2,
        };
        let vowel = match glyph.to_lowercase().next() {
            Some('и' | 'я' | 'е' | 'э' | 'ы') => 1,
            Some('о' | 'у' | 'ю' | 'ё') => 2,
            _ => 0,
        };
        let emotion = usize::from(emotion.min(2));
        self.variant ^= 1;
        let i = ((actor * 3 + emotion) * 3 + vowel) * 2 + self.variant;
        self.voice_in = if actor == 2 {
            0.103
        } else {
            [0.065, 0.076, 0.053][emotion]
        };
        play_sound(
            &self.voices[i],
            PlaySoundParams {
                looped: false,
                volume: self.voice_gain,
            },
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn booth_is_safe_even_when_pursuer_is_nearby() {
        let [piano, rain, _, drone, heartbeat] = mix(1, 0.);
        assert!(piano > 0. && rain > 0.);
        assert_eq!([drone, heartbeat], [0., 0.]);
        assert!(mix(4, 2.)[4] > mix(4, 12.)[4]);
    }

    #[test]
    fn threat_is_not_a_proximity_radar_before_pursuit() {
        assert_eq!(ambience_gain(1, 1.), 1.);
        for zone in [2, 3] {
            assert_eq!(mix(zone, 0.), mix(zone, 99.));
            assert_eq!(ambience_gain(zone, 1.), 0.);
            assert!(ambience_gain(zone, 0.75) < 0.07);
        }
    }

    #[test]
    fn lateral_foley_points_towards_its_source() {
        for key in ["fold_left", "fold_right", "drag_left", "drag_right"] {
            let (_, seconds) = EFFECTS.iter().find(|(k, _)| *k == key).unwrap();
            let c = foley(key, *seconds);
            let energy = |i: usize| c.0.iter().map(|s| s[i].powi(2)).sum::<f32>();
            let ear = usize::from(key.ends_with("right"));
            assert!(energy(ear) > 1.65 * energy(1 - ear), "{key}");
        }
    }

    #[test]
    fn microphone_answer_delayed_by_a_quiet_gap() {
        let c = recorded("answer").unwrap_or_else(|| foley("answer", 2.79));
        let energy = |from: f32, to: f32| {
            c.0[(from * SR) as usize..(to * SR) as usize]
                .iter()
                .flatten()
                .map(|s| s.powi(2))
                .sum::<f32>()
        };
        let gap = energy(0.70, 0.88);
        assert!(energy(0., 0.18) > 100. * gap);
        assert!(energy(0.95, 1.13) > 100. * gap);
    }

    #[test]
    fn samples_are_stereo_pcm_with_quiet_boundaries() {
        for &(name, seconds) in EFFECTS {
            let clip = foley(name, seconds);
            let bytes = clip.wav();
            assert_eq!(&bytes[0..4], b"RIFF");
            assert_eq!(&bytes[8..12], b"WAVE");
            assert_eq!(&bytes[22..24], &2u16.to_le_bytes());
            assert_eq!(&bytes[24..28], &RATE.to_le_bytes());
            assert_eq!(bytes.len(), 44 + 4 * clip.0.len());
            assert_eq!(&bytes[44..48], &[0; 4]);
            assert_eq!(&bytes[bytes.len() - 4..], &[0; 4]);
            let peak = clip.0.iter().flatten().fold(0_f32, |a, b| a.max(b.abs()));
            assert!((0.01..1.).contains(&peak), "{name}: {peak}");
        }
    }
}

#[test]
fn independent_step_banks() {
    for key in ["left", "right", "boot_left", "boot_right"] {
        let c = foley(key, if key.starts_with("boot") { 0.72 } else { 0.33 });
        let copy = decode(&c.wav()).unwrap();
        assert_eq!(copy.0.len(), c.0.len());
        assert!(copy.pitched(0.953).0.len() > copy.pitched(1.047).0.len());
        let rms = (copy.0.iter().flatten().map(|v| v * v).sum::<f32>() / (copy.0.len() * 2) as f32)
            .sqrt();
        println!("{key} RMS {rms:.5}");
        assert!(rms > 0.001 && rms < 0.2);
    }
    assert!(decode(b"bad").is_none());
}

#[test]
fn embedded_recordings_decode_and_preserve_direction() {
    for &(key, bytes) in BANK {
        let clip = decode(bytes).unwrap_or_else(|| panic!("failed to decode {key}"));
        let peak = clip.0.iter().flatten().fold(0_f32, |a, b| a.max(b.abs()));
        assert!((0.01..1.).contains(&peak), "{key}: {peak}");
        let energy = |i: usize| clip.0.iter().map(|f| f[i] * f[i]).sum::<f32>();
        if key.starts_with("boot_") || key.starts_with("drag_") || key.starts_with("fold_") {
            let side = usize::from(key.contains("right"));
            assert!(energy(side) > 2. * energy(1 - side), "{key}");
        }
    }
}
