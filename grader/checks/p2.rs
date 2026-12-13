use student::ArrayDeque as Deque;
include!("deque.inc.rs");
#[test]
fn one_back_insertion() {
    let mut d = Deque::new();
    assert_eq!(d.get(0), None);
    d.push_back(7);
    assert_eq!(d.len(), 1);
    assert_eq!(d.get(0), Some(&7));
    assert_eq!(d.get(1), None);
}

#[test]
fn wrap_without_resize() {
    let mut d = Deque::new();
    assert_eq!(d.capacity(), 8);
    assert_eq!(d.pop_front(), None);
    assert_eq!(d.pop_back(), None);
    for i in 0..8 {
        d.push_back(i);
    }
    assert_eq!(d.pop_front(), Some(0));
    d.push_back(8);
    assert_eq!(d.capacity(), 8);
    assert_eq!(d.pop_back(), Some(8));
    d.push_front(0);
    for i in 0..8 {
        assert_eq!(d.pop_front(), Some(i));
    }
    assert!(d.is_empty());
}

#[test]
fn equality_and_display_use_logical_order() {
    let mut a = Deque::new();
    let mut b = Deque::new();
    assert_eq!(a.to_string(), "[]");
    a.push_front("green");
    a.push_front("red");
    b.push_back("red");
    b.push_back("green");
    assert!(a == b);
    assert_eq!(a.to_string(), "[red, green]");
    b.pop_front();
    assert!(a != b);
    b.push_back("red");
    assert!(a != b);
}

#[test]
fn capacity_thresholds() {
    let mut d = Deque::new();
    for i in 0..9 {
        d.push_back(i);
    }
    assert_eq!(d.capacity(), 16);
    for i in 0..4 {
        assert_eq!(d.pop_front(), Some(i));
    }
    assert_eq!(d.capacity(), 16, "five live entries are above one quarter");
    assert_eq!(d.pop_front(), Some(4));
    assert_eq!(d.capacity(), 8, "shrink at one quarter");
    for i in 5..9 {
        assert_eq!(d.pop_front(), Some(i));
    }
    assert_eq!(d.capacity(), 8);
}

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
