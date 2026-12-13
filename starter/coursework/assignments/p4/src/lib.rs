use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::io::BufRead;

pub type Counts = BTreeMap<i32, u64>;
pub type Weights = BTreeMap<i32, f64>;

#[derive(Default)]
pub struct NGrams {
    pub words: HashMap<String, Counts>,
    pub totals: Counts,
}

impl NGrams {
    pub fn read(_words: impl BufRead, _totals: impl BufRead) -> Result<Self, String> {
        Err("4A: implement NGrams::read to query your corpus".into())
    }
    pub fn counts(&self, _word: &str, _first: i32, _last: i32) -> Counts {
        todo!("Find this word's counts from the first year through the last")
    }
    pub fn weights(&self, _word: &str, _first: i32, _last: i32) -> Weights {
        todo!("Divide each recorded count by that year's total word count")
    }
    pub fn summed_weights(&self, _words: &[&str], _first: i32, _last: i32) -> Weights {
        todo!("For each year, add the weights of the requested words")
    }
}

#[derive(Default)]
pub struct WordNet {
    // In 4B, decide which lookups you need before adding fields here.
}

impl WordNet {
    pub fn read(_synsets: impl BufRead, _edges: impl BufRead) -> Result<Self, String> {
        Err("4C: implement WordNet::read to query senses".into())
    }
    pub fn common(&self, _words: &[&str]) -> BTreeSet<String> {
        todo!("Keep the words you can reach from every query word")
    }
}

pub fn popular(
    _candidates: BTreeSet<String>,
    _ngrams: &NGrams,
    _first: i32,
    _last: i32,
    _k: usize,
) -> Vec<String> {
    todo!("Select the words using the rules in 4D, then list them alphabetically")
}

#[cfg(test)]
mod examples {
    use super::*;
    #[test]
    fn fixture_series_are_year_ordered() {
        let counts = Counts::from([(2001, 7), (2000, 3)]);
        assert_eq!(counts.keys().copied().collect::<Vec<_>>(), [2000, 2001]);
    }
    #[test]
    #[ignore = "enable after implementing 4A"]
    fn observed_zero_and_missing_years_are_different() {
        let index = NGrams::read(
            &b"ink\t2000\t0\nink\t2002\t7\n"[..],
            &b"2000,10\n2001,10\n2002,10\n"[..],
        )
        .unwrap();
        assert_eq!(
            index.counts("ink", 2000, 2002),
            Counts::from([(2000, 0), (2002, 7)])
        );
    }
}
