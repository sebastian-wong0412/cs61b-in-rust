use cs61b_p0::{Material, World};

fn main() {
    // Predict the two values before and after swap. Change the initial pair and run again.
    let mut pair = [7, 0];
    println!("Before: {} {}", pair[0], pair[1]);
    pair.swap(0, 1);
    println!("After:  {} {}", pair[0], pair[1]);

    let mut world = World::new(1, 2);
    world.paint(0, 0, Material::Sand);
    world.step();
    println!(
        "Top: {:?}, bottom: {:?}",
        world.cell(0, 0).kind,
        world.cell(0, 1).kind
    );
}
