/// Stable ascending order by the integer key. The character is a record identifier.
pub fn insertion_sort(_records: &mut [(i32, char)]) {
    todo!("Preserve equal-key input order")
}

/// Partition around a pivot value into <, ==, and > regions. Return the
/// half-open bounds of the equal region; an absent pivot has an empty region.
pub fn partition(_items: &mut [i32], _pivot: i32) -> (usize, usize) {
    todo!("Maintain the classified prefix and suffix")
}

pub fn quicksort(_items: &mut [i32]) {
    todo!("Recurse only on the outer regions")
}
