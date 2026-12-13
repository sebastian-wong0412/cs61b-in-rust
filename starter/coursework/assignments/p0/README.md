# P0 · Particle Simulator

Paint a grain of sand above a shelf. Click **Step** once. Where should the grain land? In this project, you'll decide how each cell changes and watch those small decisions play out across the board.

**Study budget** · 1 hour in Week 1 and 3 hours in Week 2

## Where to pause

In week 1, run the example and viewer, draw one tick and write one prediction. The starter already demonstrates falling sand. In week 2, read Chapter 2, implement the four movement and lifetime rules below and use **Run checks**. Test each new rule on a tiny board before painting a full scene.

## From a loop to a grid · 10 minutes

Open [two_cells.rs](examples/two_cells.rs) in your IDE. Draw two boxes and guess what each print statement will show. Run the example. What changes if you paint a wall in the lower box first?

In `update`, find the rule for sand. Follow the call to `move_into`. The starter checks the coordinates for you. Your first edit goes just below those checks, where you already have two valid array indices.

## Set up

Open `coursework/assignments/p0/src/lib.rs` in your IDE. Use the Run button beside a test to try it. A test marked `#[ignore]` is skipped until you enable it. You can remove that line locally when you are ready to try the test.

To run the tests from the course folder, use `cargo test -p cs61b-p0`. Add `-- --ignored` to run the skipped tests. You can also use **Open grader** on this page to check your saved code.

To see the board, run `cargo run -p cs61b-p0` and open the local address it prints. Use the brush to paint. **Step** advances one tick, **Run** keeps going and **Reset** brings back the original scene. Edit the rules in Rust in your IDE. Press Ctrl+C to stop the program.

## Work through the assignment

1. **Move one grain.** Start at the top left. The y coordinate increases as you go down. Write `move_into` so a filled cell can move only to an `Air` cell on the board. Leave `Air` behind and mark the destination as updated. Use this helper to drop sand by one cell. Paint a row of all the materials. Can you tell them apart by color?
2. **Add water.** Visit rows from the bottom up and each row from left to right. Sand falls straight down. Water tries down first. If blocked, it tries left then right on even ticks (including tick 0), and right then left on odd ticks. Build a three-row bowl. Click **Step** and check that nothing moves twice in one tick.
3. **Grow a plant.** Check the four neighbors above, below, left and right. If any contains water and the cell above the plant is air, grow a new plant there. The new plant starts at age zero and waits until the next tick for its first turn. Age each existing plant once per tick, even when dry. At age four it becomes a flower.
4. **Spread fire.** A fire starts with four ticks of life. On each turn it lights any plants and flowers in the four neighboring cells. Give each new fire four ticks and mark it as updated. Leave existing fires' counters alone. Then subtract one from the current fire's life. Change its color when it has one or two ticks left. At zero, replace it with air. If two rules could affect the same cell, explain which runs first.

## Evidence of completion

Show sand landing on a wall, water flowing around it and fire spreading through plants. Test the bottom edge, a blocked move, one-step motion, blocked growth and a fire that goes out after four ticks. Keep one tiny board that used to fail and check what it looks like one tick later.

**Optional.** Try a different order for updating the cells. What changes on the very same board?

[Berkeley source](https://sp26.datastructur.es/projects/proj0/)
