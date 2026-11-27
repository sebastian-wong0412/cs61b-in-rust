# HW 02 · Strings, ownership and slices

A small text formatter needs four transformations. Decide which functions borrow a sequence, which produce new owned values and which mutate the existing storage. If the first three are already familiar, spend your time on Unicode and non-Copy values.

**Study budget** · 60 minutes in Week 1

## Set up

In IDEA with Rust support, open the course Cargo workspace and find `coursework/assignments/hw02`. Edit `src/lib.rs` there. From the repository root use `cargo test -p cs61b-hw02` for starter smoke checks and `cargo test -p cs61b-hw02 -- --ignored` to run the published exercise examples once you reach their milestones. Incomplete milestones deliberately panic or fail those examples. Add your own tests alongside them.

## Work through the assignment

1. Build the five-row star triangle. Generalize it to `star_triangle(rows)`, returning one through `rows` asterisks per line, separated by newline characters. Zero rows returns an empty string; the final line has no trailing newline.
2. Implement `indexed_chars`. Positions count Unicode scalar values starting at zero. For “é🦀” return the two pairs (0, 'é') and (1, '🦀'). Compare these positions with the byte offsets from `char_indices`.
3. Implement `double_up`. For the borrowed input [A, B] return [A, A, B, B]. Use it on owned String values and keep the input usable afterward. Explain why your signature has a Clone bound.
4. Implement `scale_in_place` over a mutable slice, doubling each value. Pass only the middle three values of a five-element array and verify both ends remain unchanged. The caller supplies values whose doubles fit in i32.

## Evidence of completion

Test zero and one row, ASCII and multi-byte characters, empty and nonempty slices. State what each API owns when it returns. Challenge: write a second duplication function that returns references and specify how long the duplicated views remain valid.

[Berkeley source](https://sp26.datastructur.es/homeworks/hw02/)
