//! Sight, sound and pursuit in the service wing. Only the last perceived point
//! is retained. Losing the player behind a wall really breaks contact.
use crate::scene::Block;
use bevy_ecs::prelude::*;
use macroquad::prelude::{vec2, Vec2};
use std::collections::VecDeque;

#[derive(Resource, Default)]
pub struct Sense {
    pub player: Vec2,
    pub dt: f32,
    pub active: bool,
    pub noise: f32,
    pub light: bool,
    pub hidden: bool,
    pub lure: Option<Vec2>,
    pub frenzy: bool,
}

#[derive(Resource, Default, Clone, Copy)]
pub struct Threat {
    pub pos: Vec2,
    pub yaw: f32,
    pub chase: bool,
    pub caught: bool,
}

const SPAWN: Vec2 = vec2(40., -28.);
const PATROL: [Vec2; 10] = [
    vec2(40., -7.),
    vec2(31., -2.),
    vec2(31., -18.),
    vec2(49., -18.),
    vec2(49., -2.),
    vec2(40., -7.),
    vec2(40., -28.),
    vec2(49., -23.),
    vec2(31., -23.),
    vec2(40., -14.),
];

const W: usize = 61;
const H: usize = 69;
const CELLS: usize = W * H;
const RADIUS: f32 = 0.31;
const ORIGIN: Vec2 = vec2(25., -32.);

// All edges are cardinal, spaced 0.5 m apart. Even a zero-width obstacle
// expanded by the body radius is wider than a step, so no edge can skip it.
#[derive(Resource)]
pub struct Navigation {
    solid: Vec<Block>,
    padded: Vec<Block>,
    walkable: Vec<bool>,
}

fn point(index: usize) -> Vec2 {
    ORIGIN + vec2((index % W) as f32, (index / W) as f32) * 0.5
}

impl Navigation {
    fn new(blocks: &[Block]) -> Self {
        let solid: Vec<_> = blocks.iter().copied().filter(|b| b.max.x >= 24.).collect();
        let r = Vec2::splat(RADIUS);
        let padded: Vec<_> = solid
            .iter()
            .map(|b| Block {
                min: b.min - r,
                max: b.max + r,
            })
            .collect();
        let walkable = (0..CELLS)
            .map(|i| {
                let p = point(i);
                !padded
                    .iter()
                    .any(|b| p.cmpge(b.min).all() && p.cmple(b.max).all())
            })
            .collect();
        Self {
            solid,
            padded,
            walkable,
        }
    }

    fn clear(&self, from: Vec2, to: Vec2) -> bool {
        !self.padded.iter().any(|b| b.cuts(from, to))
    }

    fn nearest(&self, p: Vec2, require_access: bool) -> Option<usize> {
        let origin = ((p - ORIGIN) * 2.).round().as_ivec2();
        let mut best = f32::INFINITY;
        let mut cell = None;
        for z in (origin.y - 4).max(0)..=(origin.y + 4).min(H as i32 - 1) {
            for x in (origin.x - 4).max(0)..=(origin.x + 4).min(W as i32 - 1) {
                let i = z as usize * W + x as usize;
                let dist = point(i).distance_squared(p);
                if self.walkable[i] && dist < best && (!require_access || self.clear(p, point(i))) {
                    cell = Some(i);
                    best = dist;
                }
            }
        }
        cell
    }

    /// Return a reversed route. Any shortcut taken later must also pass the
    /// swept body test, including shortcuts from positions between grid cells.
    fn route(&self, from: Vec2, to: Vec2) -> Vec<Vec2> {
        let Some(start) = self.nearest(from, true) else {
            return vec![];
        };
        let Some(goal) = self.nearest(to, false) else {
            return vec![];
        };
        let mut previous = vec![usize::MAX; CELLS];
        previous[start] = start;
        let mut open = VecDeque::from([start]);
        while let Some(i) = open.pop_front() {
            if i == goal {
                let mut path = vec![point(i)];
                let mut k = i;
                while k != start {
                    k = previous[k];
                    path.push(point(k));
                }
                return path;
            }
            let (x, z) = (i % W, i / W);
            for (available, j) in [
                (x > 0, i.wrapping_sub(1)),
                (x + 1 < W, i + 1),
                (z > 0, i.wrapping_sub(W)),
                (z + 1 < H, i + W),
            ] {
                if available && self.walkable[j] && previous[j] == usize::MAX {
                    previous[j] = i;
                    open.push_back(j);
                }
            }
        }
        vec![]
    }
}

