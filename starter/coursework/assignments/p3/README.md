# P3 · Percolation

An open channel runs down the left side of a 3×3 rock sample. Drilling an isolated hole at the bottom right should keep that hole dry even after water reaches the bottom left. Model the difference between an open cell, a full cell and a percolating system.

**Study budget** · 2 hours in Week 8 and 2 hours in Week 9

## Set up

In IDEA with Rust support, open the course Cargo workspace and find `coursework/assignments/p3`. Edit `src/lib.rs` there. From the repository root use `cargo test -p cs61b-p3` for starter smoke checks and `cargo test -p cs61b-p3 -- --ignored` to run the published exercise examples once you reach their milestones. Incomplete milestones deliberately panic or fail those examples. Add your own tests alongside them.

The supplied text visualizer shows closed (#), open dry (.) and full (~) cells. After implementing queries, run `cargo run -p cs61b-p3 --example grid -- 3`. Enter zero-based row/column pairs, one per line. A complete input trace is in `fixtures/backwash.txt`.

## Where to pause

Week 8 covers steps 1–2. Run **Week 8 · Opening sites** to check the library and your handling of repeated opens. Draw which components merge when the second site opens. Week 9 covers steps 3–4. Run all checks to test actual connectivity and backwash, then use the grid viewer.

## Work through the assignment

1. **Use the supplied union-find.** Berkeley supplies a connectivity library for this project. Our `UnionFind` supplies `new`, `root` and `union`. Run the membership check first. Draw the components after joining (0,1), (2,3), then (0,2). Repeat the last join and predict its Boolean result. Your first implementation task is to use this library when a site opens.
2. **Map coordinates to sites.** `Percolation::new(n)` requires a positive side length fitting in memory. Coordinates are zero-based. An invalid row or column is a programmer error and should panic. Open is idempotent. Connect each newly opened site to its open horizontal and vertical neighbors. A diagonal contact alone never connects sites.
3. **Implement fullness and percolation.** A full cell is open and has an open path to the top. Percolation means at least one open path from the top to the bottom. For n = 1 both answers become true only when that one site opens. Use disjoint sets for repeated queries, without scanning the whole grid for each one.
4. **Prevent backwash.** Try the fixture on the text visualizer and add an independent mirror-image regression. On the last step the isolated hole at (2,2) remains dry. Preserve performance while fixing any leak in your connectivity representation.

## Evidence of completion

Hand in a trace, tests for single-cell, repeated opens, diagonal gaps and backwash, and your complexity argument for opening all sites. Optional experiment: shuffle a fixed collection of site IDs, open them until the system percolates, repeat on several seeds, and compare the average open fraction for two grid sizes. Record the seeds so your experiment can be repeated.

[Berkeley source](https://sp26.datastructur.es/projects/proj3/)
