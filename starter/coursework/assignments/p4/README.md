# Project 4 · NGordnet

When did the word “crane” become more common in books? Does “crane” name a kind of bird, a kind of machine, or both? You'll build a search tool that answers questions about word counts and word meanings. In the last part, you'll combine the two.

## Open the starter

Open the course `Cargo.toml` in your IDE. Edit `coursework/assignments/p4/src/lib.rs`. Run the project with `cargo run -p cs61b-p4` and open [the local query viewer](http://127.0.0.1:6144/). You'll see a sample plot. Try a query. If a function is still unfinished, the viewer tells you where to start.

After editing Rust, stop the program with Ctrl+C and run it again. Use `cargo test -p cs61b-p4` to run the project's tests.

## Stages

- [4A · Frequency histories](4a.md) — week 12, build the corpus index and two displays.
- [4B · WordNet design](4b.md) — week 13, decide how words, senses and edges relate.
- [4C · Shared hyponyms](4c.md) — weeks 13–14, answer questions from the graph.
- [4D · Ranked results](4d.md) — week 15, combine the datasets.

Start with the small files in `data/`. Look for a repeated edge and two meanings of the same word. Notice that the IDs skip numbers.

**Optional larger data set.** Save the four official files in a separate folder outside this repository. Name them `words.tsv`, `totals.csv`, `synsets.txt` and `edges.txt`. Run `cargo run -p cs61b-p4 -- "path/to/data"`. Relative paths start in the folder where you ran the command.

The viewer already draws the chart. Your job is to supply the data and test your answers. [Official data descriptions](https://sp26.datastructur.es/proj4/proj4-data/) · [Official testing notes](https://sp26.datastructur.es/proj4/proj4-testing/)
