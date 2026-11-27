# Project 4 · NGordnet

Build a tool that answers two kinds of question. When did a written word become more frequent? Which concepts are more specific than a word, and which of those words were common in a chosen interval? A corpus index answers the first question. A graph and a join to that index answer the second.

## Open the starter

Open the course root's Cargo.toml as a Cargo project in IDEA. Work in `coursework/assignments/p4/src/lib.rs`. From the repository root run `cargo test -p cs61b-p4` and `cargo run -p cs61b-p4`. Open [the local query viewer](http://127.0.0.1:6144/) while the program runs. The first page draws a sample series. Query buttons call your Rust library and report which entry point still needs work. Restart the process after editing Rust. Stop it with Ctrl+C.

## Stages

- [4A · Frequency histories](4a.md) — week 12, build the corpus index and two displays.
- [4B · WordNet design](4b.md) — week 13, decide how words, senses and edges relate.
- [4C · Shared hyponyms](4c.md) — weeks 13–14, answer questions from the graph.
- [4D · Ranked results](4d.md) — week 15, combine the datasets.

The small files in `data/` are original fixtures with sparse IDs, a repeated edge, multiple word senses and a shared spelling. Work them out on paper. To try larger files, download the official dataset and copy your chosen word history, yearly totals, synsets and hyponym edges into one directory under the names `words.tsv`, `totals.csv`, `synsets.txt` and `edges.txt`. Pass that directory to `cargo run -p cs61b-p4 -- "path/to/data"`. Relative paths resolve from the launch directory. Keep large data outside the repository.

The viewer and plot renderer are provided infrastructure. Code, tests, design notes and experiments live in IDEA. · [Official data descriptions](https://sp26.datastructur.es/proj4/proj4-data/) · [Official testing notes](https://sp26.datastructur.es/proj4/proj4-testing/)
