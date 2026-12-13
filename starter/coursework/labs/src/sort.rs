/// Sort by increasing key. Each character labels one record.
pub fn insertion_sort(_records: &mut [(i32, char)]) {
    todo!("Keep records with the same key in their original order")
}

/// Group items below, equal to and above the pivot. Return (start, end) so
/// items[start..end] holds all the ties. If there are no ties, start equals end.
pub fn partition(_items: &mut [i32], _pivot: i32) -> (usize, usize) {
    todo!("Keep track of which items you still need to compare with the pivot")
}

pub fn quicksort(_items: &mut [i32]) {
    todo!("Sort the two slices on either side of the equal items")
}
