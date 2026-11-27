/// Return one line per row, with 1 through rows stars, without a trailing newline.
pub fn star_triangle(rows: usize) -> String {
    todo!("HW02: build the output")
}

/// Return pairs of scalar-value position and Unicode scalar value.
pub fn indexed_chars(input: &str) -> Vec<(usize, char)> {
    todo!("HW02: enumerate characters")
}

/// Duplicate each value immediately after itself, preserving order.
pub fn double_up<T: Clone>(items: &[T]) -> Vec<T> {
    todo!("HW02: borrow the source")
}

/// Double each integer in place. Inputs fit in i32 after scaling.
pub fn scale_in_place(items: &mut [i32]) {
    todo!("HW02: update through a mutable slice")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore = "HW02: text and Unicode"]
    fn text_examples() {
        assert_eq!(star_triangle(3), "*\n**\n***");
        assert_eq!(indexed_chars("a🦀"), vec![(0, 'a'), (1, '🦀')]);
    }

    #[test]
    #[ignore = "HW02: borrowing"]
    fn duplicates_without_consuming_input() {
        let names = vec![String::from("Ada")];
        assert_eq!(double_up(&names), vec!["Ada", "Ada"]);
        assert_eq!(names[0], "Ada");
        let mut scores = [-1, 0, 3];
        scale_in_place(&mut scores);
        assert_eq!(scores, [-2, 0, 6]);
    }
}
