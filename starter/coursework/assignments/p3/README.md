# P3 · Percolation

Open every square in the left column of a 3 by 3 grid. Can water now travel from top to bottom? If you open just the bottom-right square too, does it get wet? Your program needs to answer both questions.

**Study budget** · 2 hours in Week 8 and 2 hours in Week 9

## Set up

Open `coursework/assignments/p3/src/lib.rs` in your IDE. Use the Run button beside a test to try it. A test marked `#[ignore]` is skipped until you enable it. You can remove that line locally when you are ready to try the test.

To run the tests from the course folder, use `cargo test -p cs61b-p3`. Add `-- --ignored` to run the skipped tests. You can also use **Open grader** on this page to check your saved code.

The supplied text visualizer shows closed (#), open dry (.) and full (~) cells. After implementing queries, run `cargo run -p cs61b-p3 --example grid -- 3`. Enter zero-based row/column pairs, one per line. A complete input trace is in `fixtures/backwash.txt`.

## Where to pause

Week 8 covers steps 1–2. Run **Week 8 · Opening sites** to check the library and your handling of repeated opens. Draw which components merge when the second site opens. Week 9 covers steps 3–4. Run all checks to test actual connectivity and backwash, then use the grid viewer.

## Work through the assignment

1. **Try the supplied union-find.** Draw the groups after joining (0,1), (2,3), then (0,2). If you repeat the last join, what should `union` return? Check your drawing with `UnionFind::new`, `root` and `union`.
2. **Open a site.** `Percolation::new(n)` takes a positive side length small enough to fit in memory. Rows and columns start at zero. Panic on invalid coordinates. Opening a site twice should have the same effect as opening it once. Join it to open neighbors above, below, left and right. Diagonal neighbors don't count.
3. **Can water get through?** A site is full if it's open and water can reach it from the top through open sites. The whole grid percolates if water can reach the bottom. Try a grid with one site. Both answers should change from false to true when you open it. Use union-find so you can answer repeated questions without searching the whole grid each time.
4. **Keep the corner dry.** Try the sample input in the viewer. The isolated site at (2,2) should stay dry. If it fills, you've found a bug called **backwash**. Fix it without scanning the grid. Mirror the example from left to right and add that case to your tests.

## Evidence of completion

Save a drawing and tests for one site, repeated opens, diagonal gaps and backwash. Explain the cost of opening all the sites.

**Optional.** Shuffle the site IDs and open them in that order until water reaches the bottom. What fraction did you open? Repeat with several seeds and two grid sizes. Record the seeds so you can repeat the experiment.

[Berkeley source](https://sp26.datastructur.es/projects/proj3/)
