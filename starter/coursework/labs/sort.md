# Stability & three-way partitioning

Do the paper exercise during your weekly study block. You can stop there. The coding exercise is optional, and the grader checks the code only.

## Start on paper

In week 17 trace insertion sort on the tagged records. In week 18 draw the three groups for a repeated pivot.

## Try this example

Sort `[(2,'a'), (1,'x'), (2,'b')]` by number. If you covered the letters, could you tell whether the two 2s switched places?

## Optional Rust exercise

Open `coursework/labs/src/sort.rs` in your IDE. Add your own tests in that file. To check that the code compiles, use `cargo check -p cs61b-labs` from the course folder.

Write `insertion_sort`, `partition` and `quicksort`. For insertion sort, compare only the numbers and keep ties in their original order. For partition, return the start and the exclusive end of the group equal to the pivot. If no item matches, the two indices should be equal. In quicksort, pick a pivot from the input and skip the equal group when you recurse.

## Check your answer

Insertion sort should give `[(1,'x'), (2,'a'), (2,'b')]`. Partition `[3, 2, 3, 1, 3]` around 3. You should have two smaller items followed by three equal items. Also try empty, all-equal and already sorted inputs.

## How much work did you do?

Count comparisons for increasing and decreasing inputs. Which pivot choice can make quicksort especially slow? How many different input orders does a comparison sort have to distinguish?
