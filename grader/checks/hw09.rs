use student::{RedBlackSet, validate};
fn check(seq: impl IntoIterator<Item = i32>) {
    let mut t = RedBlackSet::new();
    let mut seen = std::collections::BTreeSet::new();
    for x in seq {
        t.insert(x);
        seen.insert(x);
        assert!(validate(&t).is_ok(), "invalid links after inserting {x}");
        for k in &seen {
            assert!(t.contains(k), "lost {k}");
        }
    }
    assert!(!t.contains(&-100));
}
#[test]
fn ascending_insertions() {
    check(0..40);
}
#[test]
fn descending_insertions() {
    check((0..40).rev());
}
#[test]
fn duplicates_and_turns() {
    check([8, 2, 7, 7, 1, 3, 9, 5, 4, 6, 8]);
}
