# HW 01 · First build, first repair

A delivery bot measures the distance between two integer positions. A teammate reports that a journey from 2 to 7 has distance zero. Reproduce their observation, repair the function in Rust, and leave another developer enough evidence to trust the change.

**Study budget** · 45 minutes in Week 1

## Set up

In IDEA with Rust support, open the course Cargo workspace and find `coursework/assignments/hw01`. Edit `src/lib.rs` there. From the repository root use `cargo test -p cs61b-hw01` for starter smoke checks and `cargo test -p cs61b-hw01 -- --ignored` to run the published exercise examples once you reach their milestones. Incomplete milestones deliberately panic or fail those examples. Add your own tests alongside them.

## Work through the assignment

1. In IDEA, find the test named `descending_coordinates`, predict its result and run it. Use the terminal to repeat it with `cargo test -p cs61b-hw01 descending_coordinates`.
2. Run the ignored ascending test. Write down the two numbers in the assertion failure and the source line where they differ. Set a breakpoint inside `distance`. Step through both input orders and inspect the signed intermediate value.
3. Implement the mathematical contract for **all** i32 coordinates. The answer is an unsigned distance. Reversing the endpoints must preserve it. Equal endpoints produce zero; the endpoints i32::MIN and i32::MAX have distance u32::MAX.
4. Add tests for equality, reversed signs, and the extreme endpoints. Keep the repair and regression tests in your editable coursework folder. If you cloned with Git, run `git check-ignore coursework/assignments/hw01/src/lib.rs` from the root to confirm the work stays local.

## Evidence of completion

Run the original and new tests. Explain why both `(b - a).abs() as u32` and a saturating subtraction break part of this contract. Record the exact command you used to rerun only the regression in your local notes.

[Berkeley source](https://sp26.datastructur.es/homeworks/hw01/)
