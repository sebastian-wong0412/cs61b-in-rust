# HW01 · Why does the trip home have a different length?

A robot travels from 7 to 2. Our program says it went 5 units. On the way back, the same program says it went 0 units! Let's find out why.

**Study budget** · 45 minutes in Week 1

## Set up

Open `coursework/assignments/hw01/src/lib.rs` in your IDE. Use the Run button beside a test to try it. A test marked `#[ignore]` is skipped until you enable it. You can remove that line locally when you are ready to try the test.

To run the tests from the course folder, use `cargo test -p cs61b-hw01`. Add `-- --ignored` to run the skipped tests. You can also use **Open grader** on this page to check your saved code.

## Try both directions

1. Find `descending_coordinates`. What do you expect `distance(7, 2)` to return? Run just that test. The command for running it on its own is `cargo test -p cs61b-hw01 descending_coordinates`.
2. Enable `ascending_coordinates` and run it. Read the two numbers in the failure message. Which one did your code return? Set a breakpoint in `distance` and step through both calls. What happens to the signed difference before the conversion to `u32`?
3. Fix `distance`. It should return the distance between **any** two `i32` positions as a `u32`. Swapping the positions must give the same answer.
4. Add tests for equal positions, positions on opposite sides of zero and the two ends of the `i32` range. If you cloned the course, `git check-ignore coursework/assignments/hw01/src/lib.rs` should print the path. That means Git will leave your solution out of commits.

## Did you fix both bugs?

Run both original tests and your new ones. Try the smallest and largest possible inputs together. Why might `(b - a).abs() as u32` fail before the cast? What information can saturating subtraction lose? Save the command for rerunning the test that caught the bug.

[Berkeley source](https://sp26.datastructur.es/homeworks/hw01/)
