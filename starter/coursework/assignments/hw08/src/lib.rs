use std::collections::hash_map::RandomState;
use std::hash::{BuildHasher, Hash};

/// Separate chaining. Empty buckets exist even when the map contains no entries.
pub struct ChainMap<K, V, S = RandomState> {
    buckets: Vec<Vec<(K, V)>>,
    entries: usize,
    builder: S,
}

impl<K: Eq + Hash, V> ChainMap<K, V> {
    pub fn new() -> Self {
        Self::with_hasher(16, RandomState::new())
    }
}

impl<K: Eq + Hash, V, S: BuildHasher> ChainMap<K, V, S> {
    pub fn with_hasher(count: usize, builder: S) -> Self {
        Self {
            buckets: (0..count.max(1)).map(|_| Vec::new()).collect(),
            entries: 0,
            builder,
        }
    }

    pub fn len(&self) -> usize {
        self.entries
    }

    pub fn is_empty(&self) -> bool {
        self.entries == 0
    }

    pub fn bucket_count(&self) -> usize {
        self.buckets.len()
    }

    pub fn bucket_for(&self, key: &K) -> usize {
        (self.builder.hash_one(key) % self.bucket_count() as u64) as usize
    }

    pub fn get(&self, _key: &K) -> Option<&V> {
        todo!("Search only the selected bucket")
    }

    pub fn insert(&mut self, _key: K, _value: V) -> Option<V> {
        todo!("Replace an old value or insert a new key; consider the new load")
    }

    pub fn clear(&mut self) {
        for bucket in &mut self.buckets {
            bucket.clear();
        }
        self.entries = 0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn constructor_always_has_a_bucket() {
        let map = ChainMap::<String, String>::with_hasher(0, RandomState::new());
        assert_eq!(map.len(), 0);
        assert!(map.bucket_for(&"tea".into()) < map.bucket_count());
    }

    #[test]
    #[ignore = "enable after implementing insert and get"]
    fn an_update_returns_the_old_value() {
        let mut map = ChainMap::new();
        assert_eq!(map.insert("tea", String::from("old")), None);
        assert_eq!(
            map.insert("tea", String::from("new")),
            Some(String::from("old"))
        );
        assert_eq!(map.len(), 1);
        assert_eq!(map.get(&"tea").map(String::as_str), Some("new"));
    }
}
