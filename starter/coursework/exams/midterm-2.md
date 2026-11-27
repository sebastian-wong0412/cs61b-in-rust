# Midterm 2 · Trees, graphs, and indices

120 minutes · 100 points · Original assessment for the CS 61B Rust pathway.

Use this sheet by itself. Write traces and proofs on paper. Write the programming tasks in a local Rust scratch crate in IDEA, using the standard library. Inputs satisfy the stated preconditions. Keep your first attempt for comparison when reviewing.

## 1 · Connectivity with weights

16 points · 18 minutes

Eight isolated sites are numbered 0 through 7. Apply weighted union by size in order: (0,1), (2,3), (4,5), (6,7), (2,0), (6,4), (4,0). On ties use the smaller-numbered root. Do not compress paths during union. Give the final parent array, trace find(7), then apply full path compression along that trace and show the new array. Prove a logarithmic height bound before compression.

## 2 · A balanced index

20 points · 23 minutes

Insert keys 10, 20, 30 into an initially empty left-leaning red-black tree. Use canonical insertion rules in order: rotate left on red right and black left, rotate right on consecutive left reds, flip colors on two red children, blacken the root. Show the root and colored edges after each insertion. Insert 25 and show the resulting shape. A probe for 24 visits which keys? State two red-link invariants and the path condition that bounds height.

## 3 · Building two kinds of index

20 points · 24 minutes

A log line has an ASCII tag and year. Design a store answering exact tag lookup, inclusive year-range enumeration in increasing year order, and prefix suggestions. Choose structures and Rust types, noting ownership. Suppose two distinct tags hash into the same bucket; describe equality, growth and rehashing in a separate-chaining implementation. For the prefix 'ca', a char trie contains `car, cap, cat, dog`; give the output in lexicographic order and state where an implementation should begin traversal.

## 4 · Paths versus cables

22 points · 28 minutes

Undirected edges are AB=4, AC=2, BC=1, BD=5, CD=8, CE=10, DE=2. Use Dijkstra from A. Show successful relaxations and final parent edges. Using Kruskal, list accepted edges with total weight. For a different graph where an MST path is longer than a shortest path, provide an explicit three-vertex weighted counterexample. Explain the heap stale-entry check used by a Rust implementation.

## 5 · Multiple roots, one BFS

22 points · 27 minutes

Implement `fn levels(graph: &[Vec<usize>], roots: &[usize]) -> Vec<Option<usize>>`. Return each vertex's minimum number of directed edges from any root; duplicate roots are allowed, indices valid. Use a queue. Trace it for `graph=[[2],[2,3],[4],[4],[],[]]` and roots `[1,0,1]`. State work in terms of vertices, edges and input roots. Explain why assigning distance only on dequeue can repeat work.

## One week later

Give a single undirected graph where multi-source BFS changes if one accidentally follows only increasing vertex IDs. Show the two sets of distances, then explain which invariant the filter breaks.

[Berkeley exam archive](https://sp26.datastructur.es/resources/exam-archive/)
