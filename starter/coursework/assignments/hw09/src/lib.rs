use std::cmp::Ordering;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Color {
    Red,
    Black,
}

pub type Link<T> = Option<Box<Node<T>>>;

#[derive(Debug)]
pub struct Node<T> {
    pub key: T,
    pub color: Color,
    pub left: Link<T>,
    pub right: Link<T>,
}

impl<T> Node<T> {
    pub fn red(key: T) -> Box<Self> {
        Box::new(Self {
            key,
            color: Color::Red,
            left: None,
            right: None,
        })
    }
}

pub struct RedBlackSet<T> {
    pub root: Link<T>,
}

impl<T: Ord> RedBlackSet<T> {
    pub fn new() -> Self {
        Self { root: None }
    }

    pub fn contains(&self, key: &T) -> bool {
        let mut cursor = self.root.as_deref();
        while let Some(node) = cursor {
            cursor = match key.cmp(&node.key) {
                Ordering::Less => node.left.as_deref(),
                Ordering::Greater => node.right.as_deref(),
                Ordering::Equal => return true,
            };
        }
        false
    }

    pub fn insert(&mut self, _key: T) {
        todo!("Try root.take() before inserting, then make the new root black")
    }

    /// Rotate left when the right child is red. Return the new root.
    pub fn rotate_left(_root: Box<Node<T>>) -> Box<Node<T>> {
        todo!("Move the right child up and preserve the middle subtree")
    }
    pub fn rotate_right(_root: Box<Node<T>>) -> Box<Node<T>> {
        todo!("Move the left child up and preserve the middle subtree")
    }
    pub fn flip_colors(_root: &mut Node<T>) {
        todo!("Flip the colors of the parent and both children")
    }
}

/// Return the black height, counting the empty leaf as height zero.
pub fn validate<T: Ord>(tree: &RedBlackSet<T>) -> Result<usize, &'static str> {
    fn visit<'a, T: Ord>(
        link: &'a Link<T>,
        low: Option<&'a T>,
        high: Option<&'a T>,
        red_parent: bool,
    ) -> Result<usize, &'static str> {
        let Some(n) = link else { return Ok(0) };
        if low.is_some_and(|k| n.key <= *k) || high.is_some_and(|k| n.key >= *k) {
            return Err("search order or duplicate key");
        }
        let red = n.color == Color::Red;
        if red && red_parent {
            return Err("consecutive red links");
        }
        if n.right.as_ref().is_some_and(|r| r.color == Color::Red) {
            return Err("right red link");
        }
        let l = visit(&n.left, low, Some(&n.key), red)?;
        let r = visit(&n.right, Some(&n.key), high, red)?;
        if l != r {
            return Err("unequal black height");
        }
        Ok(l + usize::from(!red))
    }
    if tree.root.as_ref().is_some_and(|n| n.color == Color::Red) {
        return Err("red root");
    }
    visit(&tree.root, None, None, false)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn validator_recognizes_an_empty_tree_and_a_bad_root() {
        let mut tree = RedBlackSet::new();
        assert_eq!(validate(&tree), Ok(0));
        tree.root = Some(Node::red(3));
        assert_eq!(validate(&tree), Err("red root"));
    }
    #[test]
    #[ignore = "enable after implementing insertion"]
    fn repairs_each_prefix() {
        let mut tree = RedBlackSet::new();
        for key in [3, 1, 2, 5, 4, 4] {
            tree.insert(key);
            assert!(tree.contains(&key));
            assert!(validate(&tree).is_ok());
        }
    }
}
