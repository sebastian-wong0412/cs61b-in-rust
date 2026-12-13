use student::{Counts, NGrams};
fn corpus() -> NGrams {
    NGrams::read(
        &b"oak\t2000\t0\noak\t2002\t6\nelm\t2002\t4\n"[..],
        &b"2000,10\n2001,20\n2002,50\n"[..],
    )
    .expect("valid sparse corpus")
}
#[test]
fn gaps_and_inclusive_ranges() {
    let n = corpus();
    assert_eq!(
        n.counts("oak", 2000, 2002),
        Counts::from([(2000, 0), (2002, 6)])
    );
    assert!(n.counts("oak", 2001, 2001).is_empty());
    assert!(n.counts("absent", 1990, 2100).is_empty());
}
#[test]
fn normalized_weights() {
    let n = corpus();
    assert!((n.weights("oak", 2002, 2002)[&2002] - 0.12).abs() < 1e-9);
    assert!((n.summed_weights(&["oak", "elm"], 2000, 2002)[&2002] - 0.2).abs() < 1e-9);
}
#[test]
fn missing_denominator_is_a_load_error() {
    assert!(NGrams::read(&b"x\t2002\t4\n"[..], &b"2001,22\n"[..]).is_err());
}

#[test]
fn malformed_counts_and_zero_totals_are_errors() {
    assert!(NGrams::read(&b"x\t2002\t4\n"[..], &b"2002,0\n"[..]).is_err());
    assert!(NGrams::read(&b"x\t2002\tbad\n"[..], &b"2002,20\n"[..]).is_err());
}
#[test]
fn trailing_columns_and_sparse_sums() {
    let n = NGrams::read(
        &b"a\t2000\t2\t1\nb\t2001\t3\t2\n"[..],
        &b"2000,10,1,1\n2001,10,1,1\n"[..],
    )
    .unwrap();
    let sum = n.summed_weights(&["a", "b", "missing"], 2000, 2001);
    assert_eq!(sum.len(), 2);
    assert!((sum[&2000] - 0.2).abs() < 1e-9);
    assert!((sum[&2001] - 0.3).abs() < 1e-9);
}
