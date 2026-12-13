# Project 5 · Build Your Own World

Pick a number, called a **seed**, and use it to build a world. Can you get the same map again from the same number? Next, let the player walk around, save the game and pick up where they left off.

Open the course's `Cargo.toml` in IDEA. Run `cargo run -p cs61b-p5` from the course folder and open [the game viewer](http://127.0.0.1:6155/). Choose a seed and select **New world**. Use WASD to walk around the practice room. Hover over a tile to see what it is, then click a destination.

You'll see prompts for path previews and saving until you add those features. Press Ctrl+C to stop the game. Run `cargo test -p cs61b-p5` to check the grid and see whether using the same seed gives you the same starting world.

Work in `coursework/assignments/p5/src/lib.rs`. You can split the code into modules for generating the map, finding a path and saving the game. The viewer handles keys, clicks and drawing for you. It gives new symbols a default color. When `Game::save` succeeds, the viewer writes `world-save.txt` beside this file. That save stays on your computer.

- [5A · Plan a game you can replay](5a.md) — week 17.
- [5B · Generate connected worlds](5b.md) — week 18.
- [5C · Move, find a path and save the game](5c.md) — weeks 19–21.

Finish with a three-minute demonstration and a comparison with your first design sketch. Keep a seed and input sequence for every bug you fix. · [Original specification](https://sp26.datastructur.es/proj5/proj5a/)
