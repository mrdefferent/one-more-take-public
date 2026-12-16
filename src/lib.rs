//! Simulation shared by the wasm client and native tests. The renderer supplies
//! the room colliders once, then passes only input and story events.
use bevy_ecs::prelude::*;
use std::cell::RefCell;

#[derive(Resource, Default, Clone, Copy)]
struct Story {
    phase: u32,
    answer: u32,
    photo: bool,
    attempts: u32,
}

impl Story {
    fn event(&mut self, action: u32, value: u32) -> bool {
        // Stages 4 and 5 are a screening and the encounter, respectively.
        // Rewinding resets the room, while Alice's memory remains intact.
        self.phase = match (self.phase, action) {
            (0, 1) if value == 1 || value == 2 => {
                self.answer = value;
                1
            }
            (1, 2) => 2,
            (2, 3) => 3,
            (3, 4) => {
                self.attempts += 1;
                if value != 368 {
                    return false;
                }
                4
            }
            (4, 5) => 5,
            (5, 6) => 6,
            (6, 7) => 7,
            (7, 8) if value == 1 => 8,
            (7, 8) if value == 2 => 9,
            (8, 9) if self.photo => 11,
            (8, 9) => 10,
            (9, 10) => 12,
            (1..=3, 11) if !self.photo => {
                self.photo = true;
                self.phase
            }
            _ => return false,
        };
        true
    }
    fn packed(self) -> u32 {
        self.phase | (self.answer << 4) | ((self.photo as u32) << 6)
    }
    fn unpack(n: u32) -> Self {
        let phase = n & 15;
        let answer = (n >> 4) & 3;
        if phase == 0 || phase > 9 || answer < 1 || answer > 2 || n > 127 {
            return Self::default();
        }
        Self {
            phase,
            answer,
            photo: n & 64 != 0,
            attempts: 0,
        }
    }
    fn open(self) -> bool {
        (2..=6).contains(&self.phase)
    }
}

#[derive(Component)]
struct Player {
    x: f32,
    z: f32,
    yaw: f32,
}
#[derive(Component, Clone, Copy)]
struct Wall(f32, f32, f32, f32);
#[derive(Resource, Default)]
struct Controls {
    dt: f32,
    side: f32,
    forward: f32,
    angle: f32,
}
impl Wall {
    fn intersects(&self, x: f32, z: f32) -> bool {
        let dx = x - x.clamp(self.0, self.2);
        let dz = z - z.clamp(self.1, self.3);
        dx * dx + dz * dz < 0.245 * 0.245
    }
}
fn walk(
    motion: Res<Controls>,
    story: Res<Story>,
    mut players: Query<&mut Player>,
    walls: Query<&Wall>,
) {
    let door = if story.open() {
        Wall(4.82, -7.4, 5.08, -5.)
    } else {
        Wall(2.55, -5.16, 4.95, -4.84)
    };
    let stops = |x: f32, z: f32| door.intersects(x, z) || walls.iter().any(|w| w.intersects(x, z));
    for mut p in &mut players {
        p.yaw = motion.angle;
        let (s, c) = p.yaw.sin_cos();
        let len = motion.side.hypot(motion.forward).max(1.);
        let dist = motion.dt.clamp(0., 0.12) * 2.8 / len;
        let dx = dist * (motion.side * c + motion.forward * s);
        let dz = dist * (motion.side * s - motion.forward * c);
        for _ in 0..4 {
            if !stops(p.x + dx / 4., p.z) {
                p.x += dx / 4.
            }
            if !stops(p.x, p.z + dz / 4.) {
                p.z += dz / 4.
            }
        }
    }
}

