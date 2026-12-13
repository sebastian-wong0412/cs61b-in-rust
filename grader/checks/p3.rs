use student::{Percolation, UnionFind};
#[test]
fn weighted_membership() {
    let mut u = UnionFind::new(6);
    u.union(2, 3);
    u.union(0, 1);
    u.union(3, 0);
    assert_eq!(u.root(1), u.root(2));
    assert_ne!(u.root(4), u.root(3));
}
#[test]
fn singleton_and_idempotence() {
    let mut p = Percolation::new(1);
    assert!(!p.percolates());
    p.open(0, 0);
    p.open(0, 0);
    assert_eq!(p.open_count(), 1);
    assert!(p.is_full(0, 0) && p.percolates());
}
#[test]
fn backwash_and_diagonals() {
    let mut p = Percolation::new(3);
    p.open(0, 0);
    p.open(1, 1);
    p.open(2, 2);
    assert!(!p.percolates());
    p.open(1, 0);
    p.open(2, 0);
    assert!(p.percolates());
    assert!(!p.is_full(2, 2));
}

#[test]
fn open_count_and_neighbors() {
    let mut grid = Percolation::new(3);
    for (row, col) in [(0, 1), (1, 1), (1, 1)] {
        grid.open(row, col);
    }
    assert_eq!(grid.open_count(), 2);
    assert!(grid.is_open(0, 1) && grid.is_open(1, 1));
    assert!(!grid.is_open(1, 0));
}
#[test]
fn full_component_connects_in_either_opening_order() {
    let mut grid = Percolation::new(4);
    for (row, col) in [(3, 2), (2, 2), (2, 1), (1, 1)] {
        grid.open(row, col);
    }
    assert!(!grid.is_full(3, 2));
    grid.open(0, 1);
    assert!(grid.is_full(3, 2));
    assert!(grid.percolates());
    assert!(!grid.is_full(3, 1));
}
