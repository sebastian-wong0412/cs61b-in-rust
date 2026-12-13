use student::*;
#[test]
fn clip_short_and_owned() {
    struct Ticket(i32);
    for n in 0..=4 {
        let mut v: Vec<_> = (0..n).map(Ticket).collect();
        clip_ends(&mut v);
        assert_eq!(
            v.into_iter().map(|x| x.0).collect::<Vec<_>>(),
            (1..n - 1).collect::<Vec<_>>()
        );
    }
}
#[test]
fn unicode_letters_only() {
    assert_eq!(
        letter_counts("Aé! A水3a")
            .into_iter()
            .collect::<std::collections::BTreeMap<_, _>>(),
        [('A', 2), ('a', 1), ('é', 1), ('水', 1)].into()
    );
}
#[test]
fn count_repeated_values_without_changing_nodes() {
    let mut h = None;
    for value in [2, 7, 2] {
        h = Some(Box::new(Node { value, next: h }));
    }
    assert_eq!(count(&h, 2), 2);
    assert_eq!(count(&h, 7), 1);
    assert_eq!(count(&h, 3), 0);
    assert_eq!(count(&None, 6), 0);
}
#[test]
fn double_each_node_in_place() {
    let mut h = Some(Box::new(Node {
        value: 3,
        next: Some(Box::new(Node {
            value: -1,
            next: None,
        })),
    }));
    let first = h.as_deref().unwrap() as *const Node;
    double_nodes(&mut h);
    let head = h.as_deref().unwrap();
    assert_eq!(head as *const Node, first);
    assert_eq!(head.value, 6);
    assert_eq!(head.next.as_ref().unwrap().value, -2);
    double_nodes(&mut None);
}
