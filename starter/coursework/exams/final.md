# Final · Data structures and software design

180 minutes · 100 points · Original assessment for the CS 61B Rust pathway.

Try the exam with just this sheet. Draw each step and write your proofs on paper. Use a scratch Rust project in your IDE for the code. You may use the standard library and assume the inputs meet the conditions in each question. Keep your first attempt for review.

## 1 · A sorted ring

14 points · 22 minutes

A ring has `head = 4`, capacity 6, length 5 and slots `[6, 8, 9, _, 1, 3]`. Read from the head and you'll find the items in sorted order.

Write `fn lower_bound_ring(slots: &[Option<i32>], head: usize, len: usize, target: i32) -> usize`. Return the first **logical index** whose value is at least the target, or `len` if no value qualifies. All active slots are occupied. The ring may be empty.

For target 7, list the logical middle indices you try. What stays true before every iteration? How much time does your search take?

## 2 · Sorting identities

18 points · 30 minutes

Each letter tells you when a record arrived. Sort `[(2,A), (1,B), (2,C), (1,D), (0,E)]` by number, preserving arrival order on ties.

1. Give the sorted records and each bucket's starting position for r = 3.
2. Write a stable counting sort from `&[(usize, char)]` to `Vec<(usize, char)>`. Assume every key lies in `0..r`, excluding r.
3. How much time and space are needed when r is much larger than n? Name a comparison sort that also preserves ties.

## 3 · Select and rank

18 points · 31 minutes

You have m distinct words with nonnegative counts. Choose up to k words with positive counts. Higher counts win. On ties, choose the alphabetically earlier word. Print the winners in alphabetical order.

1. For `[(oak,3), (ash,5), (fir,3), (elm,0), (yew,6)]`, show the output for k = 3 and k = 8.
2. For k ≥ 1, design an algorithm using O(m log(k+1) + k log(k+1)) comparisons and O(k) extra entries. Which candidate belongs at the heap root?
3. How does this rule differ from WordNet's special case for k = 0?

## 4 · A reproducible game

20 points · 36 minutes

Design a tile game in Rust. The same seed and commands must lead to the same state, even if you save and reload halfway through. Each legal move costs one. Click a walkable tile once to preview a shortest route. Click it again to follow that route.

1. Give the state and command types you need. How does drawing the screen borrow the state? What do you save, and when?
2. Describe how you reconstruct the route. What happens if the destination is unreachable?
3. Give three tests. Cover random events across a save, a route around an obstacle and the difference between the first and second clicks.

## 5 · Prefix-free compression

14 points · 26 minutes

A, B, C and D occur 8, 4, 2 and 1 times. Build a Huffman tree by merging the two smallest counts. Put the lighter child on the left. Use 0 for left and 1 for right.

1. List your merges and codes. Compare the total number of bits with a fixed-width code. Leave out the headers.
2. Decode `11010100` or point out the first place you can't continue.
3. How can the decoder tell that the input ended halfway through a code? How would you handle a file with only one distinct symbol?

## 6 · Cost, counterexamples, and evidence

16 points · 35 minutes

Review these three claims.

**a. “Inserting into a BST always takes logarithmic time.”** Find an order for n distinct keys that makes an ordinary BST grow as tall as possible. How many key comparisons does it take to build the tree?

**b. “A comparison sort can always finish in at most n comparisons.”** For five distinct keys, how many leaves does a decision tree need? Use that number to give a lower bound on the worst case.

**c. “My queue is faster. I timed it once on ten items.”** Design a better experiment. Separate queue work from allocation and input or output. What results would support a claim of amortized constant time? Why can't timing alone prove the claim?

## One week later

Give a four-vertex graph with road costs 1 and 5 where BFS takes fewer roads but pays more. How would you change the queue, the distance update and the rule for deciding that the destination's cost is final?

[Berkeley exam archive](https://sp26.datastructur.es/resources/exam-archive/)
