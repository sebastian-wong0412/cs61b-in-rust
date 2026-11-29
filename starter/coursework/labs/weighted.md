# Shortest paths & spanning trees

Open the root Cargo.toml in your Rust-capable IDE. Edit `coursework/labs/src/weighted.rs`. Use `cargo check -p cs61b-labs` while working. Write local examples or unit tests beside the code.

## In the weekly study block

Trace the three weighted edges below. Mark the shortest-path tree and a minimum spanning tree on separate copies. The full implementation below is an optional programming lab. Its grader checks the entire implementation whenever you choose to attempt it.

## Predict before coding

Draw edges A–B 2, A–C 2, B–C 1 and an isolated D. Predict distances from A and whether a spanning tree on all four vertices exists.

## Implement

Implement the two functions in weighted.rs. Use Reverse and BinaryHeap for Dijkstra. Compute an MST with Kruskal and a fresh union-find (or Prim). Treat repeated undirected edges as independent candidates. Represent an unreachable distance as None.

## Check by hand and in your IDE

For A,B,C the costs from A are 0,2,2. MST total is 3. With isolated D the MST result is None. Also check equal weights and a zero-weight edge.

## Explain your result

Explain the invariant when settling a vertex. Compare V−1 accepted edges with the number of edges examined by Kruskal.
