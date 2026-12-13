# P0 · Particle Simulator

Paint sand over a shelf, run the clock, and observe a local rule changing an entire scene. The provided Rust program already owns the grid, schedules ticks, opens a local viewer, and demonstrates falling sand. Your work is to implement the interactions and make them predictable on tiny boards.

**Study budget** · 1 hour in Week 1 and 3 hours in Week 2

## Where to pause

In week 1, run the example and viewer, draw one tick and write one prediction. The starter already demonstrates falling sand. In week 2, read Chapter 2, implement the four movement and lifetime rules below and use **Run checks**. Test each new rule on a tiny board before painting a full scene.

## From a loop to a grid · 10 minutes

Run [two_cells.rs](examples/two_cells.rs) in your IDE. Before each print, draw two boxes and label their contents. Try painting the lower cell as a wall before the tick. Which box changes now? `paint` and `step` use the same permission to change a value that you tried in discussion 2. Next locate the existing sand rule in `update` and trace just one cell. The coordinate checks at the top of `move_into` are provided. Start your edit below them, where both slot numbers are already valid.

## Set up

In IDEA with Rust support, open the course Cargo workspace and find `coursework/assignments/p0`. Edit `src/lib.rs` there. From the repository root use `cargo test -p cs61b-p0` for starter smoke checks and `cargo test -p cs61b-p0 -- --ignored` to run the published exercise examples once you reach their milestones. Incomplete milestones deliberately panic or fail those examples. Add your own tests alongside them.

Run `cargo run -p cs61b-p0` and open the loopback address printed by the program. Paint cells with the brush. Step advances one tick; Run repeats and Reset restores the sand-and-shelf scene. The browser only displays the simulation and forwards your actions. All rules live in Rust in IDEA. Stop the program with Ctrl+C.

## Work through the assignment

1. **Movement and colors.** Coordinates start at the top left, with y increasing downward. Implement move_into so a filled cell can move only to an in-bounds Air cell, leaving Air behind and marking the destination as updated. Route sand's one-cell fall through this helper. Check every material has a distinguishable color in a manually painted row.
2. **Gravity and water.** Each tick visits rows bottom-up and columns left-to-right. Sand falls straight down. Water tries down first, then sideways. Try left before right on even ticks (tick zero is even), right before left on odd ticks. Solid walls stay fixed. A particle moves at most once each tick. Construct a three-row bowl to check this by stepping.
3. **Plants and flowers.** A Plant with orthogonally adjacent Water turns the Air cell directly above it into a fresh Plant. Age every existing Plant by one tick, including a dry plant. Only new growth needs water. A Plant becomes a Flower when its life reaches four. Mark newly grown cells so they cannot update in their birth tick. Saturating increments are helpful.
4. **Lifespan and fire.** Fire starts with life four. Each tick it ignites orthogonally adjacent plants and flowers, using fresh Fire with life four and marking new cells. Decrease its own life by one. At zero it becomes Air; at life one or two give it a visibly different color. A target already on fire keeps its existing countdown. Verify your update order and document any simultaneous-event priorities.

## Evidence of completion

Demonstrate sand falling onto a wall, water flowing around it, and fire spreading through vegetation. Add tests for falling at the bottom edge, attempted moves into occupied cells, one-step motion, a blocked plant and four-tick expiration. Store one small reproducible failing layout in a test with its expected next state. Challenge mode: sketch and build an alternative tick scheduler, then explain any observable differences on precisely the same tiny scene.

[Berkeley source](https://sp26.datastructur.es/projects/proj0/)
