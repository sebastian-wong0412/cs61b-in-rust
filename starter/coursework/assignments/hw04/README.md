# HW04 · Four short coding problems

Give yourself 40 minutes for these four functions and five more minutes to run your own tests. These are local practice problems based on the topics in Berkeley's timed exercise.

**Study budget** · 45 minutes in Week 7 plus 10 minutes of review

## Set up

Open `coursework/assignments/hw04/src/lib.rs` in your IDE. Use the Run button beside a test to try it. A test marked `#[ignore]` is skipped until you enable it. You can remove that line locally when you are ready to try the test.

To run the tests from the course folder, use `cargo test -p cs61b-hw04`. Add `-- --ignored` to run the skipped tests. You can also use **Open grader** on this page to check your saved code.

## What each function should do

1. In `count`, return the number of times the target appears. For `2 → 7 → 2` with target 2, return 2. An empty list gives 0. Leave the list unchanged.
2. In `clip_ends`, remove the first and last items from a vector. For example, `[A, B, C, D]` becomes `[B, C]`. A vector with zero, one or two items should end up empty. Your code must work even if the items can't be cloned.
3. In `letter_counts`, visit each `char` and count it in a `HashMap` if `is_alphabetic()` is true. In `"a A! a"`, lowercase a occurs twice and uppercase A once. Ignore spaces, punctuation and other nonletters. Only include letters you saw.
4. In `double_nodes`, double the integer in each existing node. Keep every link in place. An empty list is valid. Assume the results fit in `i32`.

## When time is up

Write down what you expect from each example before running it. Add one boundary case per function. Give yourself one point each for the usual case, the boundary case and correct ownership, up to 12 total. Pick one mistake and try a similar input next week.

[Berkeley source](https://sp26.datastructur.es/homeworks/hw04/)
