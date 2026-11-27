use student::BstMap;
#[test]
fn overwrite_and_missing() {
    let mut t = BstMap::new();
    assert_eq!(t.insert(3, String::from("a")), None);
    assert_eq!(t.insert(3, String::from("b")).as_deref(), Some("a"));
    assert_eq!(t.get(&3).map(String::as_str), Some("b"));
    assert_eq!(t.get(&7), None);
    assert_eq!(t.len(), 1);
}
#[test]
fn height_and_sorted_walk() {
    let mut t = BstMap::new();
    assert_eq!(t.height(), 0);
    for x in [5, 2, 6, 1, 4] {
        t.insert(x, x);
    }
    assert_eq!(t.height(), 3);
    assert_eq!(t.keys_in_order(), [&1, &2, &4, &5, &6]);
}
#[test]
fn degenerate_chain() {
    let mut t = BstMap::new();
    for x in 0..48 {
        t.insert(x, x);
    }
    assert_eq!(t.height(), 48);
    assert_eq!(t.get(&47), Some(&47));
}
