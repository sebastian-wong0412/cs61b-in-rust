# Midterm 1 · Containers and ownership

75 minutes · 100 points · Original assessment for the CS 61B Rust pathway.

Try the exam with just this sheet. Draw each step and write your proofs on paper. Use a scratch Rust project in your IDE for the code. You may use the standard library and assume the inputs meet the conditions in each question. Keep your first attempt for review.

## 1 · A shelf of names

18 points · 12 minutes

A shelf owns its names in the order you added them. Use `struct Shelf(Vec<String>);`.

1. Write signatures for three methods. Add an owned name to the end, borrow the first name as text and remove the last name, giving it back to the caller.
2. Implement your methods.
3. Save a reference to the first name, append another name and then try to print the first one. Why might Rust reject this? How could you print the original name without cloning it?

## 2 · A ring after wrapping

25 points · 18 minutes

Start with four slots, `head = 2` and `len = 3`. The items in order are `[u, v, w]`. The head is the slot holding item 0. Grow only when you start an insertion with a full ring. Double the capacity and place the items in order starting at slot 0.

1. Push x at the back, pop the front, push y at the back, then push z at the back. Draw all slots after each operation. Record the head and length each time.
2. A buggy resize reads the old slots from left to right and keeps the occupied ones. What order does it produce after z?
3. Starting with an empty four-slot deque, write a test that exposes the bug using only public operations.

## 3 · Moving a list prefix

32 points · 25 minutes

Use the integer list from HW03. Each node is `struct Node { value: i32, next: Link }`, where `type Link = Option<Box<Node>>`.

Write `fn split_after(head: &mut Link, k: usize) -> Link`. Keep the first k nodes in the original list and return the rest in order. For k = 0, return the entire list. If k exceeds the length, return an empty list. You may use `link.take()`.

Draw who owns each node for `2 → 5 → 8` with k = 1. Explain the cost of your function. Give a test that catches a one-node error at the tail.

## 4 · Test a claim about deques

25 points · 20 minutes

You can call `push_front`, `push_back`, `pop_front` and `pop_back`. Both pops return `Option<T>`. Two implementations have different bugs.

**A.** Removing the only item from the front leaves the tail pointing at the old node. The next back insertion links to that node and leaves the head empty. Give a short test using only the public methods that catches this.

**B.** Removing the front item shifts every remaining item one slot. Why might every test of the returned values pass? Describe how to count the work and compare it with a ring that advances its head.

Start with n items. How many existing items does each version move as you empty it from the front? Assume neither shrinks.

## One week later

A playlist stores integer song IDs in the same `Link` type as problem 3. Design `take_first(head, k)` so the returned list contains the first k songs and `head` keeps the remainder. Draw the k=0 and k>length cases and implement it using the exam's split operation.

[Berkeley exam archive](https://sp26.datastructur.es/resources/exam-archive/)
