use student::weighted::*;
#[test]
fn stale_frontier_and_unreachable() {
    let g = [
        vec![(1, 12), (2, 2)],
        vec![(3, 0)],
        vec![(1, 3)],
        vec![],
        vec![],
    ];
    assert_eq!(distances(&g, 0), [Some(0), Some(5), Some(2), Some(5), None]);
}
#[test]
fn mst_and_disconnection() {
    let e = [(0, 1, 4), (0, 1, 3), (1, 2, 1), (0, 2, 3)];
    assert_eq!(spanning_cost(3, &e), Some(4));
    assert_eq!(spanning_cost(4, &e), None);
    assert_eq!(spanning_cost(0, &[]), Some(0));
}
