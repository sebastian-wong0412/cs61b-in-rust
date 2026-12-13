# Prefix coding & decoding

Do the paper exercise during your weekly study block. You can stop there. The coding exercise is optional, and the grader checks the code only.

## Start on paper

Draw a three-leaf tree, encode a word and decode it by hand. Stop once you can explain when to return to the root.

## Try this example

A occurs twice, B three times and C five times. Draw a Huffman tree. Give one code for each symbol. How many bits would you need for all ten symbols? Ties can give you more than one valid tree.

## Optional Rust exercise

Open `coursework/labs/src/compression.rs` in your IDE. Add your own tests in that file. To check that the code compiles, use `cargo check -p cs61b-labs` from the course folder.

Write `decode` using the supplied `Tree`. Each leaf holds a byte. Try an empty input, a tree with just one symbol and a message that stops partway through the last symbol. Draw an encoding table for your tree, then encode a word and decode it again.

## Check your answer

Try A = 0, B = 10 and C = 11. Then `01110` should give ACB. The string `01` stops inside the tree, so return `Err`. If the tree has just one leaf, two `false` bits mean two copies of its symbol. A `true` bit is invalid in that tree.

## How much work did you do?

How many bits did you read? If you pack the bits into whole bytes, how will the decoder know which bits at the end are just padding?
