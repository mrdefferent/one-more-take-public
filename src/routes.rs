//! Chapter regression checks that need neither a window nor a save directory.
use crate::bridge::{vec3, Vec2};
use crate::{
    backrooms, foyer, hall,
    scene::{self, Builder},
    story::{Device as D, Page, Point, Run, Spot as S, Stage::*, POINTS},
};
use std::collections::VecDeque;

#[test]
fn all_targets_have_a_walkable_approach_and_line_of_sight() {
    // Walk the two connected components. Hall doors are open after the key.
    for wing in [false, true] {
        let mut level = Builder::default();
        let mut player = Run::default();
        if wing {
            backrooms::build(&mut level);
            // The fuse panel is close enough to reach from the cross-corridor,
            // but the solid generator room wall must prevent the interaction.
            let panel = POINTS.iter().find(|point| point.0 == S::Fuse).unwrap().1;
            let corridor = vec3(34., 1.62, -6.);
            assert!(corridor.distance(panel) < 2.24);
            assert!(!scene::visible(&level.blocks, corridor, panel));
            player.stage = Archive;
            player.interact(S::Booth);
        } else {
            foyer::build(&mut level);
            hall::build(&mut level);
        }
        let start = player.pos();
        let blocks = &level.blocks;
        let walkable = |p| !blocks.iter().any(|b| b.hit(p, 0.235)) && !crate::view::on_door(p, 1.);
        assert!(walkable(start), "Obstructed spawn {start:?}");
        let mut targets: Vec<_> = POINTS.iter().filter(|p| (p.1.x > 20.) == wing).collect();
        if !wing {
            // The return spawn needs to be in the same component as the kiosk.
            player.interact(S::Return);
            assert!(walkable(player.pos()), "Obstructed return to foyer");
        }

        // 1/8 metre steps. Four-way motion excludes shortcuts through diagonal corners.
        const WIDTH: usize = 321;
        const HEIGHT: usize = 385;
        let mut visited = vec![false; WIDTH * HEIGHT];
        // Reserve six metres behind the player for the entrance.
        let index = 48 * WIDTH + WIDTH / 2;
        visited[index] = true;
        let mut frontier = VecDeque::from([(index, start)]);
        let mut return_connected = wing;
        while let Some((i, p)) = frontier.pop_front() {
            return_connected |= p.distance(player.pos()) < 0.1;
            let eye = vec3(p.x, 1.62, p.y);
            targets.retain(|Point(id, pos, _)| {
                eye.distance_squared(*pos) > 2.24_f32.powi(2) || !matches!(crate::game::aim(eye, (*pos-eye).normalize(), blocks, false),Some(Point(got,here,_)) if got==*id && here==*pos)
            });
            if targets.is_empty() && return_connected {
                break;
            }
            assert!(
                i > WIDTH && i < WIDTH * (HEIGHT - 1) && i % WIDTH > 0 && i % WIDTH < WIDTH - 1,
                "Walkable route escaped the building at {p:?}"
            );
            for (j, dir) in [
                (i - 1, -Vec2::X),
                (i + 1, Vec2::X),
                (i - WIDTH, Vec2::Y),
                (i + WIDTH, -Vec2::Y),
            ] {
                if !visited[j] {
                    let next = p + dir * 0.125;
                    visited[j] = true;
                    if walkable(next) {
                        frontier.push_back((j, next));
                    }
                }
            }
        }
        assert!(targets.is_empty(), "Unreachable objects {targets:?}");
        assert!(return_connected, "Return from wing isolated from foyer");
    }
}

// Round-trip real save payloads without touching a player's files.
fn reload(run: &mut Run) {
    let bytes = serde_json::to_vec(run).unwrap();
    *run = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(serde_json::to_vec(run).unwrap(), bytes);
    assert!(!run.job().0.is_empty());
}

