/// Print five rows of a right-aligned star triangle.
pub fn star_triangle_5() {
    // Begin with the five individual lines.
}

/// Print a right-aligned triangle of the requested height.
pub fn star_triangle(rows: usize) {
    // Try heights 1 and 3 before trying 5.
}

/// Print each ASCII letter followed by the number of letters to its right.
pub fn print_indexed(word: &str) {
    // Try "owl". Visit the letters in their original order.
}

/// Return a word containing two adjacent copies of every letter.
pub fn double_up(word: &str) -> String {
    String::new() // Replace this starting value with the word you build.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_word() {
        assert_eq!(double_up(""), "");
    }

    #[test]
    #[ignore = "HW02 task 4: enable after implementing double_up"]
    fn two_letters() {
        assert_eq!(double_up("go"), "ggoo");
    }
}
