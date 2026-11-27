use cs61b_p3::Percolation;
use std::io::{self, BufRead};

fn main() {
    let n = std::env::args()
        .nth(1)
        .and_then(|s| s.parse::<usize>().ok())
        .unwrap_or(3);
    if !(1..=64).contains(&n) {
        eprintln!("Choose a side from 1 to 64.");
        return;
    }
    let mut grid = Percolation::new(n);
    println!("Enter one zero-based row and column per line. Type quit to finish.");
    for line in io::stdin().lock().lines().map_while(Result::ok) {
        if line.trim() == "quit" {
            break;
        }
        let values: Vec<_> = line.split_whitespace().map(str::parse::<usize>).collect();
        let [Ok(row), Ok(col)] = values.as_slice() else {
            eprintln!("Expected row col");
            continue;
        };
        if *row >= n || *col >= n {
            eprintln!("Coordinate outside grid");
            continue;
        }
        grid.open(*row, *col);
        for y in 0..n {
            for x in 0..n {
                let ch = if !grid.is_open(y, x) {
                    '#'
                } else if grid.is_full(y, x) {
                    '~'
                } else {
                    '.'
                };
                print!("{ch}");
            }
            println!();
        }
        println!(
            "open={} percolates={}",
            grid.open_count(),
            grid.percolates()
        );
    }
}
