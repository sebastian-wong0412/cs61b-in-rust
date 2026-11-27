use std::collections::BTreeSet;
use student::{Counts, NGrams, popular};
fn words() -> BTreeSet<String> {
    ["ash", "birch", "cedar", "unknown"]
        .map(String::from)
        .into()
}
fn corpus() -> NGrams {
    let mut n = NGrams::default();
    n.totals = Counts::from([(2000, 100), (2001, 200)]);
    for (word, a, b) in [("ash", 2, 5), ("birch", 5, 2), ("cedar", 8, 0)] {
        n.words
            .insert(word.into(), Counts::from([(2000, a), (2001, b)]));
    }
    n
}
#[test]
fn rank_then_alphabetise_and_break_ties() {
    assert_eq!(popular(words(), &corpus(), 2000, 2001, 2), ["ash", "cedar"]);
}
#[test]
fn omit_zero_or_missing_counts() {
    assert_eq!(popular(words(), &corpus(), 2001, 2001, 8), ["ash", "birch"]);
}
#[test]
fn zero_k_ignores_years() {
    assert_eq!(
        popular(words(), &corpus(), 1800, 1801, 0),
        ["ash", "birch", "cedar", "unknown"]
    );
}
