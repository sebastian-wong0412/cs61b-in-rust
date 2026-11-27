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
    pub fn root(&mut self, node: usize) -> usize {
        todo!("compressed root")
    }
    pub fn union(&mut self, a: usize, b: usize) -> bool {
        todo!("weighted merge")
    }
}

pub struct Percolation {
    side: usize,
    open: Vec<bool>,
    count: usize,
    // Add the connectivity state your design needs here.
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
        todo!("connect open neighbors")
    }
    pub fn is_full(&mut self, row: usize, col: usize) -> bool {
        todo!("connected to open top")
    }
    pub fn percolates(&mut self) -> bool {
        todo!("open top-to-bottom path")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
