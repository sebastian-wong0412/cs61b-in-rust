use std::collections::BTreeMap;

#[derive(Default)]
pub struct Trie {
    pub terminal: bool,
    pub children: BTreeMap<char, Trie>,
}

impl Trie {
    pub fn insert(&mut self, _word: &str) {
        todo!("Follow or add one edge per char, then mark the end of the word")
    }
    pub fn contains(&self, _word: &str) -> bool {
        todo!("Check whether the path ends at a complete word")
    }
    pub fn completions(&self, _prefix: &str) -> Vec<String> {
        todo!("Collect the words that begin with this prefix")
    }
}