// Use the same button transitions as the player, including the microphone timing.
fn device(run: &mut Run, spot: S, expected: D) {
    let Page::Puzzle(d) = run.interact(spot) else {
        panic!("Missing puzzle for {spot:?} at {:?}", run.stage);
    };
    assert_eq!(d, expected);
    crate::puzzles::enter_solution(d);
    run.solve(d);
    reload(run);
}

#[test]
fn chapter_branches_survive_save_and_reload() {
    for options in 0..16 {
        let close = options & 1 != 0;
        let photo = options & 2 != 0;
        let romance = options & 4 != 0;
        let extras = options & 8 != 0;
        let mut r = Run::default();
        assert!(matches!(r.interact(S::Door), Page::Note(..)));
        assert!(matches!(r.interact(S::Booth), Page::Note(..)));
        assert!(matches!(r.interact(S::Street), Page::Note(..)));
        assert!(matches!(r.interact(S::Alice), Page::Talk(_, 1)));
        r.choose(1, close);
        assert_eq!(r.stage, Phone);
        assert!(matches!(r.interact(S::Photo), Page::Talk(_, 3)));
        assert_eq!(matches!(r.choose(3, photo), Page::Photograph), photo);
        if extras {
            r.interact(S::Tea);
            r.interact(S::Desk);
            device(&mut r, S::Radio, D::Radio);
        }
        r.interact(S::Call);
        assert_eq!(r.stage, Key);
        r.interact(S::Coat);
        assert_eq!(r.stage, First);
        assert!(matches!(r.interact(S::Door), Page::Play));
        r.interact(S::S8);
        let seats = if close {
            [S::S7, S::S14]
        } else {
            [S::S14, S::S7]
        };
        r.interact(seats[0]);
        reload(&mut r);
        r.interact(seats[0]);
        assert_eq!(r.stage, Seats);
        assert!(!matches!(r.interact(S::Box), Page::Puzzle(_)));
        r.interact(seats[1]);
        r.interact(S::Poster);
        assert_eq!(r.stage, Case);
        device(&mut r, S::Box, D::Case);
        device(&mut r, S::Switch, D::Switch);
        device(&mut r, S::Micro, D::Mic);
        device(&mut r, S::Lens, D::Projector);
        assert_eq!(r.stage, Screen);
        assert!(matches!(r.interact(S::S8), Page::Note(..)));
        assert_eq!(r.stage, Screen);
        r.stage = Stub;
        reload(&mut r);
        r.interact(S::S8);
        assert_eq!(r.stage, Warn);
        r.interact(S::Alice);
        assert_eq!(r.stage, Archive);
        r.interact(S::Booth);
        assert_eq!(r.zone(), 3);
        assert!(!r.haunt());
        r.interact(S::Ledger);
        device(&mut r, S::Fuse, D::Fuse);
        device(&mut r, S::Engine, D::Engine);
        assert!(r.haunt());
        if extras {
            r.interact(S::Hide);
            r.interact(S::Lure);
            r.interact(S::Return);
            reload(&mut r);
            assert!(!r.haunt());
            assert_eq!(r.zone(), 1);
            r.interact(S::Alice);
            r.interact(S::Booth);
            assert!(r.haunt());
            assert_eq!(r.stage, Tape);
        }
        device(&mut r, S::TapeDeck, D::Tape);
        r.interact(S::Wall);
        device(&mut r, S::Pressure, D::Pressure);
        device(&mut r, S::Locker, D::Safe);
        device(&mut r, S::Splice, D::Splice);
        device(&mut r, S::Siren, D::Siren);
        assert!(r.haunt());
        assert_eq!(r.stage, Escape);
        r.interact(S::Return);
        assert_eq!(r.stage, Home);
        assert!(!r.haunt());
        assert!(matches!(r.interact(S::Alice), Page::Talk(_, 2)));
        r.choose(2, romance);
        reload(&mut r);
        assert_eq!(r.stage, Finish);
        assert_eq!(r.ending, if romance { 1 } else { 2 });
        assert_eq!((r.close, r.photo), (close, photo));
        assert_eq!((r.tea, r.log, r.radio), (extras, extras, extras));
        assert_eq!(!r.inventory()[3].0.is_empty(), photo);
        assert!(matches!(r.interact(S::Street), Page::End));
    }
}

