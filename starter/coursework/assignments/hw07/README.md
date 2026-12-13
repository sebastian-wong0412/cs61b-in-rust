# HW07 · Practice for Midterm II

**Week 16 · 65 minutes.** Work on paper and use a scratch project in your IDE for the Rust code. Save your first attempt so you can see what changed when you try again.

## 1 · Amortized moves (10 minutes)

Start with an empty array that holds one item. Double its capacity whenever the next append won't fit. Count one write for the new item and one for each old item you move. How many writes do nine appends take? Bound the total for n appends. Why can one append cost much more than the average?

## 2 · Choose an index (10 minutes)

You need a dictionary that lets you replace a definition, look up one word and list all entries between two words in order, including both endpoints. Which Rust collection would you use? Write signatures for both queries.

When would you prefer a hash table? When would you prefer a trie? If n keys share m buckets and n/m stays small, what else must you assume to expect a short search?

## 3 · Reachability and shortest paths (15 minutes)

Draw directed edges `S→A=5, S→B=2, B→A=1, A→T=1, B→T=6`. Which vertices can S reach? Find a route to T with the fewest edges, then one with the lowest cost. Show each distance that improves as you run Dijkstra's algorithm.

Could union-find answer directed reachability questions here? Give a pair of vertices that explains your answer.

## 4 · Find the structural bug (10 minutes)

A programmer inserts 1, 2, 3 into an ordinary BST and observes that inorder traversal is sorted. They conclude it is balanced. Draw its shape and give its height in edges. Draw a valid left-leaning red-black tree on the same keys and name a structural test that can fail even when inorder remains sorted.

## 5 · Restore a path (20 minutes)

Write `fn restore(parent: &[Option<usize>], start: usize, end: usize) -> Option<Vec<usize>>`. Follow the parents back from `end` and return a path from `start` to `end` that includes both endpoints. Return `None` if either argument is out of bounds or the chain never reaches `start`. You may assume the stored parents are valid and there are no cycles.

Try `[None, Some(0), Some(0), Some(2), None]`. Keep `start = 0` and test `end = 3`, `end = 4` and `end = start`.

[Rust midterm 2](../../exams/midterm-2.md) · [Berkeley exam archive](https://sp26.datastructur.es/resources/exam-archive/)
