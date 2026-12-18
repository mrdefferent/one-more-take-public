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
        let mut visits = [false; PATROL.len()];
        for _ in 0..40 {
            let target = w.query::<&Usher>().single(&w).unwrap().patrol;
            let p = PATROL[target];
            visits[target] = true;
            let mut eta = 0;
            while w.query::<&Usher>().single(&w).unwrap().patrol == target {
                step(&mut w, &mut s, 1);
                eta += 1;
                assert!(
                    eta < 800,
                    "stuck at {:?} heading to {p:?}",
                    w.resource::<Threat>().pos
                );
            }
            assert!(w.resource::<Threat>().pos.distance(p) < 0.45);
        }
        assert!(visits.into_iter().all(|b| b));
    }

    #[test]
    fn all_checkpoints_restart_outside_sight() {
        let (w, _) = sim();
        let nav = w.resource::<Navigation>();
        for cell in 0..CELLS {
            if !nav.walkable[cell] {
                continue;
            }
            let player = point(cell);
            let (spawn, _) = nav.spawn(player, cell);
            assert!(spawn.distance(player) >= 14., "too close at {player}");
            assert!(!nav.sightline(spawn, player), "in view at {player}");
            assert!(nav.clear(spawn, spawn), "invalid position {spawn}");
        }
    }
    fn place(w: &mut World, p: Vec2) {
        let mut actor = w.resource_mut::<Threat>();
        actor.pos = p;
        actor.yaw = 0.;
    }

    #[test]
    fn flashlight_requires_a_clear_beam_and_pointing() {
        let (mut w, mut s) = sim();
        step(&mut w, &mut s, 102);
        place(&mut w, vec2(40., -11.));
        {
            let mut sense = w.resource_mut::<Sense>();
            sense.player = vec2(40., -22.);
            sense.light = true;
            sense.look = -Vec2::Y;
        }
        assert!(!step(&mut w, &mut s, 4).chase);
        w.resource_mut::<Sense>().look = Vec2::Y;
        assert!(step(&mut w, &mut s, 1).chase);
    }
    #[test]
    fn silent_player_can_break_contact_during_distant_sighting() {
        let (mut w, mut s) = sim();
        step(&mut w, &mut s, 102);
        place(&mut w, vec2(40., -20.));
        w.resource_mut::<Sense>().player = vec2(40., -12.);
        let first = step(&mut w, &mut s, 9);
        assert!(!first.chase);
        assert_eq!(first.pos, vec2(40., -20.));
        w.resource_mut::<Sense>().player = vec2(35., -11.);
        let search = step(&mut w, &mut s, 30);
        assert!(!search.chase);
        assert_eq!(
            w.query::<&Usher>().single(&w).unwrap().last,
            vec2(40., -12.)
        );
        assert!(search.pos.y > first.pos.y);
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
        // The patrol walks west during grace. Face the player only once
        // sensing is live to test capture independently of its route.
        step(&mut w, &mut s, 4);
        place(&mut w, vec2(40., -18.));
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
        place(&mut w, vec2(35., -3.));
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
        place(&mut w, vec2(40., -25.));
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
        assert!(w.resource::<Threat>().pos.distance(player) > 3.);
    }
    #[test]
    fn turn_toward_lure_and_ignore_visible_runner() {
        let (mut w, mut s) = sim();
        step(&mut w, &mut s, 101);
        place(&mut w, vec2(40., -19.));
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