#[test]
fn existing_preferences_and_checkpoints_are_readable() {
    let settings: crate::story::Settings = serde_json::from_str(
        r#"{"volumes":[0.5,0.4,0.3,0.2],"sensitivity":0.24,"fullscreen":true,"reduced":true}"#,
    )
    .unwrap();
    assert!(settings.fullscreen && settings.reduced);
    assert_eq!(settings.sensitivity, 0.24);
    assert_eq!(
        settings.brightness,
        crate::story::Settings::default().brightness
    );
    let mut r:Run=serde_json::from_str(r#"{"stage":"Warn","x":2.23,"z":-7.7,"yaw":0.1,"pitch":0.066,"seconds":287.5,"lamp":true,"unlocked":true,"close":true,"photo":false,"tea":true,"radio":false,"log":false,"poster":true,"seats":3,"ending":0,"selected":1,"deaths":0}"#).unwrap();
    assert_eq!(r.stage, Warn);
    assert!(matches!(r.interact(S::Alice), Page::Talk(..)));
    assert_eq!(r.stage, Archive);
}

#[test]
fn caller_and_projection_do_not_reveal_the_pursuer() {
    let mut r = Run {
        stage: Phone,
        ..Default::default()
    };
    let Page::Talk(lines, _) = r.interact(S::Call) else {
        panic!("Missing phone conversation")
    };
    assert_eq!(lines[0].0, "...");
    r.stage = Show;
    r.yaw = 1.3;
    r.pitch = -0.19;
    assert!(matches!(r.solve(D::Projector), Page::Play));
    assert_eq!((r.yaw, r.pitch), (1.3, -0.19));
    assert_eq!(r.stage, Screen);
    r.interact(S::Alice);
    assert_eq!(r.stage, Screen);
    r.stage = Stub;
    r.interact(S::Alice);
    assert_eq!(r.stage, Stub);
    r.interact(S::S8);
    assert_eq!(r.stage, Warn);
    assert_eq!(r.inventory()[0].0, "Два билета");
}
#[test]
fn bag_permutation_survives_and_legacy_order_is_restored() {
    let mut r = Run {
        photo: true,
        ..Default::default()
    };
    r.order.swap(3, 7);
    r.selected = 7;
    let mut value = serde_json::to_value(&r).unwrap();
    let copy: Run = serde_json::from_value(value.clone()).unwrap();
    assert!(copy.valid_bag());
    assert_eq!(copy.inventory()[7].0, "Фото");
    value.as_object_mut().unwrap().remove("order");
    let mut old: Run = serde_json::from_value(value).unwrap();
    assert_eq!(old.inventory()[3].0, "Фото");
    old.order[7] = 1;
    assert!(!old.valid_bag());
}

#[test]
fn hidden_track_survives_reload_without_replacing_main_quest() {
    let mut r = Run {
        stage: Archive,
        radio: true,
        photo: true,
        ..Run::default()
    };
    for (i, id) in [S::Ledger, S::Radio, S::S14, S::Call, S::Lens, S::Photo]
        .into_iter()
        .enumerate()
    {
        r.interact(id);
        r = serde_json::from_slice(&serde_json::to_vec(&r).unwrap()).unwrap();
        assert_eq!(r.kit.trail as usize, i + 1);
        assert_eq!(r.stage, Board);
    }
    assert!(matches!(r.interact(S::Fuse), Page::Puzzle(D::Fuse)));
    let mut legacy = serde_json::to_value(r).unwrap();
    legacy.as_object_mut().unwrap().remove("kit");
    let old: Run = serde_json::from_value(legacy).unwrap();
    assert_eq!(old.kit.hp, 100);
    assert!(!serde_json::to_string(&old.kit).unwrap().contains("rockets"));
}
