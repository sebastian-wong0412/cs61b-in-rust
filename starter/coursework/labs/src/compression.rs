pub enum Tree {
    Leaf(u8),
    Branch(Box<Tree>, Box<Tree>),
}

/// false chooses left; true chooses right. Reject a truncated final symbol.
/// For a single-symbol alphabet, encode one false bit per occurrence.
pub fn decode(_tree: &Tree, _bits: &[bool]) -> Result<Vec<u8>, &'static str> {
    todo!("Restart at the root after emitting each symbol")
}
