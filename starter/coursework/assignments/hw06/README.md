# HW06 · Build a map with a binary search tree

Suppose you change the definition of a word in a glossary. Should the number of words go up? In this assignment you'll build a map that handles both new words and edits to existing ones.

**Study budget** · 2 hours across Weeks 9–10

## Set up

Open `coursework/assignments/hw06/src/lib.rs` in your IDE. Use the Run button beside a test to try it. A test marked `#[ignore]` is skipped until you enable it. You can remove that line locally when you are ready to try the test.

To run the tests from the course folder, use `cargo test -p cs61b-hw06`. Add `-- --ignored` to run the skipped tests. You can also use **Open grader** on this page to check your saved code.

## From one link to two · 10 minutes

Draw a node with key 4. You're looking for 2. Which way do you go? Try it once with no left child and once with a left child holding 2.

You've seen these links before. In HW03 each node had a `next` link. Here it has two links, `left` and `right`. The starter's `K: Ord` means you can compare keys. Start by inserting one key into an empty map. See if you can find it before you try a larger tree.

## Work through the assignment

1. **Look up a key.** What must be true of every key in the left subtree? What about the right? Write `get(&K) -> Option<&V>`. Follow one path and return `None` if the key is missing, even in an empty tree.
2. **Insert or replace.** Compare keys with `Ord::cmp`. For a new key, make a node, increase `len` and return `None`. For an existing key, return the old value and leave `len` alone. You can do this without requiring `Clone`.
3. **List the keys and measure the height.** Return references to the keys in increasing order. Count height in nodes, with 0 for an empty tree. Insert `[4, 2, 6, 1, 3]`. You should get `[1, 2, 3, 4, 6]` and height 3. What changes if the input is already sorted?
4. From the repository root run `cargo run --release -p cs61b-hw06 --example heights`. The experiment inserts four sizes in ascending and reproducibly shuffled order and compares std BTreeMap and HashMap insertion times. Record n, height and observed timings. Explain which conclusions follow from height alone.

## Check your work

Try replacing a `String`, searching for a missing key and listing the keys of an empty tree. How long do lookup and insertion take in a tree of height h? Draw one input that gives height n. Compare it with a complete tree. We'll tackle balancing in HW09.

[Berkeley source](https://sp26.datastructur.es/homeworks/hw06/)
