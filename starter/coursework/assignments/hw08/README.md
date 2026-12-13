# HW08 · Hash maps

**Week 11 · 3 hours plus 30 minutes for the experiment.** What happens if two keys land in the same bucket? You'll store a list of pairs in each bucket. Your map owns the keys and values.

Open the course Cargo workspace in IDEA, then work in `coursework/assignments/hw08/src/lib.rs`. From the workspace root run `cargo test -p cs61b-hw08`. The constructor test runs immediately. Remove the ignore attribute from the update example when you reach milestone 2.

On paper, put `[(2, "elm"), (6, "ash")]` in one bucket. Look up 6, then 10. When can you stop in each search? Try updating a value in just one bucket before you work on resizing. If returning the old value is tricky, try `std::mem::replace` on one variable first.

1. Draw four buckets, with integer keys 1, 5 and 8 assigned by remainder modulo four. Show what changes after inserting 5 twice. The real program uses a hash builder. Use the supplied `bucket_for` in your code.
2. Implement `get` and `insert`. Missing keys return None. Inserting a distinct key consumes the key and value and increases len. Replacing an existing value returns ownership of the old value and preserves len.
3. After you add a new key, divide the number of entries by the bucket count. Keep this **load factor** at or below 0.75. Double the bucket count as many times as needed. Move the entries and keep the same hasher. Neither keys nor values should need `Clone`. Start with one bucket, insert twelve different keys, then look up all twelve.
4. The grader uses keys that all land in the same bucket. Draw that bucket after inserting three keys and updating the middle one. What should you find after a resize? You can try writing your own `Hash` implementation as an optional challenge.
5. After filling the starter, run `cargo run --release -p cs61b-hw08 --example measure -- 4096`, then repeat for several input sizes. Compare array buckets with linked buckets using a small second experiment in your notes. Record size, operation, bucket representation, elapsed time and an explanation of collisions. Keep key creation outside the timed block.

Finish with a two-sentence account of worst-case lookup and the conditions needed for expected constant-time lookup. Iteration and removal are extensions. [Berkeley HW08](https://sp26.datastructur.es/homeworks/hw08/)
