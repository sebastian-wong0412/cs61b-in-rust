pub struct UnionFind {
    parent: Vec<usize>,
    size: Vec<usize>,
}

impl UnionFind {
    pub fn new(n: usize) -> Self {
        Self {
            parent: (0..n).collect(),
            size: vec![1; n],
        }
    }
    pub fn root(&mut self, mut node: usize) -> usize {
        while self.parent[node] != node {
            let parent = self.parent[node];
            self.parent[node] = self.parent[parent];
            node = self.parent[node];
        }
        node
    }
    pub fn union(&mut self, a: usize, b: usize) -> bool {
        let mut large = self.root(a);
        let mut small = self.root(b);
        if large == small {
            return false;
        }
        if self.size[large] < self.size[small] {
            std::mem::swap(&mut large, &mut small);
        }
        self.parent[small] = large;
        self.size[large] += self.size[small];
        true
    }
}

pub struct Percolation {
    side: usize,
    open: Vec<bool>,
    count: usize,
    // Choose how to track which open squares are connected.
}

impl Percolation {
    pub fn new(side: usize) -> Self {
        assert!(side > 0, "empty grid");
        Self {
            side,
            open: vec![false; side * side],
            count: 0,
        }
    }
    pub fn open_count(&self) -> usize {
        self.count
    }
    pub fn is_open(&self, row: usize, col: usize) -> bool {
        assert!(row < self.side && col < self.side);
        self.open[row * self.side + col]
    }
    pub fn open(&mut self, row: usize, col: usize) {
        todo!("Connect this square to its open neighbors")
    }
    pub fn is_full(&mut self, row: usize, col: usize) -> bool {
        todo!("Can water reach this square from the top row?")
    }
    pub fn percolates(&mut self) -> bool {
        todo!("Can water reach the bottom row from the top?")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn joining_components() {
        let mut sets = UnionFind::new(4);
        assert!(sets.union(0, 1));
        assert!(sets.union(2, 3));
        assert!(sets.union(0, 2));
        assert_eq!(sets.root(1), sets.root(3));
        assert!(!sets.union(0, 2));
    }

    #[test]
    fn closed_grid() {
        let grid = Percolation::new(3);
        assert_eq!(grid.open_count(), 0);
        assert!(!grid.is_open(0, 0));
    }

    #[test]
    #[ignore = "P3: backwash regression"]
    fn bottom_is_not_automatically_full() {
        let mut grid = Percolation::new(3);
        for row in 0..3 {
            grid.open(row, 0);
        }
        grid.open(2, 2);
        assert!(grid.percolates());
        assert!(!grid.is_full(2, 2));
        assert_eq!(grid.open_count(), 4);
    }
}
