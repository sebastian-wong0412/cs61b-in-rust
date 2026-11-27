# HW 04 · Local timed coding rehearsal

Set a 40-minute timer for four short contracts, then use five minutes for your own regression tests. These are original local counterparts to the four named SP26 practice tasks. Hidden campus prompts and scoring are replaced by an inspectable self-check.

**Study budget** · 45 minutes in Week 7 plus 10 minutes of review

## Set up

In IDEA with Rust support, open the course Cargo workspace and find `coursework/assignments/hw04`. Edit `src/lib.rs` there. From the repository root use `cargo test -p cs61b-hw04` for starter smoke checks and `cargo test -p cs61b-hw04 -- --ignored` to run the published exercise examples once you reach their milestones. Incomplete milestones deliberately panic or fail those examples. Add your own tests alongside them.

## Work through the assignment

1. **Count.** Return how many list values equal the target. Empty input gives zero. For 2 → 7 → 2 and target 2 the answer is two. Traverse without modifying nodes.
2. **Clip ends.** Mutate a Vec by dropping its first and last elements. [A, B, C, D] becomes [B, C]. Lengths 0, 1 and 2 all finish empty. Support elements that do not implement Clone.
3. **Letter count.** Count Unicode alphabetic scalar values in a HashMap. Keep case distinctions and ignore nonletters. “a A! a” yields two lowercase a values and one uppercase A. Missing letters have no entry.
4. **IntList double.** Multiply each stored integer by two in place, keeping the topology identical. Assume arithmetic fits in i32. A None link is valid.

## Evidence of completion

Before running the provided examples, write down four predictions and add one independent edge test per task. Self-score one point each for contract, edge behavior and correct ownership on each task (12 total). Record the missed contract and retry a variant a week later.

[Berkeley source](https://sp26.datastructur.es/homeworks/hw04/)
