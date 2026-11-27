use cs61b_hw08::ChainMap;
use std::collections::HashMap;
use std::hint::black_box;
use std::time::Instant;

fn main() {
    let amount = std::env::args()
        .nth(1)
        .and_then(|s| s.parse::<usize>().ok())
        .unwrap_or(2048);
    let keys: Vec<_> = (0..amount).map(|i| format!("word-{i}")).collect();
    let mut chained = ChainMap::new();
    let start = Instant::now();
    for (i, key) in keys.iter().enumerate() {
        black_box(chained.insert(key, i));
    }
    let chained_time = start.elapsed();
    let mut standard = HashMap::new();
    let start = Instant::now();
    for (i, key) in keys.iter().enumerate() {
        black_box(standard.insert(key, i));
    }
    println!(
        "{amount} distinct insertions; chained: {chained_time:?}; standard: {:?}",
        start.elapsed()
    );
}
