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

mod synth;
use synth::*;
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
            assert_eq!(clip.0.len(), (SR * seconds).round() as usize, "{name}");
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
