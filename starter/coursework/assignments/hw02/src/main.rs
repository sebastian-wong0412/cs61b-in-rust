use cs61b_hw02::{double_up, print_indexed, star_triangle, star_triangle_5};

fn main() {
    println!("Five rows:");
    star_triangle_5();
    println!("Three rows:");
    star_triangle(3);
    println!("Letters with a countdown:");
    print_indexed("owl");
    println!();
    println!("Doubled word: {}", double_up("go"));
}
