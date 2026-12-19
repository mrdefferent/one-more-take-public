use super::*;
// Cue offsets in seconds from the start of the capture animation.
const CRACK: f32 = 1.;
const RASP: f32 = 1.08;
const SILENCE: f32 = 2.55;
const END: f32 = 3.5;
impl Game {
    pub(super) fn grab_tick(&mut self, dt: f32) {
        let Some(mut g) = self.catch else { return };
        g.t += dt;
        if g.t >= CRACK && !g.cracked {
            g.cracked = true;
            self.audio.fx("crack")
        }
        if g.t >= RASP && !g.rasped {
            g.rasped = true;
            self.audio.fx("rasp")
        }
        if g.t >= SILENCE && !g.silent {
            g.silent = true;
            self.audio.hush_all()
        }
        if g.t >= END {
            self.catch = None;
            self.page = Page::Dead;
            return;
        }
        self.catch = Some(g)
    }
}
/// The capture: the camera whips round to the usher, his face lunges in, the jaw cracks,
/// the picture drops and goes black, then everything falls silent before the death screen.
/// Timeline (seconds): 0-0.28 turn, 0.28-1.0 lunge, 1.0 crack, 1.08 rasp, 1.0-2.0 fade,
/// 2.55 silence, 3.5 death screen.
#[derive(Clone, Copy)]
pub struct Grab {
    pub t: f32,
    eye: Vec3,
    dir: Vec3,
    face: Vec2,
    cracked: bool,
    rasped: bool,
    silent: bool,
}
impl Grab {
    pub fn new(eye: Vec3, dir: Vec3, face: Vec2) -> Self {
        Self {
            t: 0.,
            eye,
            dir,
            face,
            cracked: false,
            rasped: false,
            silent: false,
        }
    }
    fn turn(&self) -> f32 {
        let u = (self.t / 0.28).clamp(0., 1.);
        u * u * (3. - 2. * u)
    }
    /// 0 -> 1, slow start and a violent finish.
    fn lunge(&self) -> f32 {
        let u = ((self.t - 0.28) / 0.72).clamp(0., 1.);
        u * u * u
    }
    /// Screen blackness, 0 -> 1 between 1.0 s and 2.0 s.
    pub fn dark(&self) -> f32 {
        (self.t - 1.0).clamp(0., 1.)
    }
    /// How far the hands have closed in, 0 -> 1.
    pub fn hands(&self) -> f32 {
        ((self.t - 0.62) / 0.5).clamp(0., 1.)
    }
    /// Camera eye, view direction, and the usher's position and yaw.
    pub fn view(&self, reduced: bool) -> (Vec3, Vec3, Vec2, f32) {
        let delta = self.face - self.eye.xz();
        let toward = delta
            .try_normalize()
            .or_else(|| self.dir.xz().try_normalize())
            .unwrap_or(Vec2::NEG_Y);
        // The mask projects 0.53 m ahead of the root. Track the mask rather
        // than the feet, and keep the camera outside its front surface.
        let distance = 1.28 - 0.43 * self.lunge();
        let pos = self.eye.xz() + toward * distance;
        let off = self.eye.xz() - pos;
        let mut eye = self.eye;
        if !reduced {
            let k = 0.004 + 0.02 * self.lunge();
            eye += vec3(
                (self.t * 61.).sin(),
                (self.t * 53.).cos(),
                (self.t * 47.).sin(),
            ) * k;
        }
        // Once the jaw closes the grip drags the camera down.
        eye.y -= ((self.t - 1.0).max(0.) * 0.5).min(0.35);
        eye.y += (1.74 - self.eye.y) * self.turn();
        let center = pos - toward * 0.52 + vec2(toward.y, -toward.x) * 0.103;
        let to = (vec3(center.x, 1.84, center.y) - eye).normalize_or_zero();
        let dir = self.dir.lerp(to, self.turn()).try_normalize().unwrap_or(to);
        (eye, dir, pos, off.x.atan2(off.y))
    }
}
#[cfg(test)]
mod grab_tests {
    use super::*;

    #[test]
    fn grab_runs_forward_and_ends_close_to_the_camera() {
        let eye = vec3(10., 1.6, 3.);
        let mut g = Grab::new(eye, Vec3::Z, vec2(10., 8.));
        let mut last = 0.;
        for i in 0..400 {
            g.t = i as f32 * 0.01;
            assert!(g.lunge() >= last, "the lunge never backs off");
            last = g.lunge();
            let (e, d, pos, _) = g.view(false);
            assert!(e.is_finite() && d.is_finite() && pos.is_finite());
            assert!((d.length() - 1.).abs() < 1e-3);
        }
        g.t = 1.2;
        let (_, _, pos, yaw) = g.view(true);
        assert!((pos.distance(eye.xz()) - 0.85).abs() < 0.01);
        // He faces the camera (towards -z from his spot at z=3.85).
        assert!(yaw.cos() < -0.99);
        assert_eq!(Grab::new(eye, Vec3::Z, Vec2::ZERO).dark(), 0.);
        g.t = 2.1;
        assert_eq!(g.dark(), 1.);
    }
}
