use student::trie::Trie;
#[test]
fn terminals_and_empty_key() {
    let mut t = Trie::default();
    t.insert("cart");
    assert!(!t.contains("car"));
    t.insert("car");
    t.insert("");
    assert!(t.contains("") && t.contains("car") && t.contains("cart"));
}
#[test]
fn unicode_prefix_and_order() {
    let mut t = Trie::default();
    for w in ["café", "cat", "café", "cad", "猫"] {
        t.insert(w);
    }
    assert_eq!(t.completions("ca"), ["cad", "café", "cat"]);
    assert_eq!(t.completions("猫"), ["猫"]);
    assert!(t.completions("missing").is_empty());
}
