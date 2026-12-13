use student::{Material::*, World};
#[test]
fn occupied_and_boundary() {
    let mut w = World::new(2, 2);
    w.paint(0, 0, Sand);
    w.paint(0, 1, Wall);
    assert!(!w.move_into(0, 0, 0, -1));
    assert!(!w.move_into(0, 0, 0, 1));
    assert!(w.move_into(0, 0, 1, 0));
    assert_eq!(w.cell(1, 0).kind, Sand);
    assert_eq!(w.cell(0, 0).kind, Air);
}
#[test]
fn water_moves_once() {
    let mut w = World::new(3, 3);
    w.paint(1, 0, Water);
    w.step();
    assert_eq!(w.cell(1, 1).kind, Water);
    assert_eq!(w.cell(1, 2).kind, Air);
}
#[test]
fn fire_spreads_then_expires() {
    let mut w = World::new(2, 1);
    w.paint(0, 0, Fire);
    w.paint(1, 0, Plant);
    w.step();
    assert_eq!(w.cell(1, 0).kind, Fire);
    assert_eq!(w.cell(1, 0).life, 4);
    for _ in 0..3 {
        w.step();
    }
    assert_eq!(w.cell(0, 0).kind, Air);
}
#[test]
fn plant_grows_near_water() {
    let mut w = World::new(3, 2);
    w.paint(0, 1, Wall);
    w.paint(1, 1, Plant);
    w.paint(2, 1, Water);
    w.step();
    assert_eq!(
        w.cell(1, 0).kind,
        Plant,
        "new growth directly above the watered plant"
    );
    assert_eq!(
        w.cell(1, 0).life,
        0,
        "new growth must wait until the following tick"
    );
}

#[test]
fn sideways_water_obeys_the_tick_and_moves_only_once() {
    for (tick, dest) in [(0, 1), (1, 3)] {
        let mut w = World::new(5, 2);
        for _ in 0..tick {
            w.step();
        }
        w.paint(2, 1, Wall);
        w.paint(2, 0, Water);
        w.step();
        assert_eq!(w.cell(dest, 0).kind, Water);
        assert_eq!(w.cell(2, 0).kind, Air);
        assert_eq!(w.cell(2, 1).kind, Wall);
    }
}
#[test]
fn plant_flowers_at_age_four() {
    let mut w = World::new(1, 1);
    w.paint(0, 0, Plant);
    for _ in 0..3 {
        w.step();
        assert_eq!(w.cell(0, 0).kind, Plant);
    }
    w.step();
    assert_eq!(w.cell(0, 0).kind, Flower);
}