struct Game {
    world: World,
    actor: Entity,
    step: Schedule,
}
impl Game {
    fn new() -> Self {
        let mut world = World::new();
        world.insert_resource(Story::default());
        world.insert_resource(Controls::default());
        let actor = world
            .spawn(Player {
                x: 0.,
                z: 4.2,
                yaw: -0.16,
            })
            .id();
        let mut step = Schedule::default();
        step.add_systems(walk);
        Self { world, actor, step }
    }
    fn player(&self) -> &Player {
        self.world.get::<Player>(self.actor).unwrap()
    }
    fn story(&self) -> Story {
        *self.world.resource::<Story>()
    }
    fn snap(&mut self, x: f32, z: f32) {
        let mut p = self.world.get_mut::<Player>(self.actor).unwrap();
        p.x = x;
        p.z = z;
    }
    fn restart_at(&mut self, st: Story) {
        self.world.insert_resource(st);
        match st.phase {
            2..=6 => self.snap(3.75, -8.),
            7..=9 => self.snap(-1.6, 0.5),
            _ => self.snap(0., 4.2),
        }
    }
    fn focus(&self) -> u32 {
        let p = self.player();
        let story = self.story();
        let (s, c) = p.yaw.sin_cos();
        let mut best = 0;
        let mut score = -2.;
        let hall = p.z < -5.;
        let mut consider = |id, x: f32, z: f32, r: f32, priority: bool| {
            let (x, z) = (x - p.x, z - p.z);
            let dist = x.hypot(z);
            let dot = (x * s - z * c) / dist.max(0.01);
            let rank = dot + if priority { 0.6 } else { 0. } - dist * 0.15;
            if dist < r && (dot > 0.42 || dist < 1.35 || (priority && dot > -0.12)) && rank > score
            {
                best = id;
                score = rank;
            }
        };
        if !hall {
            if p.z > -2.8 {
                consider(1, -1.6, -3.25, 3.3, story.phase == 0 || story.phase == 7);
            }
            if !story.open() {
                consider(2, 3.75, -4.86, 2.64, true);
            }
            consider(5, -5.24, 1., 2.35, true);
            consider(6, 0., 5.72, 2.45, story.phase == 8);
        } else {
            if story.phase == 2 {
                consider(3, 5.08, -9.35, 2.75, true);
            }
            consider(4, 2.25, -7., 2.4, story.phase == 3 || story.phase == 6);
        }
        best
    }
}
thread_local! {static STATE:RefCell<Game>=RefCell::new(Game::new());}
fn run<R>(f: impl FnOnce(&mut Game) -> R) -> R {
    STATE.with(|g| f(&mut g.borrow_mut()))
}
#[no_mangle]
pub extern "C" fn wall(x: f32, z: f32, x2: f32, z2: f32) {
    run(|g| {
        g.world.spawn(Wall(x, z, x2, z2));
    })
}
#[no_mangle]
pub extern "C" fn load(n: u32) {
    run(|g| g.restart_at(Story::unpack(n)))
}
// Only restore coordinates previously reachable in the saved phase.
// Invalid or obsolete positions fall back to the ordinary checkpoint.
#[no_mangle]
pub extern "C" fn restore_position(x: f32, z: f32) -> bool {
    run(|g| {
        if !(-8.0..=8.5).contains(&x)
            || !(-19.0..=6.0).contains(&z)
            || (z < -5.0 && !g.story().open())
            || g.world
                .query::<&Wall>()
                .iter(&g.world)
                .any(|wall| wall.intersects(x, z))
        {
            return false;
        }
        g.snap(x, z);
        true
    })
}
#[no_mangle]
pub extern "C" fn status() -> u32 {
    run(|g| g.story().packed())
}
#[no_mangle]
pub extern "C" fn action(a: u32, value: u32) -> bool {
    run(|g| {
        let accepted = g.world.resource_mut::<Story>().event(a, value);
        if a == 4 && accepted {
            g.snap(3.75, -8.0);
        } else if a == 7 && accepted {
            g.snap(-1.6, 0.5);
        }
        accepted
    })
}
#[no_mangle]
pub extern "C" fn tick(dt: f32, side: f32, forward: f32, angle: f32) -> u32 {
    run(|g| {
        *g.world.resource_mut::<Controls>() = Controls {
            dt,
            side,
            forward,
            angle,
        };
        g.step.run(&mut g.world);
        g.focus()
    })
}
#[no_mangle]
pub extern "C" fn pos_x() -> f32 {
    run(|g| g.player().x)
}
#[no_mangle]
pub extern "C" fn pos_z() -> f32 {
    run(|g| g.player().z)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rejects_skips_and_wrong_code() {
        let mut s = Story::default();
        assert!(!s.event(7, 0));
        assert!(!s.event(1, 0));
        assert!(s.event(1, 1));
        assert!(!s.event(3, 0));
        assert!(s.event(2, 0));
        assert!(s.event(3, 0));
        assert!(!s.event(4, 386));
        assert_eq!(s.phase, 3);
        assert!(s.event(4, 368));
    }
    #[test]
    fn memory_and_three_endings() {
        for answer in [1, 2] {
            for photo in [true, false] {
                for decision in [1, 2] {
                    let mut s = Story::default();
                    assert!(s.event(1, answer));
                    if photo {
                        assert!(s.event(11, 0));
                        assert!(!s.event(11, 0));
                    }
                    for a in 2..=7 {
                        assert!(s.event(a, 368));
                        s = Story::unpack(s.packed());
                    }
                    assert_eq!(s.photo, photo);
                    assert_eq!(s.answer, answer);
                    assert!(!s.open());
                    assert!(s.event(8, decision));
                    assert!(s.event(if decision == 1 { 9 } else { 10 }, 0));
                    assert_eq!(
                        s.phase,
                        if decision == 2 {
                            12
                        } else if photo {
                            11
                        } else {
                            10
                        }
                    );
                }
            }
        }
    }
    #[test]
    fn stops_at_door_and_slides() {
        let mut g = Game::new();
        g.snap(3.75, -4.);
        *g.world.resource_mut::<Controls>() = Controls {
            dt: 0.1,
            forward: 1.,
            ..Default::default()
        };
        for _ in 0..10 {
            g.step.run(&mut g.world);
        }
        assert!(g.player().z > -4.64);
        assert_eq!(g.focus(), 2);
        g.world.resource_mut::<Story>().phase = 2;
        for _ in 0..8 {
            g.step.run(&mut g.world);
        }
        assert!(g.player().z < -6.);
    }
    #[test]
    fn manual_save_restores_position_and_memory() {
        load(0);
        assert!(!restore_position(3.75, -9.0));
        assert!(!restore_position(f32::NAN, 0.0));
        load(2 | 16 | 64);
        assert!(restore_position(3.75, -9.0));
        assert_eq!((pos_x(), pos_z(), status()), (3.75, -9.0, 82));
    }
    #[test]
    fn ignores_invalid_saves() {
        for n in [0, u32::MAX, 14, 63, 84 + 128, 3] {
            assert_eq!(Story::unpack(n).phase, 0)
        }
    }
}
