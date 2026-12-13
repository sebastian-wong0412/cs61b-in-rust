# P1 · LinkedListDeque

You already built a deque in P2. Could you make the same tests pass if you replaced the circular array with linked nodes? The caller should still be able to add and remove items at either end.

**Study budget** · 4 hours in Week 6

## Set up

Open `coursework/assignments/p1/src/lib.rs` in your IDE. Use the Run button beside a test to try it. A test marked `#[ignore]` is skipped until you enable it. You can remove that line locally when you are ready to try the test.

To run the tests from the course folder, use `cargo test -p cs61b-p1`. Add `-- --ignored` to run the skipped tests. You can also use **Open grader** on this page to check your saved code.

## From a ring slot to a link · 15 minutes

Draw two nodes, A and B. Put A in slot 0 and B in slot 1. Draw an arrow each way. Remove A, then add C at the back. Which slot can you reuse? Which node comes first now?

The starter gives you `allocate` to find a slot and `release` to return one. You update the links, the head, the tail and the length. Start with a single integer. Add it, take it back out and check both ends before you try two nodes.

## Repair one edge at a time

Suppose you're looking at A and want to edit B. Copy B's slot number into a local variable first. Once you're done reading A, you can borrow B to change it. Try this smaller example in a scratch program.

```rust
fn main() {
    let mut links = [Some(1_usize), None];
    let neighbor = links[0].unwrap();
    links[neighbor] = Some(0);
    assert_eq!(links, [Some(1), Some(0)]);
}
```

In the real deque the forward and backward links are separate fields. Draw the two arrows before touching either field. Which one must disappear when a node becomes the new head?

## Work through the assignment

1. **Draw the empty and one-item cases.** Where do `head` and `tail` point? For every arrow from A to B, check that B points back to A. Starting at the head, you should visit each live node exactly once and count `len` items. Every empty slot must appear exactly once on the free list.
2. **Add and remove items at both ends.** Call `allocate` when you add a node and `release` when you remove one. Fix the neighboring links. Give the removed value back to the caller. Use safe Rust and keep the code usable with types that implement neither `Copy` nor `Clone`.
3. **Find an item.** Write `get` with a loop and `get_recursive` with recursion. Both return `None` past the end. Then complete the iterator. It should remember the next slot and borrow each value. Visiting n items should take Θ(n) time.
4. **Check the order.** Try `push_back(A)`, `push_back(B)`, `pop_front()` and `push_back(C)`. C may now be in slot 0 and B in slot 1. A caller should see B, C. Write a test that fails if you visit the slots in numerical order.
5. **Check the links.** Write a helper just for tests that checks the rules from step 1 after each operation. Go from one item to zero several times. Which operations can grow a vector? Which steps always take a fixed amount of work?

## Evidence of completion

Run the same sequence of operations on P1 and P2. Alternate ends while keeping only a few items in the deque. Check that the number of slots used never exceeds the largest number of items you held at once. Compare the work needed to look up the middle item. Where does each deque use extra space?

[Berkeley source](https://sp26.datastructur.es/projects/proj1/)
