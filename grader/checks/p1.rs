use student::LinkedDeque as Deque;
include!("deque.inc.rs");
#[test]
fn recursive_index_after_reuse() {
    let mut d = Deque::new();
    for i in 0..32 {
        d.push_back(i);
    }
    for _ in 0..25 {
        d.pop_front();
    }
    d.push_front(-1);
    for i in 0..=d.len() {
        assert_eq!(d.get_recursive(i), d.get(i));
    }
    assert_eq!(d.get_recursive(1), Some(&25));
}

#[test]
fn singleton_reuse_clears_both_ends() {
    let mut d = Deque::new();
    for i in 0..32 {
        if i % 2 == 0 {
            d.push_front(i);
            assert_eq!(d.pop_back(), Some(i));
        } else {
            d.push_back(i);
            assert_eq!(d.pop_front(), Some(i));
        }
        assert!(d.is_empty());
        assert_eq!(d.front(), None);
        assert_eq!(d.back(), None);
        assert_eq!(d.get_recursive(0), None);
        assert_eq!(d.iter().next(), None);
    }
}
