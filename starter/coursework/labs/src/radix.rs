/// Sort by one byte of each u16 key. Byte 0 is the low byte and byte 1 is the high byte.
/// Keep each label with its key. Preserve the original order when the chosen bytes tie.
pub fn pass(_records: &mut [(u16, char)], _byte: u8) {
    todo!("Count the bytes, find each group's starting position, then place the records")
}

pub fn sort(records: &mut [(u16, char)]) {
    pass(records, 0);
    pass(records, 1);
}
