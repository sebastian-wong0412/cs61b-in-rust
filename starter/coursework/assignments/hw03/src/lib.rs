pub type Link = Option<Box<Node>>;

#[derive(Debug, PartialEq, Eq)]
pub struct Node {
    pub value: i32,
    pub next: Link,
}

pub fn from_slice(values: &[i32]) -> Link {
    let mut head = None;
    for &value in values.iter().rev() {
        head = Some(Box::new(Node { value, next: head }));
    }
    head
}

pub fn add_in_place(head: &mut Link, delta: i32) {
    todo!("Add delta to each existing node using recursion")
}

pub fn added_copy(head: &Link, delta: i32) -> Link {
    todo!("Build a new list with delta added to each value")
}

/// In Milestone 3, set a conditional breakpoint to find the counting bug.
pub fn count_matches(head: &Link, target: i32) -> usize {
    match head {
        None => 0,
        Some(node) if node.value == target => 1,
        Some(node) => count_matches(&node.next, target),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fixture_order() {
        let list = from_slice(&[5, 7]);
        assert_eq!(list.unwrap().next.unwrap().value, 7);
    }

    #[test]
    #[ignore = "HW03: updates and independence"]
    fn two_kinds_of_update() {
        let mut original = from_slice(&[2, 4]);
        let copy = added_copy(&original, 3);
        assert_eq!(original, from_slice(&[2, 4]));
        add_in_place(&mut original, -1);
        assert_eq!(copy, from_slice(&[5, 7]));
        assert_eq!(original, from_slice(&[1, 3]));
    }

    #[test]
    #[ignore = "HW03: debugger investigation"]
    fn repeated_matches() {
        assert_eq!(count_matches(&from_slice(&[1, 2, 1]), 1), 2);
    }
}
