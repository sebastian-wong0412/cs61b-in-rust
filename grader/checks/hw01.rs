use student::distance;
#[test]
fn rising_and_falling_positions() {
    for a in -8..=8i32 {
        for b in -8..=8 {
            assert_eq!(distance(a, b), a.abs_diff(b), "distance({a}, {b})");
        }
    }
}
#[test]
fn equality_has_zero_distance() {
    for x in [i32::MIN, 0, i32::MAX] {
        assert_eq!(distance(x, x), 0);
    }
}
#[test]
fn full_integer_range() {
    assert_eq!(distance(i32::MIN, i32::MAX), u32::MAX);
    assert_eq!(distance(i32::MAX, i32::MIN), u32::MAX);
}
