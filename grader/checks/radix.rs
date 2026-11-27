use student::radix::*;
#[test]
fn low_pass_stability() {
    let mut a = [(258, 'a'), (2, 'b'), (257, 'c'), (2, 'd')];
    pass(&mut a, 0);
    assert_eq!(a, [(257, 'c'), (258, 'a'), (2, 'b'), (2, 'd')]);
}
#[test]
fn full_width_order() {
    let mut a = [(65535, 'p'), (256, 'a'), (255, 'b'), (0, 'c'), (256, 'd')];
    sort(&mut a);
    assert_eq!(
        a,
        [(0, 'c'), (255, 'b'), (256, 'a'), (256, 'd'), (65535, 'p')]
    );
}
