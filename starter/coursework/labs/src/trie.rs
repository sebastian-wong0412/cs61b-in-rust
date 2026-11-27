use std::collections::BTreeMap;

#[derive(Default)]
pub struct Trie {
    pub terminal: bool,
    pub children: BTreeMap<char, Trie>,
}

impl Trie {
    pub fn insert(&mut self, _word: &str) {
        todo!("Walk Unicode scalar values")
    }
    pub fn contains(&self, _word: &str) -> bool {
        todo!("Check the final terminal flag")
    }
    pub fn completions(&self, _prefix: &str) -> Vec<String> {
        todo!("Visit the selected subtree")
    }
}
