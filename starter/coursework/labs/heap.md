# Array min-heap

Open the root Cargo.toml in your Rust-capable IDE. Edit `coursework/labs/src/heap.rs`. Use `cargo check -p cs61b-labs` while working. Write local examples or unit tests beside the code.

## In the weekly study block

Draw the insertion path and predict two removals. Check the parent of the last slot. The full implementation below is an optional programming lab. Its grader checks the entire implementation whenever you choose to attempt it.

## Predict before coding

The live queue contains priorities [2, 5, 3, 9]. Insert 1 on paper, showing each swap; then predict two consecutive removals.

## Implement

Represent a zero-based complete binary tree inside the provided Vec. Expose the heap layout for inspection. Implement push and pop_min for an empty heap, one item and duplicates. Derive parent and children from a slot number. You may use Vec storage and swapping.

## Check by hand and in your IDE

Insert 4, 1, 3, 1; five pops yield Some(1), Some(1), Some(3), Some(4), None. Check parent ≤ child after every update. The exact ordering of siblings is free.

## Explain your result

Show a path of at most floor(log₂ n) swaps. Separate the occasionally linear Vec growth from the logarithmic heap repair.
