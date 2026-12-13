# Shortest paths & spanning trees

Do the paper exercise during your weekly study block. You can stop there. The coding exercise is optional, and the grader checks the code only.

## Start on paper

Draw two copies of the triangle below. Mark the shortest routes from A on one. On the other, mark the cheapest way to connect A, B and C.

## Try this example

Draw roads A–B costing 2, A–C costing 2 and B–C costing 1. Add D with no roads. What is the distance from A to each town? Can a tree connect all four?

## Optional Rust exercise

Open `coursework/labs/src/weighted.rs` in your IDE. Add your own tests in that file. To check that the code compiles, use `cargo check -p cs61b-labs` from the course folder.

Write both functions. Use `BinaryHeap` with `Reverse` for Dijkstra. For the minimum spanning tree, use Kruskal with a new union-find or use Prim. If two roads share their endpoints, consider both. Use `None` for a town you can't reach.

## Check your answer

From A the distances to A, B and C are 0, 2 and 2. Connecting just those towns costs 3. With D included, the spanning tree result is `None`. Also try ties and a road that costs zero.

## How much work did you do?

When can Dijkstra be sure a distance won't improve? Kruskal keeps V − 1 edges in a connected graph. Can it examine more than that?
