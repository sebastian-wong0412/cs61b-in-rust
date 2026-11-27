use student::sort::*;
#[test]
fn stable_tagged_keys() {
    let mut a = [(2, 'x'), (0, 'a'), (2, 'y'), (0, 'b')];
    insertion_sort(&mut a);
    assert_eq!(a, [(0, 'a'), (0, 'b'), (2, 'x'), (2, 'y')]);
}
#[test]
fn partition_preserves_multiset() {
    for p in [-1, 2, 9] {
        let mut a = [3, 2, 4, 2, 1];
        let (lo, hi) = partition(&mut a, p);
        assert!(lo <= hi && hi <= a.len());
        assert!(
            a[..lo].iter().all(|&x| x < p)
                && a[lo..hi].iter().all(|&x| x == p)
                && a[hi..].iter().all(|&x| x > p)
        );
        a.sort();
        assert_eq!(a, [1, 2, 2, 3, 4]);
    }
}
#[test]
fn repeated_and_empty_keys() {
    for mut a in [vec![], vec![2; 40], vec![4, 2, -3, 9, 2, 6]] {
        let mut expected = a.clone();
        expected.sort();
        quicksort(&mut a);
        assert_eq!(a, expected);
    }
}
