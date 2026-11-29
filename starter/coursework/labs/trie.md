# A Unicode scalar trie

Open the root Cargo.toml in your Rust-capable IDE. Edit `coursework/labs/src/trie.rs`. Use `cargo check -p cs61b-labs` while working. Write local examples or unit tests beside the code.

## In the weekly study block

Draw the four words below. Mark terminal nodes and list the completions of one prefix. The full implementation below is an optional programming lab. Its grader checks the entire implementation whenever you choose to attempt it.

## Predict before coding

Insert car, cart, cat and café on paper. Mark where each complete word ends. Predict the result for the prefix ca.

## Implement

Implement insertion, membership and prefix completion in trie.rs. Accept the empty string as a key, use char edges, preserve words on reinsertion and return lexicographic completions. The input is already normalised; do not silently change case.

## Check by hand and in your IDE

After inserting café and cat, contains("ca") is false and completions("caf") contains café. Inserting the empty string changes contains("") without creating a child.

## Explain your result

State the cost in the number of scalar values and the visited output subtree. What does using sorted child maps cost compared with a fixed alphabet array?
