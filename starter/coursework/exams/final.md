# Final · Data structures and software design

180 minutes · 100 points · Original assessment for the CS 61B Rust pathway.

Use this sheet by itself. Write traces and proofs on paper. Write the programming tasks in a local Rust scratch crate in IDEA, using the standard library. Inputs satisfy the stated preconditions. Keep your first attempt for comparison when reviewing.

## 1 · A sorted ring

14 points · 22 minutes

A ring with head=4, capacity=6, length=5 has slots `[6,8,9,_,1,3]`. The logical order is sorted. Implement `fn lower_bound_ring(slots: &[Option<i32>], head: usize, len: usize, target: i32) -> usize` returning the first logical index whose value is ≥ target, or len. Active slots are always occupied; empty input is valid. Trace the logical midpoints for target 7. Give a loop invariant and a time bound.

## 2 · Sorting identities

18 points · 30 minutes

Records `[(2,A),(1,B),(2,C),(1,D),(0,E)]` have insertion-order labels. Give stable ascending output. Implement a stable counting sort for keys `0..r` (exclusive upper bound r) with input `&[(usize,char)]` and output `Vec<(usize,char)>`. Assume valid keys. Show the bucket start offsets for the example with r=3. Explain time and memory when r≫n, and specify a comparison-based alternative that preserves the identity order.

## 3 · Select and rank

18 points · 31 minutes

A query returns m distinct candidate words, each paired with a nonnegative integer interval count. Return up to k words of positive count. Rank by count descending, breaking ties alphabetically ascending; display winners alphabetically. For `[(oak,3),(ash,5),(fir,3),(elm,0),(yew,6)]`, give answers for k=3 and k=8. Specify an O(m log(k+1)+k log(k+1)) comparison algorithm for k≥1, with O(k) auxiliary entries; state exactly which candidate belongs at the heap root. Distinguish this API from WordNet's special k=0 rule.

## 4 · A reproducible game

20 points · 36 minutes

Design the core of a small Rust tile game. A seed plus command sequence must determine its state; splitting a sequence across save/load must yield the same state. Valid moves have unit cost. A first click should preview a shortest route to a walkable target; a second click on the same target should move the avatar along that preview. Give minimal state and command types, how rendering borrows state, and your save boundary. Specify shortest-route reconstruction including an unreachable target. Design three tests that would catch real errors: a replay test covering random events, a routing test, and a two-click interaction test.

## 5 · Prefix-free compression

14 points · 26 minutes

Distinct symbols A,B,C,D occur 8,4,2,1 times. Build a Huffman tree by merging minimum frequencies. Put the smaller-frequency child on the left, with bit 0 on a left edge. List merges, codes, weighted data length and fixed-width data length (exclude headers). Decode `11010100` or identify the earliest invalid condition. Specify how a decoder detects truncated input ending inside a code and how a format can handle a file containing a single symbol.

## 6 · Cost, counterexamples, and evidence

16 points · 35 minutes

Three proposals need review. (a) 'A BST always gives logarithmic insertion.' Supply an adversarial input of n distinct keys and the total comparison count when building an ordinary BST. (b) 'A comparison sort can always identify a distinct-key order in at most n comparisons.' For n=5, derive an explicit decision-tree lower bound. (c) A project claims a new queue is faster after one timed run on 10 items. Design an experiment separating algorithmic work from allocator/I/O costs and state which outcomes support an amortized-constant queue claim. Explain why an empirical result alone is insufficient.

## One week later

Replace the unit-cost game map with roads of lengths 1 and 5. Give a four-vertex counterexample where BFS returns more cost despite fewer steps. Describe the change to the frontier, distance update and final-route condition.

[Berkeley exam archive](https://sp26.datastructur.es/resources/exam-archive/)
