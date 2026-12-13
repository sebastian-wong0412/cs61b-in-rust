use std::hash::{Hash, Hasher};
use student::ChainMap;
#[derive(PartialEq, Eq, Debug)]
struct Collision(u16);
impl Hash for Collision {
    fn hash<H: Hasher>(&self, h: &mut H) {
        0u8.hash(h);
    }
}
#[test]
fn collisions_survive_rehash() {
    let mut m = ChainMap::new();
    for i in 0..64 {
        assert_eq!(m.insert(Collision(i), i), None);
        assert!(4 * m.len() <= 3 * m.bucket_count());
    }
    for i in 0..64 {
        assert_eq!(m.get(&Collision(i)), Some(&i));
    }
    assert!(m.get(&Collision(100)).is_none());
}
#[test]
fn update_does_not_duplicate() {
    let mut m = ChainMap::new();
    m.insert(Collision(9), String::from("old"));
    assert_eq!(
        m.insert(Collision(9), "new".to_owned()).as_deref(),
        Some("old")
    );
    assert_eq!(m.len(), 1);
}
#[test]
fn clear_and_reuse() {
    let mut m = ChainMap::new();
    m.insert(2, 3);
    m.clear();
    assert!(m.is_empty());
    assert_eq!(m.get(&2), None);
    m.insert(5, 9);
    assert_eq!(m.get(&5), Some(&9));
}

#[test]
fn grow_from_one_bucket_and_retrieve_distinct_hashes() {
    use std::collections::hash_map::DefaultHasher;
    use std::hash::BuildHasherDefault;
    let mut map = ChainMap::with_hasher(1, BuildHasherDefault::<DefaultHasher>::default());
    for key in 0..12 {
        assert_eq!(map.insert(key, key + 10), None);
        assert!(4 * map.len() <= 3 * map.bucket_count());
        for prior in 0..=key {
            assert_eq!(map.get(&prior), Some(&(prior + 10)));
        }
    }
    assert_eq!(map.insert(3, 99), Some(13));
    assert_eq!(map.get(&3), Some(&99));
    assert_eq!(map.len(), 12);
}
