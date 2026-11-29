use std::env;

fn main() {
    let mut args = env::args().skip(1);
    match args.next().as_deref() {
        Some("five") => student::star_triangle_5(),
        Some("triangle") => student::star_triangle(args.next().unwrap().parse().unwrap()),
        Some("letters") => student::print_indexed(&args.next().unwrap()),
        Some("double") => println!("{:?}", student::double_up(&args.next().unwrap())),
        _ => panic!("unknown HW02 output check"),
    }
}
