# HW10 · Final review studio

Week 22 · 80 minutes · Original cumulative review companion to Berkeley SP26. Solve all six prompts and keep your written answers in your local coursework folder. Use an IDEA scratch crate for code and paper for traces. Keep one mistaken prediction to revisit next week.

## 1 · Borrow or move (10 minutes)

A stack stores owned strings. Implement `fn peek(v: &[String]) -> Option<&str>` and `fn take(v: &mut Vec<String>) -> Option<String>` at its back. Give a test that verifies an independently owned result after take. How could you check the absence of cloning for a nonempty popped string? Which result allows immediate mutation of the original vector?

## 2 · From graph to game (20 minutes)

A 3×4 map has rows `S..#`, `.#..`, `...T`. Dots, S and T are walkable with unit edge costs. Inspect right, down, left, up neighbors in that order. Use (row,column) with (0,0) at the top left. Give the target distance and first-discovered shortest path. A saved game stores only the seed and avatar position even though doors open and enemies move using random draws. Construct two states this format conflates. Propose a deterministic alternative.

## 3 · Two ranking rules (15 minutes)

Synset reachability has produced candidate sets A={moth, bee, ant}, B={bee, ant, owl}. Interval counts are moth=90, bee=3, ant=0, owl=7. For P4, give alphabetic results for [A,B] with k=0,1,5. How would k=1 change if ant occurred 11 times in the interval? Specify the ordering of intersection, counting, ranking and display.

## 4 · Sorting under constraints (15 minutes)

Sort one million records by increasing unsigned 16-bit ID, preserving arrival order for equal IDs. Compare stable mergesort and two-pass byte-wise LSD radix sort in time and extra space. For intuition, give the two outputs from stable decimal units and tens passes on [32a,21a,32b,11a]. Identify a setting favoring comparison sorting.

## 5 · Encoding and framing (10 minutes)

For an alphabet with weights 1,1,2,4, show a valid Huffman merge sequence and total weighted data length. Compare the number of data bits with a fixed-width code. Why does a one-symbol file need an explicit length or an alternative framing convention?

## 6 · Test two representations (10 minutes)

Choose the array and arena deque or full-sort and bounded-heap Top-k. State common behavior and a reference oracle. Give a short adversarial input and expected output. Identify a representation invariant or cost claim that differential testing alone cannot establish.

[Rust final](../../exams/final.md) · [Berkeley exam archive](https://sp26.datastructur.es/resources/exam-archive/)
