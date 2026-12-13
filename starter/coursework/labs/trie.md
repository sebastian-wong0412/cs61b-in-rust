# A Unicode scalar trie

Do the paper exercise during your weekly study block. You can stop there. The coding exercise is optional, and the grader checks the code only.

## Start on paper

Draw the four words below. Mark terminal nodes and list the completions of one prefix.

## Try this example

Insert `car`, `cart`, `cat` and `café` on paper. Mark the end of each word. Which words begin with `ca`? In what order should they appear?

## Optional Rust exercise

Open `coursework/labs/src/trie.rs` in your IDE. Add your own tests in that file. To check that the code compiles, use `cargo check -p cs61b-labs` from the course folder.

Store one Rust `char` per edge. Write the methods for adding a word, testing whether a complete word exists and finding completions in alphabetical order by `char`. Keep the case and spelling exactly as given. Inserting a word twice must leave the same set of words. Accept the empty string too.

## Check your answer

Store `café` and `cat`. Now `contains("ca")` should be false, while `completions("caf")` should include `café`. Adding `""` should change `contains("")` without adding a child.

## How much work did you do?

How many characters do you read to find a prefix? How many more nodes do you visit to collect its completions? Compare keeping children in a sorted map with reserving an array entry for every possible character.
