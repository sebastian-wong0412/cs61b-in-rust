# HW09 · Left-leaning red-black set

**Week 10 · About 2½ hours.** Remember the tall tree you got from sorted input in HW06? This time you'll keep the tree balanced. A red link tells you that two keys belong to the same 2–3 tree node. Check your drawings against the supplied validator after each insertion.

Open `coursework/assignments/hw09/src/lib.rs` in IDEA. Run `cargo test -p cs61b-hw09` at the course root. The starter checks the supplied validator. The second example is marked ignored until you implement insertion.

Before the rotations, try `let mut link = Some(Box::new(6)); let middle = link.take();` in a scratch program. What does each variable hold now?

1. Draw insertions 3, 1, 2 into a 2–3 tree. Draw the split into three ordinary binary nodes. Record the final root and children.
2. Draw 4 with right child 8. Put 6 to the left of 8. Rotate left at 4. Where did 6 go? Write both rotations. Each takes ownership of a subtree and returns its new root. Keep all the keys and give the new root the old root's incoming color. Test a case like this one where the middle subtree has a key.
3. Write `flip_colors`. Next, write a recursive helper that takes a `Link` and returns the updated subtree. When you reach an empty link, add a new node with a red link to it. If the key is already present, leave the set alone.
4. As each recursive call returns, check for a red link leaning right, two left red links in a row, then two red children. Use the rotation or color change for each case. Make the root black at the end. Explain the order with your drawing.
5. Enable the insertion example. Try keys in increasing order, then decreasing order. Try duplicates and alternate small and large keys. After each insertion, run the validator and compare the keys with a `BTreeSet`. Explain how the rules for red links and black height limit the height of the tree.

You only need insertion and membership tests. You can leave deletion for another day. [Berkeley HW09](https://sp26.datastructur.es/homeworks/hw09/)
