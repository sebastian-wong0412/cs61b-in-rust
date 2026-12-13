# HW03 · Change a list or make a copy?

Start with `5 → 7 → 9`. Add 3 to every number. Both functions you write will give you `8 → 10 → 12`. The difference is what happens to the original list. Which function would you use if you needed to keep both lists?

**Study budget** · 90 minutes in Week 5

## Set up

Open `coursework/assignments/hw03/src/lib.rs` in your IDE. Use the Run button beside a test to try it. A test marked `#[ignore]` is skipped until you enable it. You can remove that line locally when you are ready to try the test.

To run the tests from the course folder, use `cargo test -p cs61b-hw03`. Add `-- --ignored` to run the skipped tests. You can also use **Open grader** on this page to check your saved code.

## One node before recursion

Run `from_slice(&[5])` with the debugger. Open the first node, read its integer, then inspect its empty tail. Repeat for `[5, 7]`. For one node, what must an in-place increment change? For two nodes, which part is the same task on a shorter list? Use the supplied node type throughout.

## Work through the assignment

1. Draw an empty list, a one-node list and a two-node list. Label each `Option<Box<Node>>` with `None` or `Some`. Which box owns each node? Compare your drawing with `from_slice` in the debugger.
2. Write `add_in_place` recursively. Change the values in the existing nodes without allocating any new ones. What should happen when you reach `None`? You can assume each sum fits in an `i32`.
3. Write `added_copy`. Borrow the input and build a new list with one new node for each old node. Check that the original values haven't changed. Then edit the original. Does the copy still have the same values?
4. Try `count_matches` on `[1, 2, 1]` with target 1. Set a conditional breakpoint where a node matches. What remains of the list the first time you stop? Does your program ever reach the other 1? Repair the bug and try a target that doesn't occur.

## Check your work

Test both functions on an empty list, one node and repeated numbers. Save a note about the bug you found. For each function, how many nodes did you allocate, how many calls were on the stack at once, and how long did it take for n nodes?

[Berkeley source](https://sp26.datastructur.es/homeworks/hw03/)
