// First run with integers. Then replace 7 with String::from("ticket").
fn main() {
    let mut slot = Some(7);
    println!("Borrowed: {:?}", slot.as_ref());
    let passenger = slot.take();
    println!("Removed: {passenger:?}; slot now: {slot:?}");
    assert!(slot.is_none());
}
