# HW07 · Midterm 2 retrieval practice

Week 16 · 65 minutes · Original replacement for the review listed on Gradescope. Work on paper and in a local Rust scratch crate in IDEA. Keep your first attempt for a second pass.

## 1 · Amortized moves (10 minutes)

A buffer begins empty at capacity 1 and doubles when full. Each append costs one write plus one write for each migrated element. Find the exact number of writes for nine consecutive appends. Bound the writes for n appends. Compare the cost of a particular resize with the amortized cost of an append.

## 2 · Choose an index (10 minutes)

A dictionary must support replacement by key, ordered enumeration of an inclusive range and exact lookup. Choose a Rust collection and signatures for the two queries. Name one workload favoring a hash table and one favoring a trie. For n entries distributed among m buckets, what assumption supports a constant expected scan when n/m stays bounded?

## 3 · Reachability and shortest paths (15 minutes)

Directed edges are S→A=5, S→B=2, B→A=1, A→T=1, B→T=6. Give the reachable vertices from S, a minimum-edge-count path to T and the minimum-weight path. Trace successful distance updates in Dijkstra. Can union-find answer directed reachability on this graph? Justify with an ordered pair.

## 4 · Find the structural bug (10 minutes)

A programmer inserts 1, 2, 3 into an ordinary BST and observes that inorder traversal is sorted. They conclude it is balanced. Draw its shape and give its height in edges. Draw a valid left-leaning red-black tree on the same keys and name a structural test that can fail even when inorder remains sorted.

## 5 · Restore a path (20 minutes)

Implement `fn restore(parent: &[Option<usize>], start: usize, end: usize) -> Option<Vec<usize>>`. Every recorded parent is in bounds and the predecessor forest has no cycles. Return an inclusive path or None when the arguments are out of bounds or the chain never reaches start. For parents [None,Some(0),Some(0),Some(2),None], test end=3, end=4 and end=start.

[Rust midterm 2](../../exams/midterm-2.md) · [Berkeley exam archive](https://sp26.datastructur.es/resources/exam-archive/)
