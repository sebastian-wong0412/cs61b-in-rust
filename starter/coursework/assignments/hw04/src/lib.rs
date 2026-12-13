use std::collections::HashMap;

pub type Link = Option<Box<Node>>;

#[derive(Debug, PartialEq, Eq)]
pub struct Node {
    pub value: i32,
    pub next: Link,
}

pub fn count(head: &Link, target: i32) -> usize {
    todo!("Count how many nodes hold the target")
}

pub fn clip_ends<T>(items: &mut Vec<T>) {
    todo!("Remove the first and last items, even if there are fewer than two")
}

pub fn letter_counts(text: &str) -> HashMap<char, usize> {
    todo!("Count each letter, keeping uppercase and lowercase separate")
}

pub fn double_nodes(head: &mut Link) {
    todo!("Double each value without changing the links")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore = "HW04: check after the timed attempt"]
    fn samples() {
        let mut scores = vec![2, 3, 4];
        clip_ends(&mut scores);
        assert_eq!(scores, [3]);
        assert_eq!(letter_counts("a A! a").get(&'a'), Some(&2));
        let mut list = Some(Box::new(Node {
            value: 4,
            next: None,
        }));
        double_nodes(&mut list);
        assert_eq!(count(&list, 8), 1);
    }
}
