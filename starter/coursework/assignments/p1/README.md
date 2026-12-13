# P1 · LinkedListDeque

The tram operator wants the same deque contract backed by nodes. The container owns a pool of slots. Each live node stores two optional slot numbers; each available slot can be reused. The slot number is a link inside the container and never escapes to a caller.

**Study budget** · 4 hours in Week 6

## Set up

In IDEA with Rust support, open the course Cargo workspace and find `coursework/assignments/p1`. Edit `src/lib.rs` there. From the repository root use `cargo test -p cs61b-p1` for starter smoke checks and `cargo test -p cs61b-p1 -- --ignored` to run the published exercise examples once you reach their milestones. Incomplete milestones deliberately panic or fail those examples. Add your own tests alongside them.

## From a ring slot to a link · 15 minutes

Start with an empty deque of integers. Allocate A, then B. On paper write the two slot IDs and draw one arrow in each direction. Now remove A and allocate C. Which slot number is reused? Which live node should the head name? The starter provides `allocate` and `release`, including the free-list bookkeeping. Your endpoint methods decide which neighbor links, head, tail and length must change. Implement a singleton insertion/removal pair before handling two nodes. The iterator type and its lifetime annotations are provided; its remaining job is to follow one arrow per step.

## Repair one edge at a time

In a two-node chain, save the neighbor's slot number in a local variable. Finish inspecting the first slot before borrowing its neighbor mutably. Practice that sequence on a tiny row in a scratch program.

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

1. **Choose invariants.** Write down what must hold for empty and singleton deques. For a live link a.next = b, b.prev must identify a. Every live slot is reachable from head exactly once, len counts live nodes, and each unoccupied slot belongs to the free list exactly once.
2. **Own and connect nodes.** Use the supplied allocator to obtain a slot. Implement both insertions and removals. Popping transfers ownership of the value out of the removed node. Repair adjacent links and call the supplied release helper to recycle the slot. Keep student API bounds free of Copy and Clone. Build the operations with safe Rust.
3. **Expose views.** Implement get iteratively and get_recursive recursively, returning None past the end. Complete the borrowed iterator so visiting n nodes takes Θ(n) time. Copy the cursor (a slot number) rather than copying the stored value.
4. **Compare representations.** Trace push_back(A), push_back(B), pop_front(), push_back(C). Slot zero may now store C after slot one stores B. Show that the logical order is still B, C. Write an independent test that catches iteration by physical slot order.
5. **Check the links.** Add a test-only invariant checker; run it after every operation in your own trace, including repeated transitions from singleton to empty. Explain which endpoint operations can grow a Vec and which work is strictly bounded per operation.

## Evidence of completion

Pass the same published end-operation trace used for P2. Add an alternating front/back stress case with a small maximum length; show allocated slot count stays bounded by the peak number of simultaneous nodes. Contrast borrowed lookup costs with P2 and account for node links, empty slots, capacity slack and the free list.

[Berkeley source](https://sp26.datastructur.es/projects/proj1/)
