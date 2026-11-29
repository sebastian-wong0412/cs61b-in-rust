# HW09 · Left-leaning red-black set

Week 10, about 2½ hours after the BST exercise. A red link joins two keys in the same conceptual 2–3 tree node. This assignment makes that correspondence visible after every insertion. Use the supplied validator to check your drawings.

Open `coursework/assignments/hw09/src/lib.rs` in IDEA. Run `cargo test -p cs61b-hw09` at the course root. The starter checks the supplied validator. The second example is marked ignored until you implement insertion.

1. Draw insertions 3, 1, 2 into a 2–3 tree. Draw the split into three ordinary binary nodes. Record the final root and children.
2. Before rotating, run a scratch example with `let mut link = Some(Box::new(6)); let middle = link.take();`. Inspect both variables. Now draw 4 with right child 8 and middle subtree 6. Label the single destination for each of those three keys after a left rotation. Write rotations taking ownership of a subtree and returning its new root. Preserve every key and the former root's incoming color. Transfer the middle subtree even when it is nonempty. Write a test specifically for it.
3. Implement color flipping. Build a recursive helper that accepts a Link and returns a new subtree. Insert a new key at an empty link with a red incoming link. Equal keys leave the set unchanged.
4. Repair a right-leaning red link, a consecutive left red pair, and two red children on the return path. Paint the final root black. Explain the order using the drawing you made.
5. Enable the insertion example. Test increasing, decreasing, duplicate and alternating keys; check the validator after every prefix. Compare membership with BTreeSet over the same keys. Write a short explanation of how equal black heights and the red-link constraints bound tree height.

The interface only requires insertion and membership. Deletion is outside this lab. [Berkeley HW09](https://sp26.datastructur.es/homeworks/hw09/)
