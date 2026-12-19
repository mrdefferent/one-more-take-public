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
