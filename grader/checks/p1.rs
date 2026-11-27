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
