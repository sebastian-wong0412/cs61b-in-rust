# Midterm 1 · Containers and ownership

75 minutes · 100 points · Original assessment for the CS 61B Rust pathway.

Use this sheet by itself. Write traces and proofs on paper. Write the programming tasks in a local Rust scratch crate in IDEA, using the standard library. Inputs satisfy the stated preconditions. Keep your first attempt for comparison when reviewing.

## 1 · API design

18 points · 12 minutes

A shelf owns `Vec<String>` and keeps names in insertion order. Specify the signatures of three methods to append one owned name, inspect the first name as borrowed text, and remove and return the last name. Implement all three on `struct Shelf(Vec<String>);`. Explain why the following order of operations may be rejected: save a reference to the first name, append a name, then print the saved reference. Give a way to print the original name without cloning it.

## 2 · A ring after wrapping

25 points · 18 minutes

Capacity starts at 4. `head` is the physical index of logical element 0. Initial `head=2`, `len=3`, logical order `[u,v,w]`. Push x at the back, pop the front, push y at the back, then push z at the back. Grow only when an insertion begins with a full ring; double capacity and copy or move live elements into slots starting at 0. Draw the physical slots and report head/length after every operation. A buggy resize iterates the physical slots in ascending order, keeping occupied values. Predict its result after z. Write a test expressed as public operations from an empty capacity-4 ring that exposes the ordering bug.

## 3 · Moving a list prefix

32 points · 25 minutes

Use the HW03 integer list, `struct Node { value: i32, next: Link }` and `type Link = Option<Box<Node>>`. Implement `fn split_after(head: &mut Link, k: usize) -> Link`. Keep the first k nodes and return the remaining chain in order. You may use `link.take()` to move a link and leave None behind. For k=0 return the entire chain; past the length return an empty chain. Draw the ownership links for `2→5→8` with k=1. State costs, and give a test for an off-by-one at the tail.

## 4 · Test a claim about deques

25 points · 20 minutes

You may call `push_front`, `push_back`, `pop_front`, and `pop_back`; pops return `Option<T>`. Mutant A forgets to clear the tail when the sole element is removed from the front, then a back insertion links after the stale tail and leaves the head empty. Mutant B implements front removal by shifting all remaining elements one slot. Give a small public test that detects A. Explain why checking only resulting element sequences cannot detect B. Propose an operation-count experiment to separate B from a ring that advances its head. For n starting elements, derive total shifted or moved existing elements for draining from the front, assuming neither representation shrinks.

## One week later

A playlist stores integer song IDs in the same `Link` type as problem 3. Design `take_first(head, k)` so the returned list contains the first k songs and `head` keeps the remainder. Draw the k=0 and k>length cases and implement it using the exam's split operation.

[Berkeley exam archive](https://sp26.datastructur.es/resources/exam-archive/)
