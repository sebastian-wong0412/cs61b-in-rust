# Practice sequence and difficulty

Start with the Week 1 plan and open each exercise in your IDE. The four study blocks in each week total eight hours. The short rehearsals below fit inside those blocks. Berkeley numbers stay on the dashboard even when a Rust exercise moves to a later week.

Each lecture group points to the diagrams or examples worth watching first. Use slides to find that part of a longer video. The handout budget covers the core attempt. The rest of the block leaves time to read, test, debug and review. Keep the final ten minutes for the quiz. When a block runs long, defer the optional lab implementation and bring one failing example to the next session.

## Weeks 1–2 · From a print statement to one moving grain

- **HW01** establishes the baseline: run a supplied test, change an integer calculation and try again.
- **HW02** follows the four tasks in the public Java warm-up. Print five fixed rows. Work out the row widths for any height. Label each letter with a countdown. Finally build a doubled word with `String::push`. An example introduces `print!`, `println!` and a loop before task 1. All four tasks use concrete types and have separate output checks. [Berkeley HW02](https://sp26.datastructur.es/homeworks/hw02/)
- **D01 and D02** move from hand-tracing a loop to reading and changing a collection of integers. Read Chapter 1 through section 1.4 before HW02 and return to the collection examples afterward.
- **P0** is the first multi-file project. Start with its two-cell example, use the supplied sand rule in the viewer and predict a single tick. In week 2 implement one valid move before combining water, growth and fire rules. The starter owns the grid and event loop. [Berkeley P0](https://sp26.datastructur.es/projects/proj0/)

## Weeks 3–7 · Two implementations of a deque

- **P2 before P1.** Draw a circular array of integers and run the one-slot example. Try it with a string. This gives the supplied `ArrayDeque<T>` a purpose: the same operations work for either element type. Add back operations first, then both ends and wrapping. In week 4 add resizing, use the supplied iterator and compare logical order. D04 A belongs with indexing; D04 B and D05 belong with interfaces and iteration. [Berkeley P2](https://sp26.datastructur.es/projects/proj2/)
- **HW03 and D03.** Inspect a supplied one-node integer list in the debugger, then a two-node list. Use recursion to update the original and to make a separate copy. Diagnose the traversal bug using a breakpoint. Reversing ownership of an entire chain is an optional challenge. [Berkeley HW03](https://sp26.datastructur.es/homeworks/hw03/)
- **P1 and D04 C.** Keep the deque operations you already know. Draw links using slot numbers, then repair both neighbors when a node leaves. The starter allocates and recycles slots. Students implement the linked structure, including traversal and empty/singleton cases. [Berkeley P1](https://sp26.datastructur.es/projects/proj1/)
- **HW04 and Midterm I.** Rehearse four short coding contracts before attempting the local timed paper. Berkeley publishes names and logistics for its coding rehearsal. The local prompts and scoring are original. [Berkeley HW04](https://sp26.datastructur.es/homeworks/hw04/)

## Weeks 8–16 · Connectivity, maps and queries

- **HW05, D06–D07 and P3.** Trace growth and weighted union on paper. Use the supplied union-find in a one-cell grid, open two neighbors, then investigate backwash. Berkeley also supplies a union-find library. The optional Rust experiment measures an open fraction after the grid works. [Berkeley P3](https://sp26.datastructur.es/projects/proj3/)
- **HW06, HW09 and D08.** Insert one key into an empty BST, overwrite its value, then insert a child. For the red-black tree, identify a rotation and its middle subtree on paper before moving Rust links. In both assignments the goal is the map or balancing invariant. [Berkeley HW06](https://sp26.datastructur.es/homeworks/hw06/) · [Berkeley HW09](https://sp26.datastructur.es/homeworks/hw09/)
- **HW08 and D11–D12.** Trace one collision and one resize before relocating a bucket. The grader supplies colliding keys; designing a custom hasher is an extension. Start with the hash sections of D11–D12. Return to their trie sections after L28 in week 15. [Berkeley HW08](https://sp26.datastructur.es/homeworks/hw08/)
- **P4A–D and D09–D10.** Parse a single line and query two years in P4A. Draw a tiny graph with two senses of one word in P4B. In P4C implement reachability and intersections. Only P4D combines these results with year counts and ranking. Along the way D09 rehearses graph traversal; D10 compares shortest paths and spanning trees. The dashboard links each milestone to its original specification. [Berkeley course calendar](https://sp26.datastructur.es/)
- **HW07 and Midterm II** consolidate trees, hashing and graphs once the corresponding projects are complete. Use one counterexample to explain an incorrect answer before retrying it.

## Weeks 17–22 · Sorting, building a world and final review

- **D13–D14.** Trace tagged records for stability in week 17. Reopen D13 after the partition lecture in week 18. In week 19, D14 follows one digit pass with labels still attached to equal keys.
- **P5A–C.** In 5A trace the practice room, then sketch two rooms joined by a corridor. In 5B generate a world and test whether rooms connect. In 5C save and restore one coordinate before adding more game state. Reuse the BFS predecessor trace from week 13 to preview a shortest walk around an obstacle, then test an interrupted game against an uninterrupted one. [Berkeley course calendar and BYOW milestones](https://sp26.datastructur.es/)
- **HW10 and the final** revisit earlier representations, algorithms and cost arguments. Try the final after reviewing the problems you missed. [Berkeley exam archive](https://sp26.datastructur.es/resources/exam-archive/)

## What fits inside a study block?

In weeks 3, 8, 13 and 19, use the week button in the project grader. It checks only the part of P2, P3, P4C or P5C due that week. In the following project block, finish the remaining steps and choose **Run all checks**. Your checklist tracks study time separately.

The **seven supplementary labs** begin with a bounded paper task: a heap insertion, a BFS queue, a weighted triangle, a trie prefix, a tagged sort, a radix pass and a code tree. Each also has a full Rust implementation track with its own grader. Choose that track for extra programming practice or revisit it after the project.

The **40 lecture quick checks** test one idea from a lecture. The **22 weekly quizzes** use the week's reading and practice. The **three local exams** combine topics from earlier weeks. Graders for written work cover short checkpoints; the written explanations, diagrams and design decisions have their own review prompts.

The comparison uses public Spring 2026 homework and project specifications, lecture sequencing and discussion worksheets. HW05, HW07 and HW10 require Gradescope access; the local packets practice the public topics. The quizzes, exams and supplementary labs are original. Time budgets are planning estimates and can vary with prior Rust experience. [Berkeley schedule, discussions and homework links](https://sp26.datastructur.es/)
