/// Find the distance between two points. Does swapping a and b change your answer?
pub fn distance(a: i32, b: i32) -> u32 {
    a.saturating_sub(b).max(0) as u32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn descending_coordinates() {
        assert_eq!(distance(7, 2), 5);
    }

    #[test]
    #[ignore = "HW01: reveal the reported regression"]
    fn ascending_coordinates() {
        assert_eq!(distance(2, 7), 5);
    }
}
