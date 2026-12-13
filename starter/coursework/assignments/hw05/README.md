# HW05 · How much work does the program do?

First get an exact count on a small input. Then describe how that count grows using Θ notation. Each problem is worth four points for self-review. Give one for defining n, two for the argument and one for the conclusion.

**Study budget** · 75 minutes in Week 8

## Set up

Work on paper or in a local note. Say what you're counting. Are you describing one particular input, the most expensive input of that size, or the average cost per operation over a sequence?

## Try these four problems

1. **A growing prefix.** On the first pass you read one item, on the second you read the first two, and so on until you read all n. How many reads did you make for n = 4? Give an exact formula for n items and a tight bound.
2. **One half or both?** Each search does one comparison, then splits the array in half. A searches just one half. B searches both. Both stop at length one without comparing. Draw both call trees for n = 8. Count comparisons and levels separately. What happens for larger powers of two?
3. **Growing an array.** Start with an empty array of capacity 1. If it's full before a push, double the capacity and copy the old items. List the expansions over 17 pushes. How many old items did you copy in total? Bound the total for n pushes. Which single push could take linear time?
4. **Weighted union.** Start with eight separate items. Always attach the smaller tree to the larger and skip path compression. Can you create a node at depth three? Show your unions. Prove that a node at depth d belongs to a group with at least 2ᵈ items. How could compression help the next search?

## Check your reasoning

Use the grader to check your numbers. Keep all four written arguments. Which example would you show a friend who thinks “amortized constant time” means every operation takes constant time?

[Berkeley source](https://sp26.datastructur.es/)
