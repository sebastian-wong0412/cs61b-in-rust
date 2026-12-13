# HW10 · Practice for the final

**Week 22 · 80 minutes.** Try all six questions. Write your answers on paper or in your coursework folder. Save your first attempt for review.

## 1 · Borrow or move (10 minutes)

Use the back of a vector of strings as the top of a stack. Write `fn peek(v: &[String]) -> Option<&str>` and `fn take(v: &mut Vec<String>) -> Option<String>`.

Test that the string you take still works after the vector is gone. How could you check whether taking a nonempty string copied its text? Which result can you keep using while you change the vector?

## 2 · From graph to game (20 minutes)

Draw this map. The top left is `(0, 0)`, with row first and column second.

```text
S..#
.#..
...T
```

You can walk on dots, S and T. Every step costs one. Check neighbors in the order right, down, left, up. What's the distance from S to T? Which shortest route does BFS discover first?

Now suppose doors can open and enemies move at random. Give two different game states that would look identical in a save file containing only the seed and avatar position. How would you change the file so play can resume exactly?

## 3 · Two ranking rules (15 minutes)

A search gives you the word sets `A = {moth, bee, ant}` and `B = {bee, ant, owl}`. The counts are moth 90, bee 3, ant 0 and owl 7. What should P4 display for a query using both sets with k equal to 0, 1 and 5? What if ant's count changes to 11 and k is 1? Explain when you intersect, count, rank and alphabetize.

## 4 · Sorting under constraints (15 minutes)

Sort one million records by increasing `u16` ID. Ties must keep their arrival order. Compare the time and extra space for stable merge sort and LSD radix sort with two byte passes. When might you prefer a comparison sort?

For a smaller example, use decimal digits. Start with `[32a, 21a, 32b, 11a]`. The letters identify the records. Show the order after sorting by ones, then after sorting by tens.

## 5 · Encoding and framing (10 minutes)

For an alphabet with weights 1,1,2,4, show a valid Huffman merge sequence and total weighted data length. Compare the number of data bits with a fixed-width code. Why does a one-symbol file need an explicit length or an alternative framing convention?

## 6 · Test two representations (10 minutes)

Compare either the two deques or the two ways of selecting the top k words. What should both versions do? Which implementation would you trust as a reference? Give an input that might expose a bug and write the expected output. Even if both produce that output, what rule about storage or running time still needs a separate check?

[Rust final](../../exams/final.md) · [Berkeley exam archive](https://sp26.datastructur.es/resources/exam-archive/)
