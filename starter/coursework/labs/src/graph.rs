/// All neighbour IDs are valid indices. Preserve adjacency order to break ties.
pub fn shortest_hops(_adjacency: &[Vec<usize>], _start: usize, _end: usize) -> Option<Vec<usize>> {
    todo!("Record predecessors during BFS")
}

/// Return None if the directed graph contains a cycle.
pub fn topological_order(_adjacency: &[Vec<usize>]) -> Option<Vec<usize>> {
    todo!("Track unexplored dependencies or DFS colours")
}