#[derive(Component)]
pub struct Usher {
    patrol: usize,
    last: Vec2,
    memory: f32,
    distracted: f32,
    grace: f32,
    pause: f32,
    touch: f32,
    path: Vec<Vec2>,
    target: Vec2,
}

impl Default for Usher {
    fn default() -> Self {
        Self {
            patrol: 0,
            last: SPAWN,
            memory: 0.,
            distracted: 0.,
            grace: 5.,
            pause: 0.,
            touch: 0.,
            path: vec![],
            target: SPAWN,
        }
    }
}

impl Usher {
    fn advance(&mut self, nav: &Navigation, actor: &mut Threat, goal: Vec2, stride: f32) {
        let from = actor.pos;
        let next = if nav.clear(from, goal) {
            self.path.clear();
            goal
        } else {
            if self.path.is_empty() || self.target.distance_squared(goal) > 0.36 {
                self.path = nav.route(from, goal);
                self.target = goal;
            }
            while self.path.len() >= 2 && nav.clear(from, self.path[self.path.len() - 2]) {
                self.path.pop();
            }
            let Some(&next) = self.path.last() else {
                return;
            };
            if !nav.clear(from, next) {
                self.path.clear();
                return;
            }
            if from.distance(next) <= stride {
                self.path.pop();
            }
            next
        };
        let step = (next - from).clamp_length_max(stride);
        if step.length_squared() > 1e-9 {
            actor.pos += step;
            actor.yaw = step.x.atan2(step.y);
        }
    }
}

pub fn install(world: &mut World, blocks: &[Block]) {
    world.insert_resource(Navigation::new(blocks));
    world.init_resource::<Sense>();
    world.spawn(Usher::default());
    reset(world);
}

pub fn reset(world: &mut World) {
    for mut actor in world.query::<&mut Usher>().iter_mut(world) {
        *actor = Usher::default();
    }
    world.insert_resource(Threat {
        pos: SPAWN,
        ..Default::default()
    });
    world.resource_mut::<Sense>().lure = None;
}

/// Saves keep the player's exact location. Start on the other side of the
/// floor if the normal spawn would lie on top of the restored player or
/// between them and the tunnel exit.
pub fn reset_at(world: &mut World, player: Vec2) {
    reset(world);
    if player.distance(SPAWN) < 14.0 {
        world.resource_mut::<Threat>().pos = PATROL[1];
    }
}

