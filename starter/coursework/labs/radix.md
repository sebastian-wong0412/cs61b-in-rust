# Stable radix passes

Open the root Cargo.toml in your Rust-capable IDE. Edit `coursework/labs/src/radix.rs`. Use `cargo check -p cs61b-labs` while working. Write local examples or unit tests beside the code.

## Predict before coding

Keys 0x0102, 0x0002 and 0x0101 have two bytes each. Attach a unique letter to each record and hand-simulate both passes.

## Implement

Implement pass in radix.rs with 256 counts, starting offsets and temporary storage. A record advances the output cursor for its byte bucket exactly once. The supplied sort runs low byte then high byte.

## Check by hand and in your IDE

Input [(258,'a'),(2,'b'),(257,'c'),(2,'d')] must end as [(2,'b'),(2,'d'),(257,'c'),(258,'a')]. Check stability after the first pass separately.

## Explain your result

Account for R counters and N records on one pass. Explain why this algorithm falls outside a lower bound on comparison-only sorting.
