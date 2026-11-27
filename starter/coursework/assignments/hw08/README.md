# HW08 · Hash maps

Build a separate-chaining map that owns its keys and values. Learn how a constant-time average depends on both the hash function and the load. Budget 3 hours for the core assignment in week 11 and 30 minutes for the measurement.

Open the course Cargo workspace in IDEA, then work in `coursework/assignments/hw08/src/lib.rs`. From the workspace root run `cargo test -p cs61b-hw08`. The constructor test runs immediately. Remove the ignore attribute from the update example when you reach milestone 2.

1. Draw four buckets, with integer keys 1, 5 and 8 assigned by remainder modulo four. Show what changes after inserting 5 twice. The real program uses a hash builder. Use the supplied `bucket_for` in your code.
2. Implement `get` and `insert`. Missing keys return None. Inserting a distinct key consumes the key and value and increases len. Replacing an existing value returns ownership of the old value and preserves len.
3. Keep the load at most 0.75 after each insertion of a distinct key. Double the bucket count as often as necessary. Move entries during rehashing. Keep the original hasher and avoid requiring either type to implement Clone. Add a test with one initial bucket and twelve distinct keys; read back every value after growth.
4. Build a collision key with derived Eq and a Hash implementation that feeds the same byte into every hasher. Verify that three different keys survive updates, growth and clear. Explain which property of hashing still holds.
5. After filling the starter, run `cargo run --release -p cs61b-hw08 --example measure -- 4096`, then repeat for several input sizes. Compare array buckets with linked buckets using a small second experiment in your notes. Record size, operation, bucket representation, elapsed time and an explanation of collisions. Keep key creation outside the timed block.

Finish with a two-sentence account of worst-case lookup and the conditions needed for expected constant-time lookup. Iteration and removal are extensions. [Berkeley HW08](https://sp26.datastructur.es/homeworks/hw08/)
