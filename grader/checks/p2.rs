use student::ArrayDeque as Deque;
include!("deque.inc.rs");
#[test]
fn wrap_grow_and_shrink() {
    let mut d = Deque::new();
    for i in 0..8 {
        d.push_back(i);
    }
    for _ in 0..6 {
        d.pop_front();
    }
    for i in 8..160 {
        d.push_back(i);
    }
    let peak = d.capacity();
    for i in 6..158 {
        assert_eq!(d.pop_front(), Some(i));
    }
    assert!(d.capacity() < peak);
    assert_eq!(d.iter().copied().collect::<Vec<_>>(), [158, 159]);
}
