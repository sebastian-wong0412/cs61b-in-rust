use student::compression::{Tree::*, decode};
#[test]
fn decode_and_reject_truncation() {
    let t = Branch(
        Box::new(Leaf(b'A')),
        Box::new(Branch(Box::new(Leaf(b'B')), Box::new(Leaf(b'C')))),
    );
    assert_eq!(
        decode(&t, &[false, true, true, true, false]).unwrap(),
        b"ACB"
    );
    assert!(decode(&t, &[false, true]).is_err());
    assert!(decode(&t, &[]).unwrap().is_empty());
}
#[test]
fn singleton_alphabet() {
    assert_eq!(decode(&Leaf(9), &[false, false]).unwrap(), [9, 9]);
    assert!(decode(&Leaf(9), &[true]).is_err());
}
