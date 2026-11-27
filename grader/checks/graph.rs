use student::graph::*;
#[test]
fn shortest_with_tie_order() {
    let g = [vec![2, 1], vec![3], vec![3], vec![]];
    assert_eq!(shortest_hops(&g, 0, 3), Some(vec![0, 2, 3]));
    assert_eq!(shortest_hops(&g, 3, 0), None);
    assert_eq!(shortest_hops(&g, 2, 2), Some(vec![2]));
}
#[test]
fn cycles_and_disconnected_dag() {
    let g = [vec![2], vec![2], vec![], vec![]];
    let order = topological_order(&g).unwrap();
    let mut sorted = order.clone();
    sorted.sort();
    assert_eq!(sorted, [0, 1, 2, 3]);
    let pos = |v| order.iter().position(|&x| x == v).unwrap();
    assert!(pos(0) < pos(2) && pos(1) < pos(2));
    assert!(topological_order(&[vec![1], vec![0]]).is_none());
}
