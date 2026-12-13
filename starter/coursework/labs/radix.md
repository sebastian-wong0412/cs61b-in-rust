# Stable radix passes

Do the paper exercise during your weekly study block. You can stop there. The coding exercise is optional, and the grader checks the code only.

## Start on paper

Give equal keys different labels and trace the two byte passes. Check the label order after each pass.

## Try this example

Give the keys `0x0102`, `0x0002` and `0x0101` different labels. Sort them by the low byte first, then the high byte. Which two keys tie on the first pass? Do they stay in order?

## Optional Rust exercise

Open `coursework/labs/src/radix.rs` in your IDE. Add your own tests in that file. To check that the code compiles, use `cargo check -p cs61b-labs` from the course folder.

Write `pass`. Count how many records have each of the 256 possible byte values. Use those counts to find the first output slot for each group. Each time you place a record, advance that group's next slot by one. The supplied sort calls your function twice, low byte first.

## Check your answer

Try `[(258,'a'), (2,'b'), (257,'c'), (2,'d')]`. The final order should be `[(2,'b'), (2,'d'), (257,'c'), (258,'a')]`. Check the order of the labels after the first pass too.

## How much work did you do?

For R possible digits and N records, how much work and storage does one pass need? Which step would a comparison-only sorting algorithm be unable to use?