pub fn update(
    mut input: ResMut<Sense>,
    nav: Res<Navigation>,
    mut out: ResMut<Threat>,
    mut actors: Query<&mut Usher>,
) {
    let Ok(mut state) = actors.single_mut() else {
        return;
    };
    let lure = input.lure.take();
    if !input.active || out.caught || input.dt <= 0. {
        return;
    }

    let dt = input.dt.min(0.1);
    let offset = input.player - out.pos;
    let dist = offset.length();
    let forward = vec2(out.yaw.sin(), out.yaw.cos());
    let facing = forward.dot(offset.normalize_or_zero()) > 0.38;
    let clear = !nav.solid.iter().any(|b| b.cuts(out.pos, input.player));
    let visible_range = if input.light {
        17.
    } else if input.frenzy {
        12.
    } else {
        9.
    };
    state.grace = (state.grace - dt).max(0.);
    state.memory = (state.memory - dt).max(0.);
    state.distracted = (state.distracted - dt).max(0.);
    let can_sense = !input.hidden && state.grace <= 0.;
    let sees = can_sense
        && clear
        && dist < visible_range
        && (facing || dist < 2.2 || input.light || out.chase);
    let hears = can_sense && dist < input.noise * if clear { 1. } else { 0.53 };

    // A clattering machine can divert a distant pursuer, never one already
    // within arm's reach. Silence after hiding leaves only the last sighting.
    if let Some(at) = lure {
        state.last = at;
        state.memory = 15.;
        state.distracted = 5.5;
        state.pause = 0.;
        out.chase = false;
    }
    if (state.distracted <= 0. || dist < 2.1) && (sees || hears) {
        state.last = input.player;
        state.memory = if sees { 5. } else { 3.75 };
        state.pause = 0.;
        state.distracted = 0.;
        out.chase |= sees;
    }
    if state.memory <= 0. {
        out.chase = false;
    }
    if sees && dist < 0.83 && out.chase {
        state.touch += dt;
        if state.touch >= 0.24 {
            out.caught = true;
        }
    } else {
        state.touch = 0.;
    }

    if state.pause > 0. {
        state.pause -= dt;
        out.yaw += dt * 1.75;
        return;
    }
    let investigating = state.memory > 0.;
    let goal = if investigating {
        state.last
    } else {
        PATROL[state.patrol]
    };
    let speed = if out.chase {
        3.15
    } else if investigating {
        2.22
    } else {
        1.52
    };
    let reached = out.pos.distance(goal) < if investigating { 1.0 } else { 0.45 };
    if reached && !(sees && out.chase) {
        if investigating {
            state.memory = 0.;
            state.pause = 1.45;
            state.distracted = 0.;
            out.chase = false;
            // Leave the hiding spot instead of camping the nearest locker.
            state.patrol = (state.patrol + 1) % PATROL.len();
        } else {
            state.patrol = (state.patrol + 1) % PATROL.len();
            state.pause = 0.55;
        }
        state.path.clear();
    } else {
        state.advance(
            &nav,
            &mut out,
            goal,
            (speed + if input.frenzy { 0.58 } else { 0. }) * dt,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT: f32 = 0.05;
    fn sim() -> (World, Schedule) {
        let mut b = crate::scene::Builder::default();
        crate::backrooms::build(&mut b);
        let mut world = World::new();
        install(&mut world, &b.blocks);
        world.insert_resource(Sense {
            active: true,
            dt: DT,
            player: vec2(40., 0.),
            ..Default::default()
        });
        let mut schedule = Schedule::default();
        schedule.add_systems(update);
        (world, schedule)
    }
    fn step(w: &mut World, s: &mut Schedule, n: usize) -> Threat {
        for _ in 0..n {
            let last = w.resource::<Threat>().pos;
            s.run(w);
            let current = w.resource::<Threat>().pos;
            assert!(
                w.resource::<Navigation>().clear(last, current),
                "wall collision {last:?} to {current:?}"
            );
        }
        *w.resource::<Threat>()
    }

    #[test]
    fn complete_patrol_without_crossing_walls() {
        let (mut w, mut s) = sim();
        w.resource_mut::<Sense>().hidden = true;
        for p in PATROL {
            let mut eta = 0;
            while step(&mut w, &mut s, 1).pos.distance(p) > 0.45 {
                eta += 1;
                assert!(
                    eta < 800,
                    "stuck at {:?} heading to {p:?}",
                    w.resource::<Threat>().pos
                );
            }
        }
    }
    #[test]
    fn all_wing_zones_reachable() {
        let (w, _) = sim();
        let nav = w.resource::<Navigation>();
        for p in [
            vec2(40., 0.),
            vec2(28., -1.),
            vec2(52., -3.),
            vec2(28., -14.),
            vec2(52., -14.),
            vec2(28., -24.),
            vec2(52., -24.),
            vec2(40., -31.),
            vec2(53., -30.),
            vec2(37.6, -12.),
            vec2(42.4, -23.),
        ] {
            let path = nav.route(SPAWN, p);
            assert!(
                path.first().is_some_and(|v| v.distance(p) <= 1.),
                "unreachable {p:?}"
            );
            assert!(path.windows(2).all(|e| nav.clear(e[0], e[1])));
        }
    }
    #[test]
    fn grace_capture_reset_and_inactive() {
        let (mut w, mut s) = sim();
        w.resource_mut::<Sense>().active = false;
        assert_eq!(step(&mut w, &mut s, 100).pos, SPAWN);
        w.resource_mut::<Sense>().active = true;
        w.resource_mut::<Sense>().player = vec2(40., -13.);
        assert!(!step(&mut w, &mut s, 97).chase);
        assert!(step(&mut w, &mut s, 8).chase);
        let caught = step(&mut w, &mut s, 65);
        assert!(caught.caught);
        reset(&mut w);
        let again = step(&mut w, &mut s, 97);
        assert!(!again.chase && !again.caught);
    }
    #[test]
    fn chase_then_hide_in_locker() {
        let (mut w, mut s) = sim();
        step(&mut w, &mut s, 110);
        let locker = vec2(35., 0.5);
        w.resource_mut::<Sense>().player = locker;
        w.resource_mut::<Threat>().pos = vec2(35., -3.);
        assert!(step(&mut w, &mut s, 5).chase);
        w.resource_mut::<Sense>().hidden = true;
        let after = step(&mut w, &mut s, 150);
        assert!(!after.caught && !after.chase);
        assert!(after.pos.distance(locker) > 2.);
    }
    #[test]
    fn sprint_can_escape_even_during_alarm() {
        let (mut w, mut s) = sim();
        step(&mut w, &mut s, 101);
        w.resource_mut::<Threat>().pos = vec2(40., -25.);
        let mut player = vec2(40., -22.);
        {
            let mut sense = w.resource_mut::<Sense>();
            sense.player = player;
            sense.frenzy = true;
            sense.noise = 15.;
        }
        assert!(step(&mut w, &mut s, 1).chase);
        for _ in 0..100 {
            player.y += 4.25 * DT;
            w.resource_mut::<Sense>().player = player;
            assert!(!step(&mut w, &mut s, 1).caught);
        }
        assert!(w.resource::<Threat>().pos.distance(player) > 4.);
    }
    #[test]
    fn turn_toward_lure_and_ignore_visible_runner() {
        let (mut w, mut s) = sim();
        step(&mut w, &mut s, 101);
        w.resource_mut::<Threat>().pos = vec2(40., -19.);
        w.resource_mut::<Sense>().player = vec2(40., -13.);
        assert!(step(&mut w, &mut s, 1).chase);
        let machine = vec2(42.4, -23.);
        w.resource_mut::<Sense>().lure = Some(machine);
        let diverted = step(&mut w, &mut s, 37);
        assert!(!diverted.chase);
        assert!(w.resource::<Sense>().lure.is_none());
        assert!(diverted.pos.distance(machine) < 3.0);
    }

    #[test]
    fn restored_tunnel_save_is_safe() {
        let (mut w, mut s) = sim();
        for p in [
            vec2(40., -31.),
            vec2(40., -26.),
            vec2(40., -20.),
            vec2(40., -12.),
            vec2(40., 0.),
        ] {
            reset_at(&mut w, p);
            let mut sense = w.resource_mut::<Sense>();
            sense.player = p;
            sense.frenzy = true;
            assert!(w.resource::<Threat>().pos.distance(p) >= 14.);
            let after = step(&mut w, &mut s, 90);
            assert!(!after.chase && !after.caught && p.distance(after.pos) > 4.);
        }
    }

    #[test]
    fn dark_quiet_player_behind_wall_only_detected_after_running() {
        let (mut w, mut s) = sim();
        step(&mut w, &mut s, 101);
        w.resource_mut::<Threat>().pos = vec2(40., -11.);
        w.resource_mut::<Sense>().player = vec2(35., -11.);
        w.resource_mut::<Sense>().noise = 0.3;
        w.resource_mut::<Sense>().light = true;
        assert!(!step(&mut w, &mut s, 2).chase);
        assert_eq!(w.query::<&Usher>().single(&w).unwrap().memory, 0.);
        w.resource_mut::<Sense>().noise = 15.;
        assert!(!step(&mut w, &mut s, 1).chase);
        assert!(w.query::<&Usher>().single(&w).unwrap().memory > 0.);
    }
}
