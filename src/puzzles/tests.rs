use super::*;
#[test]
fn projector_rejects_backwards_cuts_and_can_be_fixed_in_place() {
    let mut p = Puzzle::default();
    for k in [4, 2, 0, 3, 1] {
        assert!(!p.press(Projector, k).0)
    }
    assert!(p.miss);
    p.press(Projector, 1);
    assert_eq!(p.input, [4, 2, 0, 3]);
    assert!(!p.press(Projector, 1).0);
    assert!(!p.press(Projector, FLIP + 2).0);
    assert!(p.press(Projector, FLIP + 3).0);
}
#[test]
fn changed_siren_can_be_replayed_and_answered() {
    let mut p = Puzzle::default();
    p.press(Siren, 3);
    assert!(p.input.is_empty());
    p.clock = SIGNAL_END;
    for k in FLASH {
        assert!(!p.press(Siren, k).0)
    }
    assert!(p.miss);
    let replay = |p: &mut Puzzle| {
        let mut code = [0; 4];
        for (i, k) in code.iter_mut().enumerate() {
            p.clock = 0.75 + i as f32;
            *k = p.pulse().unwrap();
        }
        code
    };
    let code = replay(&mut p);
    assert_ne!(code, FLASH);
    p.press(Siren, RESET);
    assert_eq!(code, replay(&mut p));
    p.clock = SIGNAL_END;
    for (i, k) in code.into_iter().rev().enumerate() {
        assert_eq!(p.press(Siren, k).0, i == 3)
    }
}
#[test]
fn microphone_accepts_assistance_without_losing_progress() {
    let mut p = Puzzle {
        clock: TIMING[0] / 0.78,
        ..Default::default()
    };
    p.press(Mic, 0);
    p.press(Mic, 0);
    assert!(p.input.is_empty() && p.miss);
    p.press(Mic, HINT);
    p.press(Mic, 0);
    p.press(Mic, 0);
    assert!(p.miss);
    assert_eq!(p.input.len(), 1);
}
#[test]
fn all_devices_can_be_solved() {
    for d in [
        Case, Switch, Mic, Projector, Fuse, Engine, Tape, Pressure, Safe, Splice, Siren, Radio,
    ] {
        enter_solution(d)
    }
}
#[test]
fn no_accidental_unlock_or_loss_of_retry() {
    let mut p = Puzzle::default();
    for d in [Case, Fuse, Switch, Engine, Tape, Radio] {
        assert!(!p.press(d, CHECK).0)
    }
    for k in [0, 2, 1] {
        assert!(!p.press(Pressure, k).0)
    }
    assert!(p.miss && p.input.is_empty());
    for k in [2, 0] {
        assert!(!p.press(Pressure, k).0)
    }
    assert!(p.press(Pressure, 1).0)
}
