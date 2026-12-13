type Link<K, V> = Option<Box<Node<K, V>>>;

struct Node<K, V> {
    key: K,
    value: V,
    left: Link<K, V>,
    right: Link<K, V>,
}

pub struct BstMap<K, V> {
    root: Link<K, V>,
    len: usize,
}

impl<K: Ord, V> BstMap<K, V> {
    pub fn new() -> Self {
        Self { root: None, len: 0 }
    }
    pub fn len(&self) -> usize {
        self.len
    }
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }
    pub fn get(&self, key: &K) -> Option<&V> {
        todo!("Borrow the value for this key or return None")
    }
    pub fn insert(&mut self, key: K, value: V) -> Option<V> {
        todo!("Insert the key and return its previous value, if any")
    }
    /// Count nodes on the longest path. An empty tree has height 0, a single node has height 1.
    pub fn height(&self) -> usize {
        todo!("Find the height of the tree")
    }
    pub fn keys_in_order(&self) -> Vec<&K> {
        todo!("Return references to the keys from smallest to largest")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn starts_empty() {
        assert!(BstMap::<String, usize>::new().is_empty());
    }

    #[test]
    #[ignore = "HW06: insertion"]
    fn replaces_owned_value() {
        let mut map = BstMap::new();
        assert_eq!(map.insert(2, String::from("old")), None);
        map.insert(1, String::new());
        map.insert(3, String::new());
        assert_eq!(map.insert(2, String::from("new")).as_deref(), Some("old"));
        assert_eq!(map.len(), 3);
        assert_eq!(map.get(&2).map(String::as_str), Some("new"));
        assert_eq!(map.keys_in_order(), vec![&1, &2, &3]);
        assert_eq!(map.height(), 2);
    }
}
