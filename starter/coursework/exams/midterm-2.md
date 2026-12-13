# Midterm 2 · Trees, graphs, and indices

120 minutes · 100 points · Original assessment for the CS 61B Rust pathway.

Try the exam with just this sheet. Draw each step and write your proofs on paper. Use a scratch Rust project in your IDE for the code. You may use the standard library and assume the inputs meet the conditions in each question. Keep your first attempt for review.

## 1 · Connectivity with weights

16 points · 18 minutes

Draw eight separate sites, 0 through 7. Join `(0,1), (2,3), (4,5), (6,7), (2,0), (6,4), (4,0)` in order. Attach the smaller tree to the larger. For equal sizes, the smaller root number wins. Skip compression during the joins.

1. Write the final parent array and follow the path from 7 to its root.
2. Apply full path compression along that path and show the new array.
3. Prove a logarithmic bound on the height before compression.

## 2 · A balanced index

20 points · 23 minutes

Insert 10, 20 and 30 into an empty left-leaning red-black tree. Apply repairs in this order. Rotate left if the right link is red and the left is black. Rotate right for two consecutive left red links. Flip colors if both children are red. Make the root black.

Draw the root and link colors after each insertion. Add 25 and draw the tree again. Which keys do you compare with 24 when you look for it? State two rules about red links and the rule about black height that keeps the tree short.

## 3 · Building two kinds of index

20 points · 24 minutes

Each log entry has an ASCII tag and a year. You need to find an exact tag, list entries over an inclusive range of years in order and suggest completions for a prefix.

1. Choose Rust types for the indexes. Where will you store the strings, and who owns them?
2. Two different tags land in one bucket. Explain how separate chaining handles lookup, growth and moving entries when the bucket count changes.
3. A trie contains `car, cap, cat, dog`. List the completions for `ca` in alphabetical order. Where should the search for completions begin?

## 4 · Paths versus cables

22 points · 28 minutes

Draw the undirected graph `AB=4, AC=2, BC=1, BD=5, CD=8, CE=10, DE=2`.

1. Run Dijkstra from A. Show each distance that improves and the final parent edges. How would your Rust code recognize an outdated heap entry?
2. Run Kruskal. List the edges you keep and their total weight.
3. Draw a different graph with three vertices where a path in a minimum spanning tree costs more than the shortest path between the same endpoints.

## 5 · Multiple roots, one BFS

22 points · 27 minutes

Write `fn levels(graph: &[Vec<usize>], roots: &[usize]) -> Vec<Option<usize>>`. For each vertex, return the fewest directed edges from any starting vertex, or `None` if no start can reach it. All indices are valid. A start can appear twice.

Use a queue. Show what happens for `graph = [[2], [2,3], [4], [4], [], []]` and `roots = [1, 0, 1]`. Give the running time in terms of vertices, edges and the length of the input list of roots. What work might you repeat if you wait until removing a vertex from the queue to record its distance?

## One week later

Draw an undirected graph where following only edges to larger vertex IDs breaks BFS from several starting points. Show the distances with and without the restriction. Which paths did the faulty search miss?

[Berkeley exam archive](https://sp26.datastructur.es/resources/exam-archive/)
