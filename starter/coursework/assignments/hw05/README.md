# HW 05 · Accounting for work

This original theory set accompanies SP26 HW5's published asymptotic-analysis topic. Show counts before simplifying into Θ notation. Each question is worth four self-review points: one for identifying n, two for an argument, and one for the conclusion.

**Study budget** · 75 minutes in Week 8

## Set up

Create a local study note or use paper. For each answer record the input size, the operation counted, and the quantifier (single input, worst case, or sequence average).

## Work through the assignment

1. **A growing prefix.** For each i from 1 through n a loop reads the first i entries of an n-element slice. Give an exact read count and a tight asymptotic bound. Test your formula at n = 4.
2. **One path or both?** For arrays whose length is a power of two, search A handles just one half after one comparison; search B handles both halves after one comparison. Stop at length one. Count internal comparisons and distinguish recursion depth from total work.
3. **Moving tickets.** A dynamic array starts empty with capacity 1. When full, it doubles before the next push and copies its old elements. For 17 pushes list every expansion and total the copies. Bound the copies for any positive n. Identify a single push whose cost is linear.
4. **Weighted union.** Start with eight singleton sets, using size-weighted merging without path compression. Give a sequence that creates depth three. Prove a depth-d node belongs to a component of at least 2ᵈ elements. Explain how path compression changes a later search along that path.

## Evidence of completion

Hand in four derivations and one counterexample to “amortized constant time implies every operation takes constant time.” For the two searches, draw the call trees for n = 8 and label depth and call count separately.

[Berkeley source](https://sp26.datastructur.es/)
