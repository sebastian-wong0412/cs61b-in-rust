# Stability & three-way partitioning

Open the root Cargo.toml in your Rust-capable IDE. Edit `coursework/labs/src/sort.rs`. Use `cargo check -p cs61b-labs` while working. Write local examples or unit tests beside the code.

## In the weekly study block

In week 17 trace insertion sort on the tagged records. In week 18 draw the three groups for a repeated pivot. The full implementation below is an optional programming lab. Its grader checks the entire implementation whenever you choose to attempt it.

## Predict before coding

Label equal keys in [(2,'a'),(1,'x'),(2,'b')]. Which properties can be seen after sorting the keys alone?

## Implement

Implement the three APIs in sort.rs. Stable insertion sort compares keys only. Partition returns the half-open equal interval, including when empty. Quicksort chooses an input pivot and skips the equal region in its recursive calls.

## Check by hand and in your IDE

The insertion result is [(1,'x'),(2,'a'),(2,'b')]. Partition [3,2,3,1,3] by 3 with two elements on the left and three in the equal range. Try empty, all equal and presorted input.

## Explain your result

Count comparisons on increasing and decreasing inputs. Give an example of a poor pivot rule and relate the comparison lower bound to permutations.
