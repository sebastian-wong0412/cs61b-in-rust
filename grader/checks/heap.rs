use student::heap::MinHeap;
#[test]
fn parent_order_after_each_push() {
    let mut h = MinHeap::default();
    for x in [8, 3, 7, 1, 1, 4, -2] {
        h.push(x);
        let a = h.as_slice();
        for i in 1..a.len() {
            assert!(a[(i - 1) / 2] <= a[i]);
        }
    }
}
#[test]
fn ordered_drain_with_duplicates() {
    let mut h = MinHeap::default();
    for x in [4, 1, 3, 1] {
        h.push(x);
    }
    for x in [1, 1, 3, 4] {
        assert_eq!(h.pop_min(), Some(x));
    }
    assert_eq!(h.pop_min(), None);
}
