use super::*;

// Shared firing parameters, independent of the equipped item's sprite.
struct Weapon {
    range: f32,
    cone_cos: f32,
    recharge: f32,
    stun: f32,
    damage: u8,
    sound: &'static str,
}
const FLASH: Weapon = Weapon {
    range: 6.,
    cone_cos: 0.85,
    recharge: 2.6,
    stun: 1.7,
    damage: 1,
    sound: "photo",
};
pub const RELOAD: f32 = FLASH.recharge;
const PLACES: [Vec2; 2] = [vec2(40., -7.), vec2(49., -18.)];
#[derive(Default)]
pub struct Encounters {
    pub visitors: [Option<Vec2>; 2],
    pub flash: f32,
    pub jolt: f32,
    pub stun: f32,
    pub grace: f32,
    exposure: [f32; 2],
    cooldown: f32,
}

fn clear(a: Vec2, b: Vec2, blocks: &[Block]) -> bool {
    !blocks.iter().any(|wall| wall.cuts(a, b))
}
fn in_beam(eye: Vec3, dir: Vec3, pos: Vec2, blocks: &[Block]) -> bool {
    let delta = vec3(pos.x, 1.44, pos.y) - eye;
    delta.length() <= FLASH.range
        && dir.dot(delta.normalize_or_zero()) > FLASH.cone_cos
        && clear(eye.xz(), pos, blocks)
}
impl Encounters {
    fn shoot(
        &mut self,
        r: &mut Run,
        eye: Vec3,
        dir: Vec3,
        enemy: Vec2,
        blocks: &[Block],
    ) -> &'static str {
        r.charge = RELOAD;
        self.flash = 0.16;
        let mut hit = false;
        for (i, p) in self.visitors.iter_mut().enumerate() {
            if p.is_some_and(|pos| in_beam(eye, dir, pos, blocks)) {
                *p = None;
                r.exposed |= 1 << i;
                hit = true;
            }
        }
        if r.haunt() && !r.usher_gone && in_beam(eye, dir, enemy, blocks) {
            r.usher_hits = r.usher_hits.saturating_add(FLASH.damage);
            self.stun = FLASH.stun;
            if r.usher_hits >= 3 {
                r.usher_gone = true;
                return "Плёнка осыпалась.";
            }
            return "Он застыл. Отойди.";
        }
        if hit {
            "Негатив сгорел."
        } else {
            ""
        }
    }
}
impl Game {
    pub(super) fn encounter_tick(&mut self, dt: f32, blocks: &[Block], fire: bool) {
        let player = self.run.pos();
        let eye = self.eye();
        let dir = view::direction(self.run.yaw, self.run.pitch);
        let enemy = self.world.resource::<Threat>().pos;
        let e = &mut self.events;
        let r = &mut self.run;
        r.charge = (r.charge - dt).max(0.);
        e.flash = (e.flash - dt).max(0.);
        e.jolt = (e.jolt - dt).max(0.);
        e.stun = (e.stun - dt).max(0.);
        e.grace = (e.grace - dt).max(0.);
        e.cooldown = (e.cooldown - dt).max(0.);
        if r.zone() != 3 || self.nook.is_some() {
            e.visitors = [None; 2];
            e.exposure = [0.; 2];
            return;
        }
        if fire && r.charge <= 0. {
            let result = e.shoot(r, eye, dir, enemy, blocks);
            self.audio.fx(FLASH.sound);
            if !result.is_empty() {
                self.audio.fx("cut");
                self.toast = (result, 1.2);
            }
            if r.usher_gone {
                self.chase = false;
            }
            return;
        }
        // A single unlucky contact sheet can jump off the notice board.
        let at_print = |z| {
            player.y > z
                && player.distance(vec2(52., z)) < 2.1
                && dir.dot((vec3(52., 1.7, z) - eye).normalize_or_zero()) > 0.76
        };
        if !r.startled
            && !self.chase
            && e.cooldown <= 0.
            && e.grace <= 0.
            && (at_print(-4.7) || at_print(-15.47))
        {
            r.startled = true;
            if macroquad::rand::gen_range(0, 3) != 0 {
                e.jolt = 0.48;
                e.cooldown = 8.;
                self.audio.fx("punch");
            }
        }
        if self.tools.freeze || e.grace > 0. || r.stage < Stage::Board || r.stage > Stage::Escape {
            return;
        }
        for (i, anchor) in PLACES.into_iter().enumerate() {
            if r.exposed & (1 << i) != 0 {
                continue;
            }
            let p = e.visitors[i].unwrap_or(anchor);
            let distance = p.distance(player);
            if distance > 9. || !clear(player, p, blocks) {
                e.visitors[i] = None;
                e.exposure[i] = 0.;
                continue;
            }
            if e.visitors[i].is_none() {
                if self.chase
                    || e.cooldown > 0.
                    || !(2.25..=6.7).contains(&distance)
                    || self.cue.is_some()
                {
                    continue;
                }
                e.cooldown = 7.;
                let right = (p - player).dot(dir.xz().perp()) > 0.;
                self.audio.local(
                    if right { "drag_right" } else { "drag_left" },
                    1. - distance / 12.,
                );
                self.toast = ("ЛКМ   /   Засветить силуэт", 2.2);
                e.visitors[i] = Some(p);
            }
            e.exposure[i] += dt;
            let visible = dir
                .xz()
                .normalize_or_zero()
                .dot((p - player).normalize_or_zero())
                > 0.76;
            let speed = if visible { 0.71 } else { 1.52 };
            if e.exposure[i] > 1.35 {
                let next = p + (player - p).normalize_or_zero() * dt * speed;
                if !blocks.iter().any(|b| b.hit(next, 0.12)) {
                    e.visitors[i] = Some(next);
                }
            }
            if !self.tools.god && distance < 0.92 && e.exposure[i] > 1.35 {
                // A print burns out on touch, discharging the flash and drawing the usher.
                e.visitors[i] = None;
                r.exposed |= 1 << i;
                r.charge = RELOAD;
                e.jolt = 0.48;
                self.audio.fx("rasp");
                self.scare = 1.6;
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn beam_respects_range_direction_and_walls() {
        let pos = vec2(0., -3.);
        let eye = vec3(0., 1.6, 0.);
        let wall = Block {
            min: vec2(-1., -2.),
            max: vec2(1., -1.),
        };
        assert!(in_beam(eye, Vec3::NEG_Z, pos, &[]));
        assert!(!in_beam(eye, Vec3::Z, pos, &[]));
        assert!(!in_beam(eye, Vec3::NEG_Z, pos, &[wall]));
        assert!(!in_beam(eye, Vec3::NEG_Z, pos * 3., &[]));
    }
    #[test]
    fn flash_burns_prints_and_third_hit_survives_save() {
        let mut r = Run {
            x: 40.,
            z: 0.,
            stage: Stage::Tape,
            ..Run::default()
        };
        let mut e = Encounters {
            visitors: [Some(vec2(40., -2.)), Some(vec2(40., 3.))],
            ..Default::default()
        };
        for _ in 0..3 {
            assert!(!r.usher_gone);
            e.shoot(&mut r, vec3(40., 1.6, 0.), Vec3::NEG_Z, vec2(40., -4.), &[]);
        }
        let copy: Run = serde_json::from_slice(&serde_json::to_vec(&r).unwrap()).unwrap();
        assert!(copy.usher_gone);
        assert_eq!(copy.exposed, 1);
        assert_eq!(copy.charge, RELOAD);
    }
    #[test]
    fn prints_start_in_open_space() {
        let mut b = scene::Builder::default();
        crate::backrooms::build(&mut b);
        for p in PLACES {
            assert!(!b.blocks.iter().any(|wall| wall.hit(p, 0.2)));
        }
    }
}
