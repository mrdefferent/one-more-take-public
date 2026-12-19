//! The usher follows a patrol or an investigation. Only a visible target or an
//! audible noise can update his memory. Lost targets leave a short trail.
use crate::scene::Block;
use bevy_ecs::prelude::*;
use macroquad::prelude::{vec2, Vec2};
use std::collections::VecDeque;

#[derive(Resource, Default)]
pub struct Sense {
    pub player: Vec2,
    pub look: Vec2,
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

// Cross the long corridor between rooms instead of walking its length.
// This lets an attentive player see him slip between doorways before contact.
const SPAWN: Vec2 = vec2(49., -13.);
const PATROL: [Vec2; 10] = [
    vec2(31., -7.),
    vec2(31., -23.),
    vec2(49., -18.),
    vec2(49., -2.),
    vec2(31., -2.),
    vec2(31., -18.),
    vec2(49., -23.),
    vec2(49., -28.),
    vec2(31., -28.),
    vec2(49., -7.),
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

    fn sightline(&self, from: Vec2, to: Vec2) -> bool {
        !self.solid.iter().any(|s| s.cuts(from, to))
    }

    // Do not respawn in the player's view, including when a save is loaded at a junction.
    fn spawn(&self, player: Vec2, seed: usize) -> (Vec2, usize) {
        let choices = [
            (SPAWN, 0),
            (vec2(31., -13.), 9),
            (PATROL[1], 2),
            (PATROL[6], 5),
            (PATROL[3], 0),
            (PATROL[4], 9),
            (PATROL[7], 5),
            (PATROL[8], 2),
        ];
        let mut best = (SPAWN, 0);
        let mut score = 0.;
        for i in 0..choices.len() {
            let (p, target) = choices[(seed + i) % choices.len()];
            let dist = p.distance(player);
            let blocked = !self.sightline(p, player);
            if blocked && (14. ..=26.).contains(&dist) {
                return (p, target);
            }
            let safety = dist + if blocked && dist >= 14. { 40. } else { 0. };
            if safety > score {
                score = safety;
                best = (p, target)
            }
        }
        best
    }

    // Extrapolate the last observed motion up to one corner. The actual player
    // position is deliberately absent from these inputs.
    fn guess(&self, from: Vec2, direction: Vec2, turn: f32) -> Option<Vec2> {
        let side = direction.perp() * turn;
        for heading in [direction, side, -side] {
            for range in [4.5, 3., 2.] {
                let end = from + heading * range;
                if self.clear(from, end) {
                    return Some(end);
                }
            }
        }
        None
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
    seed: u32,
    first_sighting: f32,
    pursuit: f32,
    heading: Vec2,
    peek: bool,
    cooldown: [f32; 2],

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
            seed: 0x73aaf87,
            first_sighting: 0.,
            pursuit: 0.,
            heading: Vec2::ZERO,
            peek: false,
            cooldown: [0.; 2],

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
    fn draw(&mut self) -> u32 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 17;
        self.seed ^= self.seed << 5;
        self.seed
    }
    fn next_stop(&mut self, pos: Vec2) {
        // Alternating cross-aisle and side routes leave pauses in the patrol.
        let skip = match self.draw() % 8 {
            0 => 2,
            1 => 3,
            _ => 1,
        };
        self.patrol = (self.patrol + skip) % PATROL.len();
        if PATROL[self.patrol].distance(pos) < 4. {
            self.patrol = (self.patrol + 1) % PATROL.len()
        }
        self.pause = 0.56 + (self.draw() % 140) as f32 * 0.01;
        self.path.clear();
    }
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

/// The previous route and the exact saved position vary the entry point.
/// Reset only at a scene boundary or on load, never on lost line of sight.
pub fn reset_at(world: &mut World, player: Vec2) {
    let old_seed = world.query::<&Usher>().single(world).unwrap().seed;
    let seed = old_seed.wrapping_mul(1664525).wrapping_add(1013904223)
        ^ player.x.to_bits().rotate_left(13)
        ^ player.y.to_bits().rotate_left(19);
    let (spawn, goal) = world
        .resource::<Navigation>()
        .spawn(player, (seed % 8) as usize);
    reset(world);
    world.resource_mut::<Threat>().pos = spawn;
    for mut actor in world.query::<&mut Usher>().iter_mut(world) {
        actor.patrol = goal;
        actor.seed = seed.max(1);
        actor.pause = 1.6;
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
    let toward = offset.normalize_or_zero();
    let facing = forward.dot(toward) > 0.34;
    let clear = nav.sightline(out.pos, input.player);
    let lit = input.light && (dist < 3.4 || input.look.dot(-toward) > 0.87);
    let visible_range = if lit {
        18.
    } else if input.frenzy {
        12.
    } else {
        9.
    };
    state.grace = (state.grace - dt).max(0.);
    state.memory = (state.memory - dt).max(0.);
    state.distracted = (state.distracted - dt).max(0.);
    for left in &mut state.cooldown {
        *left = (*left - dt).max(0.)
    }
    let can_sense = !input.hidden && state.grace <= 0.;
    let sees =
        can_sense && clear && dist < visible_range && (facing || dist < 2.2 || lit || out.chase);
    let hears = can_sense && dist < input.noise * if clear { 1. } else { 0.47 };

    if let Some(at) = lure {
        let machine = usize::from(at.x > 40.);
        if state.cooldown[machine] <= 0. && dist >= 2.1 {
            state.cooldown[machine] = 10.;
            state.last = at;
            state.memory = 14.;
            state.distracted = 5.;
            state.pause = 0.;
            state.peek = false;
            state.first_sighting = 0.;
            state.heading = Vec2::ZERO;
            out.chase = false;
        }
    }
    let attentive = state.distracted <= 0. || dist < 2.1;
    if attentive && sees {
        let motion = input.player - state.last;
        if state.first_sighting > 0. && motion.length_squared() > 0.00001 {
            state.heading = motion.normalize_or_zero()
        } else if state.first_sighting == 0. {
            state.heading = toward
        }
        state.first_sighting += dt;
        state.last = input.player;
        state.peek = true;
        state.memory = 7.;
        state.distracted = 0.;
        state.pause = 0.;
        // A distant shape stops to listen. Calm players can duck out of sight.
        if !out.chase && !lit && dist > 6.4 && state.first_sighting < 0.68 {
            out.yaw = offset.x.atan2(offset.y);
            return;
        }
        out.chase = true;
    } else {
        state.first_sighting = 0.;
        if attentive && hears {
            if state.memory == 0. {
                state.pause = 0.35
            }
            // The position of a sound behind the wall is only approximate.
            state.last = if clear {
                input.player
            } else {
                input.player.round()
            };
            state.heading = toward;
            state.memory = state.memory.max(5.0);
            state.peek = true;
            state.distracted = 0.;
        }
    }
    if state.memory <= 0. {
        out.chase = false;
        state.peek = false
    }
    if sees && dist < 0.83 && out.chase {
        state.touch += dt;
        if state.touch >= 0.24 {
            out.caught = true;
        }
    } else {
        state.touch = 0.;
    }
    state.pursuit = if out.chase && sees {
        state.pursuit + dt
    } else {
        0.
    };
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
    // A sprint buys a gap. After a long straight run he can match that pace.
    // Breaking sight forces him to slow and search again.
    let speed = if out.chase {
        3.35 + 0.9 * ((state.pursuit - 2.) / 3.).clamp(0., 1.)
    } else if investigating {
        if state.peek {
            2.34
        } else {
            1.88
        }
    } else {
        1.54
    };
    let reached = out.pos.distance(goal) < if investigating { 1.0 } else { 0.45 };
    if reached && !(sees && out.chase) {
        out.chase = false;
        if investigating && state.peek {
            state.peek = false;
            let turn = if state.draw() % 2 == 0 { 1. } else { -1. };
            if let Some(p) = nav.guess(out.pos, state.heading, turn) {
                state.last = p;
                state.memory = 4.;
                state.pause = 0.75;
                state.path.clear();
                return;
            }
        }
        state.memory = 0.;
        state.distracted = 0.;
        state.next_stop(out.pos)
    } else {
        state.advance(
            &nav,
            &mut out,
            goal,
            (speed + if input.frenzy { 0.33 } else { 0. }) * dt,
        );
    }
}

#[cfg(test)]
mod tests;
