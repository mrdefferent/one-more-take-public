use super::*;

pub const RELOAD: f32 = 0.92;
const PLACES: [Vec2; 2] = [vec2(40., -7.), vec2(49., -18.)];
#[derive(Default)]
pub struct Encounters {
    pub cans: Option<[flight::Can; 4]>,
    pub lure: Option<Vec2>,
    pub trigger: flight::Trigger,
    pub shot: Option<Shot>,
    pub double: bool,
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
impl Encounters {
    fn impact(&mut self, r: &mut Run, shot: Shot, enemy: Vec2, blocks: &[Block]) -> &'static str {
        let aim = |p: Vec2, top: f32| {
            let y = shot.pos.y;
            let d = p.distance(shot.pos.xz()).hypot(y - y.clamp(0.08, top));
            d <= if shot.heavy { 2.25 } else { 0.49 } && clear(shot.pos.xz(), p, blocks)
        };
        let mut hit = false;
        for (i, p) in self.visitors.iter_mut().enumerate() {
            if p.is_some_and(|v| aim(v, if i == 1 { 1.54 } else { 2.22 })) {
                *p = None;
                r.exposed |= 1 << i;
                hit = true;
            }
        }
        if r.haunt() && !r.usher_gone && aim(enemy, 2.22) {
            r.usher_hits = r.usher_hits.saturating_add(if shot.heavy { 3 } else { 1 });
            self.stun = 1.7;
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
            e.trigger = Default::default();
            e.shot = None;
            e.double = false;
            e.visitors = [None; 2];
            e.exposure = [0.; 2];
            return;
        }
        for can in e.cans.get_or_insert_with(flight::cans) {
            if can.tick(dt, blocks) {
                self.audio
                    .local("metal", 0.35 / (1. + can.pos.xz().distance(player) * 0.23));
            }
        }
        if is_key_pressed(KeyCode::Key1) {
            r.kit.heavy = false;
        }
        if is_key_pressed(KeyCode::Key2) {
            r.kit.heavy = true;
        }
        if self.tools.rapid {
            r.kit.rockets = 2;
            r.kit.loaded = true;
        }
        if r.charge <= 0. && is_key_pressed(KeyCode::R) && r.kit.reload() {
            r.charge = 1.5;
            self.audio.fx("cut");
        }
        if let Some(mut shot) = e.shot.take() {
            if shot.burst > 0. {
                shot.burst -= dt;
                if shot.burst > 0. {
                    e.shot = Some(shot);
                }
            } else {
                let targets = [
                    e.visitors[0],
                    e.visitors[1],
                    (r.haunt() && !r.usher_gone).then_some(enemy),
                ];
                if shot.advance(dt, blocks, targets) {
                    for can in e.cans.get_or_insert_with(flight::cans) {
                        can.kick(shot, blocks);
                    }
                    if let Some(Point(_, p, _)) = POINTS
                        .iter()
                        .find(|Point(id, p, _)| *id == Spot::Lure && p.distance(shot.pos) < 0.85)
                    {
                        e.lure = Some(p.xz());
                        self.audio.local("metal", 0.65);
                    }
                    let result = e.impact(r, shot, enemy, blocks);
                    if shot.heavy {
                        self.audio
                            .local("boom", 1. / (1. + 0.06 * player.distance(shot.pos.xz())));
                    }
                    if !result.is_empty() {
                        self.toast = (result, 1.2);
                    }
                    if r.usher_gone {
                        self.chase = false;
                    }
                }
                e.shot = Some(shot);
            }
        }
        let ready = r.charge <= 0. && e.shot.is_none_or(|s| s.burst > 0.);
        let launch = if !ready || r.kit.heavy {
            e.trigger = Default::default();
            ready && fire
        } else {
            e.trigger
                .tick(dt, fire, is_mouse_button_down(MouseButton::Left))
        };
        if launch {
            if r.kit.heavy && (!r.kit.loaded || r.kit.rockets == 0) {
                self.toast = (
                    if r.kit.rockets == 0 {
                        "Нет зарядов. 1 — Пупуе"
                    } else {
                        "R — перезарядить"
                    },
                    1.,
                );
                return;
            }
            e.shot = Some(Shot::launch(eye, dir, r.kit.heavy, e.trigger.pull));
            e.trigger = Default::default();
            e.flash = 0.16;
            if r.kit.heavy {
                r.kit.rockets -= 1;
                r.kit.loaded = false;
                r.charge = 0.62;
                self.audio.fx("crack");
            } else {
                r.charge = RELOAD;
                self.audio.fx("pupue");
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
        let twin = vec2(40., -7.);
        if !r.kit.double_seen && r.exposed & 1 != 0 && !self.chase && clear(player, twin, blocks) {
            let dist = player.distance(twin);
            if (3.8..7.).contains(&dist) && dir.xz().dot((twin - player).normalize_or_zero()) > 0.82
            {
                e.double = true;
            } else if e.double {
                r.kit.double_seen = true;
                e.double = false;
                self.audio.local(
                    if (twin - player).dot(dir.xz().perp()) > 0. {
                        "drag_right"
                    } else {
                        "drag_left"
                    },
                    0.62,
                );
                e.cooldown = 6.;
            }
        } else {
            e.double = false;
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
                self.toast = ("ЛКМ   /   Огонь", 2.2);
                e.visitors[i] = Some(p);
            }
            e.exposure[i] += dt;
            let visible = dir
                .xz()
                .normalize_or_zero()
                .dot((p - player).normalize_or_zero())
                > 0.76;
            let speed = match i {
                0 if visible => 0.,
                0 => 2.34,
                _ if (e.exposure[i] % 2.4) < 0.68 => 3.1,
                _ => 0.39,
            };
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
                r.kit.hp = r.kit.hp.saturating_sub(35);
                if r.kit.hp == 0 {
                    self.page = Page::Dead;
                    self.audio.fx("shock");
                    return;
                }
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
    fn flight_damage_only_triggers_at_impact() {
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
        let enemy = vec2(40., -4.);
        for _ in 0..4 {
            assert!(!r.usher_gone);
            let mut shot = Shot::launch(vec3(40., 1.6, 0.), Vec3::NEG_Z, false, 1.);
            let targets = [e.visitors[0], e.visitors[1], Some(enemy)];
            assert!(!shot.advance(0.01, &[], targets));
            assert!(shot.advance(0.6, &[], targets));
            e.impact(&mut r, shot, enemy, &[]);
        }
        let copy: Run = serde_json::from_slice(&serde_json::to_vec(&r).unwrap()).unwrap();
        assert!(copy.usher_gone);
        assert_eq!(copy.exposed, 1);
    }
    #[test]
    fn blasts_respect_walls() {
        let mut r = Run {
            x: 40.,
            z: 0.,
            stage: Stage::Tape,
            ..Run::default()
        };
        let mut e = Encounters::default();
        let mut shot = Shot::launch(vec3(40., 1.6, 0.), Vec3::NEG_Z, true, 1.);
        let wall = Block {
            min: vec2(39., -2.1),
            max: vec2(41., -2.),
        };
        let enemy = vec2(40., -3.);
        assert!(shot.advance(0.3, &[wall], [None; 3]));
        e.impact(&mut r, shot, enemy, &[wall]);
        assert!(!r.usher_gone);
        e.impact(&mut r, shot, enemy, &[]);
        assert!(r.usher_gone);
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
