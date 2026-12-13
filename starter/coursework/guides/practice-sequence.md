# How to work through the course

Start with Week 1. Each week has four study blocks that add up to eight hours. The lecture numbers match Berkeley's calendar. We sometimes visit them in a different order so you can practice one Rust idea before using it in a larger project.

Open the week page to see which diagrams to look for in the slides or video. The time on an assignment covers a first attempt. Use the rest of the block for reading, debugging and review. Keep ten minutes for the quiz at the end of the week. If you run short on time, leave the optional lab code for later.

## Weeks 1–2 · From a print statement to one moving grain

- **HW01.** Run the robot's test in both directions. Can you make the trip home come out the same length?
- **HW02.** Print five rows of stars, then make the height adjustable. Next, print a countdown beside the letters in a word and build a new word that doubles each letter. You'll meet each Rust operation just before you need it. [Berkeley HW02](https://sp26.datastructur.es/homeworks/hw02/)
- **D01 and D02.** Read through section 1.4 before HW02. Come back for the examples with vectors and slices. Try reading a number from an array, then change it.
- **P0.** Predict where one grain of sand will land in the two-cell example. In week 2, get one move working before you try water, plants and fire. The starter already draws the board. [Berkeley P0](https://sp26.datastructur.es/projects/proj0/)

## Weeks 3–7 · Two implementations of a deque

- **Why P2 before P1?** In a circular array you can draw every slot and calculate where an item belongs. Start with integers. Try the same operations with a string. Week 3 ends with a fixed-size deque. In week 4, add resizing, equality and printing. Do D04 A in week 3 and B in week 4. D05 lets you practice taking one item at a time. [Berkeley P2](https://sp26.datastructur.es/projects/proj2/)
- **HW03 and D03.** Open a one-node list in the debugger. Then try two nodes. Borrow a list to read it, change it in place and finally build a separate copy. Draw what each variable owns. [Berkeley HW03](https://sp26.datastructur.es/homeworks/hw03/)
- **P1 and D04 C.** Keep the operations you wrote for P2. This time, store a slot number for each neighbor. Remove a node and reuse its slot. Can you still walk through the items in order? [Berkeley P1](https://sp26.datastructur.es/projects/proj1/)
- **HW04 and Midterm I.** Try one letter counter before you start the clock. If you get stuck during the timed work, keep a note of the smallest example that confused you and try it again afterward. [Berkeley HW04](https://sp26.datastructur.es/homeworks/hw04/)

## Weeks 8–16 · Connectivity, maps and queries

- **HW05, D06–D07 and P3.** Count the moves in a growing array. Draw what happens when you join two groups. P3 gives you a union-find library. Use it to connect neighboring sites, then see whether the bottom-right corner of the sample grid stays dry. [Berkeley P3](https://sp26.datastructur.es/projects/proj3/)
- **HW06, HW09 and D08.** Add one key to a search tree and change its value. What happens to the size? Now add more keys in order. Before rotating a branch, draw where its middle subtree belongs. [Berkeley HW06](https://sp26.datastructur.es/homeworks/hw06/) · [Berkeley HW09](https://sp26.datastructur.es/homeworks/hw09/)
- **HW08 and D11–D12.** Give two keys the same bucket. Double the bucket count and find them again. The grader supplies keys that collide. Leave the trie questions until after L28 in week 15. [Berkeley HW08](https://sp26.datastructur.es/homeworks/hw08/)
- **P4A–D and D09–D10.** Read a single line of word counts in 4A. Draw a word with two meanings in 4B. In 4C, find the words you can reach and combine answers. In 4D, use the counts to choose the winners. Practice following arrows in D09 and comparing routes with networks in D10. [Berkeley course calendar](https://sp26.datastructur.es/)
- **HW07 and Midterm II.** Revisit trees, hash maps and graphs. For each answer you change, find a small input that shows why the old answer failed.

## Weeks 17–22 · Sorting, building a world and final review

- **D13–D14.** Give tied records different labels. What happens to those labels when you sort? Do the insertion sort in week 17, the pivot exercise in week 18 and the digit passes in week 19.
- **P5A–C.** Play in the practice room before designing two rooms of your own. Connect them, save a position, then add the rest of the game state. Use BFS from week 13 to plan a route. Save in the middle of a walk. Will the player finish the same walk after loading? [Berkeley course calendar and BYOW milestones](https://sp26.datastructur.es/)
- **HW10 and the final.** Try the six review questions. Return to any examples you missed before you set aside three hours for the final. [Berkeley exam archive](https://sp26.datastructur.es/resources/exam-archive/)

## What fits inside a study block?

In weeks 3, 8, 13 and 19, use the week button in the project grader. It checks only the part of P2, P3, P4C or P5C due that week. In the following project block, finish the remaining steps and choose **Run all checks**. Your checklist tracks study time separately.

The **seven labs** each start with a short paper exercise. You can stop after the drawing or try writing the algorithm in Rust. Only the optional code uses the lab grader.

After a lecture, try its **Quick check**. After a week, try the **quiz** without your notes. For written work the grader checks numbers. You'll still need to check your drawings, proofs and code. The two midterms and the final each bring several weeks together.

Berkeley lists HW05, HW07 and HW10 on Gradescope. The exercises here use the public topics and original examples. The quizzes, exams and labs are also written for this course. [Berkeley schedule, discussions and homework links](https://sp26.datastructur.es/)
