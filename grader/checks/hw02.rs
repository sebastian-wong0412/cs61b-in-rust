use student::*;
#[test]
fn triangle_shape() {
    assert_eq!(star_triangle(0), "");
    assert_eq!(star_triangle(4), "*\n**\n***\n****");
}
#[test]
fn scalar_positions() {
    assert_eq!(indexed_chars("é😀水"), [(0, 'é'), (1, '😀'), (2, '水')]);
}
#[test]
fn duplicate_owned_values() {
    let v = vec![String::from("x"), String::from("y")];
    assert_eq!(double_up(&v), ["x", "x", "y", "y"]);
    assert_eq!(v.len(), 2);
}
#[test]
fn borrowed_subslice() {
    let mut a = [7, -2, 0, 3, 9];
    scale_in_place(&mut a[1..4]);
    assert_eq!(a, [7, -4, 0, 6, 9]);
}
