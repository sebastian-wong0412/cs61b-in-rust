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

#[test]
fn rotation_transfers_the_middle_subtree_and_color() {
    use student::{Color, Node};
    let mut root = Node::red(4);
    root.color = Color::Black;
    let mut right = Node::red(8);
    let mut middle = Node::red(6);
    middle.color = Color::Black;
    right.left = Some(middle);
    root.right = Some(right);
    let promoted = RedBlackSet::rotate_left(root);
    assert_eq!((promoted.key, promoted.color), (8, Color::Black));
    let left = promoted.left.as_ref().unwrap();
    assert_eq!((left.key, left.color), (4, Color::Red));
    assert_eq!(left.right.as_ref().unwrap().key, 6);
    let restored = RedBlackSet::rotate_right(promoted);
    assert_eq!((restored.key, restored.color), (4, Color::Black));
    let right = restored.right.as_ref().unwrap();
    assert_eq!((right.key, right.color), (8, Color::Red));
    assert_eq!(right.left.as_ref().unwrap().key, 6);
}
