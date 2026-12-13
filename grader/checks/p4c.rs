use std::collections::BTreeSet;
use student::WordNet;
fn corpus() -> WordNet {
    WordNet::read(
        &b"10,animal,root\n17,device,other root\n83,bat bird,sense a\n91,bat tool,sense b\n"[..],
        &b"10,83\n17,91\n10,83\n"[..],
    )
    .unwrap()
}
fn words(xs: &[&str]) -> BTreeSet<String> {
    xs.iter().map(|s| s.to_string()).collect()
}
#[test]
fn all_senses_and_self() {
    assert_eq!(corpus().common(&["bat"]), words(&["bat", "bird", "tool"]));
}
#[test]
fn intersect_spellings_after_traversal() {
    assert_eq!(corpus().common(&["animal", "device"]), words(&["bat"]));
}
#[test]
fn unknown_query_term() {
    assert!(corpus().common(&["animal", "ghost"]).is_empty());
}

#[test]
fn follow_edges_beyond_one_hop() {
    let net = WordNet::read(
        &b"1,root,top\n4,a,first\n8,b,second\n11,c,leaf\n17,other,isolated\n"[..],
        &b"1,4\n1,8\n4,11\n8,11\n"[..],
    )
    .unwrap();
    assert_eq!(net.common(&["root"]), words(&["root", "a", "b", "c"]));
    assert_eq!(net.common(&["other"]), words(&["other"]));
}
#[test]
fn empty_query_has_no_vocabulary() {
    assert!(corpus().common(&[]).is_empty());
}
