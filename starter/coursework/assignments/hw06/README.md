# HW 06 · An ordered map from a binary search tree

A glossary editor expects a second definition for the same word to replace the first definition without increasing the word count. Build that mapping on boxed binary nodes and inspect how insertion order affects shape.

**Study budget** · 2 hours across Weeks 9–10

## Set up

In IDEA with Rust support, open the course Cargo workspace and find `coursework/assignments/hw06`. Edit `src/lib.rs` there. From the repository root use `cargo test -p cs61b-hw06` for starter smoke checks and `cargo test -p cs61b-hw06 -- --ignored` to run the published exercise examples once you reach their milestones. Incomplete milestones deliberately panic or fail those examples. Add your own tests alongside them.

## From one link to two · 10 minutes

Use integer keys and one-letter values on paper. For a node with key 4, a lookup for 2 follows its left link. Trace it once with the left link empty and once with a node there. In HW03 a node had one next link; here each child is the same familiar optional box. `K: Ord` in the supplied header says two keys can be compared. Start with an empty map, insert one key, then make lookup work on that root before descending or replacing a value.

## Work through the assignment

1. State the invariant on every key in each subtree, then implement `get(&K) -> Option<&V>`. Empty and absent keys have the same return value. Search follows one path.
2. Implement insert. A new key owns a fresh node and increments len; a repeated key replaces the value and returns the previous owned value. Use Ord::cmp. No Clone bounds are needed.
3. Collect borrowed keys in ascending order and calculate height in nodes. Insert [4, 2, 6, 1, 3] and verify the ascending sequence [1, 2, 3, 4, 6] with height three. Try those same keys already sorted.
4. From the repository root run `cargo run --release -p cs61b-hw06 --example heights`. The experiment inserts four sizes in ascending and reproducibly shuffled order and compares std BTreeMap and HashMap insertion times. Record n, height and observed timings. Explain which conclusions follow from height alone.

## Evidence of completion

Show a replacement with a non-Copy value, an absent key, and an empty traversal. Derive lookup and insertion in terms of height h. Identify an input where h = n and compare it with an ideal complete BST. Red-black balancing arrives in HW09.

[Berkeley source](https://sp26.datastructur.es/homeworks/hw06/)
