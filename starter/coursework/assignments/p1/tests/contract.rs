use cs61b_p1::LinkedDeque;

#[derive(Debug, PartialEq)]
struct Ticket(&'static str);

#[test]
fn empty_length() {
    let q: LinkedDeque<Ticket> = LinkedDeque::new();
    assert_eq!(q.len(), 0);
    assert!(q.is_empty());
}

#[test]
#[ignore = "deque contract: enable after end operations"]
fn owns_non_clone_values() {
    let mut q = LinkedDeque::new();
    q.push_back(Ticket("B"));
    q.push_front(Ticket("A"));
    assert_eq!(q.get(0), Some(&Ticket("A")));
    assert_eq!(q.front(), Some(&Ticket("A")));
    assert_eq!(q.back(), Some(&Ticket("B")));
    assert_eq!(q.pop_back(), Some(Ticket("B")));
    assert_eq!(q.pop_front(), Some(Ticket("A")));
    assert_eq!(q.pop_front(), None);
    assert!(q.is_empty());
}

#[test]
#[ignore = "deque contract: full mixed trace"]
fn agrees_with_a_model() {
    use std::collections::VecDeque;
    let mut q = LinkedDeque::new();
    let mut model = VecDeque::new();
    for i in 0..40 {
        q.push_back(i);
        model.push_back(i);
    }
    for _ in 0..27 {
        assert_eq!(q.pop_front(), model.pop_front());
    }
    for i in 40..96 {
        if i % 3 == 0 {
            q.push_front(i);
            model.push_front(i);
        } else {
            q.push_back(i);
            model.push_back(i);
        }
    }
    assert!(q.iter().eq(model.iter()));
    while let Some(want) = model.pop_back() {
        assert_eq!(q.pop_back(), Some(want));
    }
    assert_eq!(q.pop_back(), None);
}
