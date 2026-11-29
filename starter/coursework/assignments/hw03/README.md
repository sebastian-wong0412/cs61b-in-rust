# HW 03 · Updating a singly owned list

An IntList holds the sequence 5 → 7 → 9. After adding three you want 8 → 10 → 12. One caller needs the existing nodes updated; another needs both sequences to remain available. The two callers require different Rust APIs.

**Study budget** · 90 minutes in Week 5

## Set up

In IDEA with Rust support, open the course Cargo workspace and find `coursework/assignments/hw03`. Edit `src/lib.rs` there. From the repository root use `cargo test -p cs61b-hw03` for starter smoke checks and `cargo test -p cs61b-hw03 -- --ignored` to run the published exercise examples once you reach their milestones. Incomplete milestones deliberately panic or fail those examples. Add your own tests alongside them.

## One node before recursion

Run `from_slice(&[5])` with the debugger. Open the first node, read its integer, then inspect its empty tail. Repeat for `[5, 7]`. For one node, what must an in-place increment change? For two nodes, which part is the same task on a shorter list? Use the supplied node type throughout.

## Work through the assignment

1. Draw the type `Option<Box<Node>>` for an empty list, one node and two nodes. Label every owning edge. Build the supplied fixture with `from_slice` and inspect it in the debugger.
2. Implement `add_in_place` recursively with no node allocations. Empty input is a valid base case. Inputs and increments used in this exercise stay in the i32 range.
3. Implement `added_copy` through a shared borrow. Allocate exactly one node per source node and preserve the source. Change the source after making the copy and check that the copy is independent.
4. Investigate `count_matches` on [1, 2, 1]. Place a conditional breakpoint at the first matching node and inspect its remaining tail. Identify the branch that prevents a later match from being visited. Fix it and repeat on a list with no matches.

## Evidence of completion

Submit both implementations, your debugger observation and tests for empty, singleton and repeated values. In a sentence distinguish heap allocation count, recursive call-stack depth, and running time for the two update strategies.

[Berkeley source](https://sp26.datastructur.es/homeworks/hw03/)
