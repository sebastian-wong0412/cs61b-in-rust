pub enum Tree {
    Leaf(u8),
    Branch(Box<Tree>, Box<Tree>),
}

/// Go left for false and right for true. Return an error if the last symbol is incomplete.
/// For a single-symbol alphabet, encode one false bit per occurrence.
pub fn decode(_tree: &Tree, _bits: &[bool]) -> Result<Vec<u8>, &'static str> {
    todo!("After reading each symbol, go back to the root")
}
