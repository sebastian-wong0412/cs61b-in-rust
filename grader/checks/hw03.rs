use student::*;
#[test]
fn in_place_preserves_node() {
    let mut h = from_slice(&[0, 2, -5]);
    let first = h.as_deref().unwrap() as *const Node;
    add_in_place(&mut h, 3);
    assert_eq!(h.as_deref().unwrap() as *const Node, first);
    assert_eq!(h, from_slice(&[3, 5, -2]));
}
#[test]
fn new_chain_is_independent() {
    let mut h = from_slice(&[8, 8]);
    let c = added_copy(&h, -2);
    assert_eq!(h, from_slice(&[8, 8]));
    h.as_mut().unwrap().value = 1;
    assert_eq!(c, from_slice(&[6, 6]));
}
#[test]
fn all_matches_and_empty() {
    assert_eq!(count_matches(&None, 1), 0);
    assert_eq!(count_matches(&from_slice(&[2, 1, 2, 2]), 2), 3);
}
