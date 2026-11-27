use std::collections::VecDeque;
#[test]
fn owns_nonclone_payload() {
    struct Token(i32);
    let mut d = Deque::new();
    d.push_back(Token(42));
    assert_eq!(d.front().unwrap().0, 42);
    assert_eq!(d.pop_front().unwrap().0, 42);
    assert!(d.is_empty());
}
#[test]
fn mixed_trace_against_standard_library() {
    let mut d = Deque::new();
    let mut model = VecDeque::new();
    let mut rng = 91u32;
    for i in 0..900 {
        rng = rng.wrapping_mul(1664525).wrapping_add(1013904223);
        match rng >> 29 {
            0 | 1 => {
                d.push_front(i);
                model.push_front(i);
            }
            2 | 3 | 4 => {
                d.push_back(i);
                model.push_back(i);
            }
            5 => assert_eq!(d.pop_front(), model.pop_front()),
            _ => assert_eq!(d.pop_back(), model.pop_back()),
        }
        assert_eq!(d.len(), model.len(), "length after operation {i}");
        assert_eq!(d.front(), model.front());
        assert_eq!(d.back(), model.back());
        assert_eq!(d.get(d.len()), None);
        assert!(d.iter().eq(model.iter()), "iteration after operation {i}");
    }
}
#[test]
fn indexed_access_after_removals() {
    let mut deque = Deque::new();
    for x in 0..16 {
        deque.push_back(x);
    }
    for _ in 0..10 {
        deque.pop_front();
    }
    deque.push_front(-1);
    deque.push_back(16);
    let expected = [-1, 10, 11, 12, 13, 14, 15, 16];
    for (i, value) in expected.iter().enumerate() {
        assert_eq!(deque.get(i), Some(value), "logical index {i}");
    }
    assert_eq!(deque.get(expected.len()), None);
}
