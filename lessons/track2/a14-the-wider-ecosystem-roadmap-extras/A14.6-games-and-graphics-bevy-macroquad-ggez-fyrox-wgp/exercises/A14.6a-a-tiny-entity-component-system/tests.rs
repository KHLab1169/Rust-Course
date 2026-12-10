//! Hidden tests for exercise A14.6a, "A tiny entity-component system".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// Spawn gives new ids
#[test]
fn case_01() {
    let mut w = World::default();
    assert_eq!((w.spawn(), w.spawn()), (0, 1));
    assert_eq!(w.positions.len(), 2);
}

/// Movement
#[test]
fn case_02() {
    let mut w = World::default();
    let a = w.spawn();
    w.positions[a] = Some((0.0, 0.0));
    w.velocities[a] = Some((2.0, 1.0));
    let b = w.spawn();
    w.positions[b] = Some((5.0, 5.0));
    w.movement_system(0.5);
    assert_eq!(w.positions[a], Some((1.0, 0.5)));
    assert_eq!(w.positions[b], Some((5.0, 5.0)), "no velocity, no movement");
}

/// Damage
#[test]
fn case_03() {
    let mut w = World::default();
    let a = w.spawn();
    let b = w.spawn();
    let c = w.spawn();
    w.healths[a] = Some(10);
    w.healths[b] = Some(3);
    w.healths[c] = Some(3);
    w.positions[c] = Some((1.0, 1.0));
    assert_eq!(w.damage_system(3), vec![b, c]);
    assert_eq!(w.healths[a], Some(7));
    assert_eq!(w.positions[c], None, "dead entities lose their components");
    assert_eq!(w.damage_system(3), Vec::<usize>::new());
}
