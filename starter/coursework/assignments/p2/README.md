# P2 · ArrayDeque

Imagine a line where people can join or leave at either end. If you store the first person at index 0, adding someone at the front means moving everybody else. Can you change where the line starts instead? That's the idea you'll use to build an `ArrayDeque`.

**Study budget** · 3 hours in Week 3 and 3 hours in Week 4

## Set up

Open `coursework/assignments/p2/src/lib.rs` in your IDE. Use the Run button beside a test to try it. A test marked `#[ignore]` is skipped until you enable it. You can remove that line locally when you are ready to try the test.

To run the tests from the course folder, use `cargo test -p cs61b-p2`. Add `-- --ignored` to run the skipped tests. You can also use **Open grader** on this page to check your saved code.

## One slot before eight · 15 minutes in week 3

Look at [one_slot.rs](examples/one_slot.rs). Predict the three values it will print, then run it. Replace the integer with `String::from("ticket")` and try again. What stayed the same?

The `T` in `ArrayDeque<T>` stands for one type you pick when you create a deque. Start with `i32`. A slot holds either `Some(number)` or `None`. That's all you need to know about `Option<T>` for your first test.

Implement `push_back` and `get` on an empty eight-slot ring first. Predict `get(0)` and `get(1)` after one insertion. Then add `pop_back` using the operation from the one-slot example. Only after those tests pass, introduce front operations and wraparound. Leave the iterator and formatting blocks for week 4.

## Where to pause

After steps 1–2, choose **Week 3 · Fixed-capacity ring** in the grader. It checks the back insertion, both ends, wraparound and a value that cannot be cloned. Stop there for the week. In week 4, do steps 3–5 and choose **Run all checks**. The full suite also exercises the eight-slot minimum, logical equality and exact display format.

## Work through the assignment

1. **Draw eight slots.** Start with `head = 0` and `len = 0`. Each slot starts empty. Once there are items, `head` tells you where the first one lives. With `head = 6` and `len = 4`, the items occupy slots 6, 7, 0 and 1. Decide what `head` means when the deque is empty and write it down.
2. **Keep the capacity fixed.** Write `push_front`, `push_back`, `pop_front`, `pop_back` and `get`. A lookup borrows an item. A pop gives the caller the item. Return `None` for an invalid index or a pop on an empty deque. Check that `i < len` before using `(head + i) % capacity`. Test a wraparound without growing the array.
3. **Grow and shrink.** Double the capacity before adding to a full deque. After a removal, halve the capacity if at most a quarter of the slots are occupied and the capacity exceeds eight. Never shrink below eight. Move the items in the order a caller sees them. Use a `Vec<Option<T>>` to allocate and initialize the slots. Implement the deque operations yourself.
4. **Compare and print.** Build the same sequence at two different head positions. The deques should compare equal. Implement `Display` so the examples print as `[red, green]` and `[]`. Look at the supplied iterator. Why can't you keep using its references after you drop the deque? Test a value that you can't clone.
5. **Count the moves.** Record how many old items you move as you grow through capacities 8, 16 and 32. Why doesn't alternating one push and one pop make the array grow and shrink on every turn?

## Evidence of completion

In your tests, compare your results with `VecDeque`. Include a wrapped array that grows and shrinks, a pop that empties the deque and equal deques with different layouts. Try introducing a one-slot error in your wrap calculation. Did a test catch it? Undo the change.

Looking up an item should take O(1) time. Adding or removing at either end should take amortized O(1) time.

[Berkeley source](https://sp26.datastructur.es/projects/proj2/)
