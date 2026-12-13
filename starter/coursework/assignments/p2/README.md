# P2 · ArrayDeque

A tram line starts admitting passengers at both ends. Repeatedly opening space at the front of a Vec would shift everyone. Use circular addressing so the physical slot of the first passenger can change while the logical order stays intact.

**Study budget** · 3 hours in Week 3 and 3 hours in Week 4

## Set up

In IDEA with Rust support, open the course Cargo workspace and find `coursework/assignments/p2`. Edit `src/lib.rs` there. From the repository root use `cargo test -p cs61b-p2` for starter smoke checks and `cargo test -p cs61b-p2 -- --ignored` to run the published exercise examples once you reach their milestones. Incomplete milestones deliberately panic or fail those examples. Add your own tests alongside them.

## One slot before eight · 15 minutes in week 3

Run [one_slot.rs](examples/one_slot.rs). Predict all three displayed values. Now replace the integer with `String::from("ticket")` and run again. The slot can lend or give up either kind of value. That is what the `T` in the supplied `ArrayDeque<T>` stands for: pick **one** element type when you create a deque. For your first test use only integers. Read `Option<T>` as “empty or holding one item.” You already saw both cases with integers in Chapter 1.

Implement `push_back` and `get` on an empty eight-slot ring first. Predict `get(0)` and `get(1)` after one insertion. Then add `pop_back` using the operation from the one-slot example. Only after those tests pass, introduce front operations and wraparound. Leave the iterator and formatting blocks for week 4.

## Where to pause

After steps 1–2, choose **Week 3 · Fixed-capacity ring** in the grader. It checks the back insertion, both ends, wraparound and a value that cannot be cloned. Stop there for the week. In week 4, do steps 3–5 and choose **Run all checks**. The full suite also exercises the eight-slot minimum, logical equality and exact display format.

## Work through the assignment

1. **Draw the representation.** Start with eight Option slots, head = 0 and len = 0. Define head as the physical position of the first logical element when len > 0. Disk-shaped drawings help: for capacity eight, head six and length four, logical entries occupy slots 6, 7, 0, 1. Document what head means for an empty deque.
2. **Fixed capacity.** Implement push_front, push_back, pop_front, pop_back and get. Empty removal and invalid get return None. Viewing borrows; removing transfers ownership. Logical index i maps to (head + i) modulo capacity after checking i < len. Write one test that wraps before resizing is introduced.
3. **Growing and shrinking.** When full, double before insertion. After a removal, if occupancy is at most one quarter and capacity exceeds eight, halve capacity, retaining a minimum of eight. Relocate live values in logical order using moves. Store the slots in Vec<Option<T>>; implement queue operations yourself. Only allocation and initialization of the backing slots may rely on Vec's growing mechanism.
4. **Traits and observation.** Examine the supplied iterator adapter. Explain why its output cannot outlive the deque. Implement logical equality across different head positions and Display as `[red, green]` or `[]`. Show a caller can push a non-Clone value and retrieve it without extra bounds.
5. **Amortization.** Record moves for pushes across capacities 8, 16 and 32. Explain why doubling at full and shrinking at one quarter avoids resize oscillation under alternating pushes and pops.

## Evidence of completion

Run the shared operation trace against VecDeque (the test-only reference). Write separate cases that force wrapped growth and shrink, remove the last element, and compare two equal deques with different physical layouts. To test your tests, temporarily introduce one off-by-one in the wrap calculation, run them, then undo that edit. End operations have amortized O(1) cost; indexed access is O(1).

[Berkeley source](https://sp26.datastructur.es/projects/proj2/)
