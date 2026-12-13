# Array min-heap

Do the paper exercise during your weekly study block. You can stop there. The coding exercise is optional, and the grader checks the code only.

## Start on paper

Draw the insertion path and predict two removals. Check the parent of the last slot.

## Try this example

Start with the min-heap `[2, 5, 3, 9]`. Add 1 and show each swap. Which two values will you remove first?

## Optional Rust exercise

Open `coursework/labs/src/heap.rs` in your IDE. Add your own tests in that file. To check that the code compiles, use `cargo check -p cs61b-labs` from the course folder.

Use the supplied `Vec` to store the tree one level at a time, starting at slot 0. Make the array order available for inspection. Write `push` and `pop_min`. How do you find a slot's parent and children? Try an empty heap, a single item and two equal items. You can use vector storage and swaps.

## Check your answer

Add 4, 1, 3 and 1 to an empty heap. Five removals should give `Some(1)`, `Some(1)`, `Some(3)`, `Some(4)` and `None`. After every change, check that each parent is at most as large as its children. The order of siblings is up to you.

## How much work did you do?

Why can one repair take at most ⌊log₂ n⌋ swaps? What extra work might the vector do if it runs out of room?
