/// Stable single pass over byte 0 (low) or 1 (high) of unsigned 16-bit keys.
/// The identifier travels with its key. Precondition: byte < 2.
pub fn pass(_records: &mut [(u16, char)], _byte: u8) {
    todo!("Count, prefix-sum, scatter")
}

pub fn sort(records: &mut [(u16, char)]) {
    pass(records, 0);
    pass(records, 1);
}
