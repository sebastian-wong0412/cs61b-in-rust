# Traversal, predecessors & DAGs

Do the paper exercise during your weekly study block. You can stop there. The coding exercise is optional, and the grader checks the code only.

## Start on paper

Draw the arrows in the example. Circle the first vertex that leads you to 3. Keep this drawing for WordNet and P5C.

## Try this example

Each list in `[[1,2], [3], [3], []]` gives one vertex's outgoing neighbors. Start BFS at 0 and draw the queue after each discovery. How many times does 3 enter the queue?

## Optional Rust exercise

Open `coursework/labs/src/graph.rs` in your IDE. Add your own tests in that file. To check that the code compiles, use `cargo check -p cs61b-labs` from the course folder.

Write `shortest_hops` and `topological_order`. A path includes both endpoints. Visit neighbors in the order given to break ties. Return `None` if an endpoint is missing or the target can't be reached. For the ordering, try an empty graph, a disconnected graph with no cycles and a graph with a directed cycle. Any valid topological order is fine.

## Check your answer

From 0 to 3, expect `[0, 1, 3]`. From 2 to itself, expect `[2]`. From 3 to 0, expect `None`. In a topological order, check that u comes before v for every arrow u → v.

## How much work did you do?

With V vertices and E edges, how much time and extra space do you need? Why is it safe for BFS to mark a vertex the first time it finds it?
