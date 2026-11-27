# Project 5 · Build Your Own World

Build a seeded tile world, then make it playable and resumable. The same game state drives keyboard steps, clicks, animation ticks and a save/load boundary.

Open the root Cargo.toml in IDEA. From the repository root run `cargo run -p cs61b-p5`, then open [the game viewer](http://127.0.0.1:6155/). Select a seed, choose New world, move with WASD, hover to inspect a tile and click a destination. The practice room demonstrates the adapter. Path preview and persistence display prompts until implemented. Stop the Rust process with Ctrl+C. Run `cargo test -p cs61b-p5` to check the grid and initial reproducibility.

Edit `coursework/assignments/p5/src/lib.rs` in IDEA. Add Rust modules for generation, pathfinding and persistence as needed. The supplied game viewer translates keyboard and mouse gestures into Rust calls. A new glyph automatically gets a fallback color. The save adapter writes world-save.txt beside this README when Game::save succeeds. This personal file is ignored by Git.

- [5A · Design a deterministic simulation](5a.md) — week 17.
- [5B · Generate connected worlds](5b.md) — week 18.
- [5C · Interaction, paths and persistence](5c.md) — weeks 19–21.

Finish with a three-minute demonstration and a comparison with your first design sketch. Keep a seed and input sequence for every bug you fix. · [Original specification](https://sp26.datastructur.es/proj5/proj5a/)
