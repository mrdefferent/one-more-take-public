// Transient flight state. Simulate in world space, independent of the player's next turn.
use super::*;
#[derive(Clone, Copy)]
pub struct Shot {
    pub pos: Vec3,
    pub velocity: Vec3,
    pub heavy: bool,
    pub burst: f32,
    source: Vec3,
    remaining: f32,
    origin: Vec3,
}
#[derive(Default, Clone, Copy)]
pub struct Trigger {
    pub pull: f32,
    active: bool,
    released: bool,
}
impl Trigger {
    pub fn tick(&mut self, dt: f32, press: bool, held: bool) -> bool {
        if press {
            self.active = true;
        }
        if !self.active {
            return false;
        }
        self.released |= !held;
        self.pull = (self.pull + dt / 0.48).min(1.);
        if self.released && self.pull >= 0.53 {
            self.active = false;
            return true;
        }
        false
    }
}
impl Shot {
    // Reconstruct the trailing arc, clipping it at the muzzle on the first frames.
    pub fn stream(&self, t: f32) -> Vec3 {
        let age = (self.pos - self.source).length() / self.velocity.length();
        let back = t * age.min(0.21);
        self.pos - self.velocity * back - Vec3::Y * (0.5 * 1.85 * back * back)
    }
    pub fn launch(eye: Vec3, dir: Vec3, heavy: bool, pull: f32) -> Self {
        let right = dir.cross(Vec3::Y).normalize_or_zero();
        let up = right.cross(dir);
        let pos = eye + dir * 0.45 + right * if heavy { 0.14 } else { 0.035 } - up * 0.113;
        let speed = if heavy { 19. } else { 8. + pull * 5. };
        let range = if heavy { 15. } else { 5. + pull * 4. };
        let velocity =
            (eye + dir * 4. - pos).normalize() * speed + up * if heavy { 0. } else { 0.45 };
        Self {
            pos,
            velocity,
            source: pos,
            remaining: range,
            heavy,
            burst: 0.,
            origin: eye,
        }
    }
    // Small swept steps prevent tunnelling at low frame rates. Return true once, at impact.
    pub fn advance(&mut self, dt: f32, blocks: &[Block], targets: [Option<Vec2>; 3]) -> bool {
        let n = (dt * self.velocity.length() / 0.07).ceil().max(1.) as usize;
        let step = dt / n as f32;
        if !self.heavy {
            self.velocity.y -= 1.85 * dt * 0.5;
        }
        for _ in 0..n {
            let q = self.pos + self.velocity * step;
            self.remaining -= self.pos.distance(q);
            let wall = blocks.iter().any(|b| b.cuts(self.origin.xz(), q.xz()));
            if wall && self.origin.distance_squared(self.pos) > 0. {
                self.pos = self.origin;
            } else if !wall {
                self.pos = q;
            }
            let hit = targets.iter().enumerate().any(|(i, p)| {
                p.is_some_and(|p| {
                    q.xz().distance(p) < 0.43
                        && q.y > 0.08
                        && q.y < if i == 1 { 1.54 } else { 2.22 }
                })
            });
            if wall || hit || self.remaining <= 0. || q.y < 0.05 || q.y > 3.45 {
                self.burst = 0.42;
                return true;
            }
            self.origin = self.pos;
        }
        if !self.heavy {
            self.velocity.y -= 1.85 * dt * 0.5;
        }
        false
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn spray_starts_at_muzzle_and_tracks_arc() {
        let mut shot = Shot::launch(Vec3::Y, -Vec3::Z, false, 1.);
        let muzzle = shot.pos;
        assert_eq!(shot.stream(1.), muzzle);
        assert!(!shot.advance(0.08, &[], [None; 3]));
        assert_eq!(shot.stream(0.), shot.pos);
        assert!(shot.stream(1.).distance(muzzle) < 0.001);
    }
    #[test]
    fn click_and_hold() {
        let mut tap = Trigger::default();
        assert!(!tap.tick(0.03, true, false));
        assert!(tap.tick(0.24, false, false));
        assert!(!tap.tick(0.3, false, false));
        let mut hold = Trigger::default();
        assert!(!hold.tick(1., true, true));
        assert_eq!(hold.pull, 1.);
        assert!(hold.tick(0.01, false, false));
    }
    #[test]
    fn wall_stops_fast_round() {
        let mut shot = Shot::launch(vec3(0., 1.6, 0.), Vec3::NEG_Z, true, 1.);
        let wall = Block {
            min: vec2(-2., -2.01),
            max: vec2(2., -2.),
        };
        assert!(shot.advance(0.4, &[wall], [None; 3]));
        assert!((-2.0..-1.91).contains(&shot.pos.z));
    }
}

// Loose film cans on the service floor. Their displacement is cosmetic and resets on load.
#[derive(Clone, Copy)]
pub struct Can {
    pub pos: Vec3,
    velocity: Vec3,
    pub roll: f32,
}
impl Can {
    pub fn new(x: f32, z: f32) -> Self {
        Self {
            pos: vec3(x, 0.048, z),
            velocity: Vec3::ZERO,
            roll: 0.,
        }
    }
    pub fn tick(&mut self, dt: f32, blocks: &[Block]) -> bool {
        if self.velocity == Vec3::ZERO {
            return false;
        }
        let mut noise = false;
        let n = (self.velocity.length() * dt / 0.06).ceil().max(1.) as usize;
        let h = dt / n as f32;
        for _ in 0..n {
            self.velocity.y -= 9.81 * h;
            for i in [0, 2] {
                let mut q = self.pos;
                q[i] += self.velocity[i] * h;
                if blocks.iter().any(|b| b.hit(q.xz(), 0.147)) {
                    self.velocity[i] *= -0.52;
                } else {
                    self.pos = q;
                }
            }
            self.pos.y += self.velocity.y * h;
            if self.pos.y <= 0.048 {
                self.pos.y = 0.048;
                noise |= self.velocity.y < -1.5;
                self.velocity.y = if self.velocity.y < -0.6 {
                    -0.32 * self.velocity.y
                } else {
                    0.
                };
                self.velocity *= (-3.8 * h).exp();
                if self.velocity.length() < 0.04 {
                    self.velocity = Vec3::ZERO;
                }
            }
            self.roll += self.velocity.xz().length() * h * 3.;
        }
        noise
    }
    pub fn kick(&mut self, shot: Shot, blocks: &[Block]) {
        let delta = self.pos - shot.pos;
        let reach = if shot.heavy { 2.55 } else { 0.84 };
        let impulse = (1. - delta.length() / reach).max(0.);
        if impulse > 0. && !blocks.iter().any(|b| b.cuts(self.pos.xz(), shot.pos.xz())) {
            let d = (delta.xz() + shot.velocity.xz() * 0.07).normalize_or_zero();
            self.velocity = vec3(d.x * 5., 3., d.y * 5.) * impulse;
        }
    }
}
pub fn cans() -> [Can; 4] {
    [
        Can::new(39.25, -3.7),
        Can::new(40.92, -9.2),
        Can::new(40.85, -9.56),
        Can::new(39.24, -17.4),
    ]
}
#[test]
fn cans_bounce_then_sleep() {
    let mut can = Can::new(0., -1.);
    let mut shot = Shot::launch(vec3(0., 1., 0.), Vec3::NEG_Z, true, 1.);
    shot.pos = can.pos;
    can.kick(shot, &[]);
    let mut bounced = false;
    for _ in 0..300 {
        bounced |= can.tick(0.016, &[]);
    }
    assert!(bounced && can.pos.z < -2.);
    assert_eq!(can.pos.y, 0.048);
    assert_eq!(can.velocity, Vec3::ZERO);
}
