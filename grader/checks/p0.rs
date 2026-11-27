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
