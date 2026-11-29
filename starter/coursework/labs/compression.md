# Prefix coding & decoding

Open the root Cargo.toml in your Rust-capable IDE. Edit `coursework/labs/src/compression.rs`. Use `cargo check -p cs61b-labs` while working. Write local examples or unit tests beside the code.

## In the weekly study block

Draw a three-leaf tree, encode a word and decode it by hand. Stop once you can explain when to return to the root. The full implementation below is an optional programming lab. Its grader checks the entire implementation whenever you choose to attempt it.

## Predict before coding

Combine weights 2, 3 and 5 using the Huffman rule. Give one valid code and its weighted bit cost. Ties may yield different codes.

## Implement

Implement decode in compression.rs. Use the provided Tree with leaves as bytes. Deterministically handle empty input, a single-symbol tree and an incomplete final code. On paper build a matching encoder table by walking the tree and write a round-trip example.

## Check by hand and in your IDE

For branches A=0, B=10, C=11, 01110 decodes to ACB. The input 01 ends in an unfinished branch and returns Err. For a single leaf, two false bits decode to two copies; a true bit is invalid.

## Explain your result

How many bit decisions does decoding take? How would a byte-packed file tell padding from payload?
