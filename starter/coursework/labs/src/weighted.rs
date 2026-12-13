/// Directed edges (destination, nonnegative weight). All distances fit in u64.
pub fn distances(_graph: &[Vec<(usize, u32)>], _source: usize) -> Vec<Option<u64>> {
    todo!("Try the shortest known route first and skip outdated distances")
}

/// Undirected edges (a, b, weight). Return None when no spanning tree exists.
/// Empty and one-vertex graphs have cost zero. Vertex IDs are valid.
pub fn spanning_cost(_vertices: usize, _edges: &[(usize, usize, u32)]) -> Option<u64> {
    todo!("Find the cheapest way to connect every vertex")
}
