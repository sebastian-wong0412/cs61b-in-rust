# Traversal, predecessors & DAGs

Open the root Cargo.toml in your Rust-capable IDE. Edit `coursework/labs/src/graph.rs`. Use `cargo check -p cs61b-labs` while working. Write local examples or unit tests beside the code.

## In the weekly study block

Trace the BFS queue on the diamond below. Circle the first predecessor of vertex 3. Keep this diagram for WordNet and P5C. The full implementation below is an optional programming lab. Its grader checks the entire implementation whenever you choose to attempt it.

## Predict before coding

Use adjacency lists [[1,2],[3],[3],[]]. Write the queue after every discovery in BFS from 0. Count the number of times 3 enters the queue.

## Implement

In graph.rs implement shortest_hops and topological_order. A path includes both endpoints. Return None for absent vertices or unreachable targets. Check an empty DAG, a disconnected DAG and a directed cycle. Break BFS ties in listed neighbour order. Any valid topological order is acceptable.

## Check by hand and in your IDE

0→3 yields [0,1,3]. 2→2 yields [2]. 3→0 yields None. Every edge u→v in a returned topological order must place u before v.

## Explain your result

Give time and auxiliary-space bounds in V and E. Why can a vertex safely be marked visited on first discovery in BFS?
