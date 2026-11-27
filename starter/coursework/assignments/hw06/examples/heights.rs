use cs61b_hw06::BstMap;
use std::collections::{BTreeMap, HashMap};
use std::time::Instant;

fn run(label: &str, keys: &[usize]) {
    let mut tree = BstMap::new();
    let start = Instant::now();
    for &key in keys {
        tree.insert(key, key);
    }
    let student = start.elapsed();
    let start = Instant::now();
    let reference: BTreeMap<_, _> =
        keys.iter()
            .map(|&key| (key, key))
            .fold(BTreeMap::new(), |mut m, (k, v)| {
                m.insert(k, v);
                m
            });
    let balanced = start.elapsed();
    let start = Instant::now();
    let mut hashed = HashMap::new();
    for &key in keys {
        hashed.insert(key, key);
    }
    let hash_time = start.elapsed();
    assert_eq!(tree.len(), reference.len());
    assert_eq!(tree.len(), hashed.len());
    println!(
        "{label}: n={} height={} student={student:?} BTreeMap={balanced:?} HashMap={hash_time:?}",
        keys.len(),
        tree.height()
    );
}

fn main() {
    for n in [50, 100, 200, 400] {
        let mut keys: Vec<_> = (0..n).collect();
        run("ordered", &keys);
        let mut seed = 13_u64;
        for i in (1..keys.len()).rev() {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            keys.swap(i, ((seed >> 32) as usize) % (i + 1));
        }
        run("shuffled", &keys);
    }
}
