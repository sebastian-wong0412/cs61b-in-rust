use student::*;
#[test]
fn clip_short_and_owned() {
    for n in 0..=4 {
        let mut v: Vec<_> = (0..n).map(Box::new).collect();
        clip_ends(&mut v);
        assert_eq!(
            v.into_iter().map(|x| *x).collect::<Vec<_>>(),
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
fn double_and_count() {
    let mut h = Some(Box::new(Node {
        value: 3,
        next: Some(Box::new(Node {
            value: 3,
            next: None,
        })),
    }));
    double_nodes(&mut h);
    assert_eq!(count(&h, 6), 2);
    assert_eq!(count(&h, 3), 0);
    assert_eq!(count(&None, 6), 0);
}
