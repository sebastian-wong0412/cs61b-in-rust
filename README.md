# CS 61B in Rust

Study Berkeley's Spring 2026 data structures course in Rust, with an English dashboard, local IDE exercises, and a **22-week schedule at eight hours per week**. The course starts after chapter 10 of *The Rust Programming Language* and the corresponding Rustlings exercises. This is an independent adaptation of [Berkeley CS 61B](https://sp26.datastructur.es/).

## Download and start

You need **Python 3.10+** to open the dashboard and **stable Rust with Cargo** to build the exercises. The dashboard uses the Python standard library and the Rust crates have no external dependencies. Install [Python](https://www.python.org/downloads/) and [Rust](https://rustup.rs/) if needed. The online lectures and slides require an internet connection.

1. [Download the ZIP](https://github.com/sebastian-wong0412/cs61b-in-rust/archive/refs/heads/main.zip) and extract it, or run:

   ```sh
   git clone https://github.com/sebastian-wong0412/cs61b-in-rust.git
   cd cs61b-in-rust
   ```

2. **Windows:** double-click `Study.cmd` in the extracted or cloned folder. **macOS or Linux:** open a terminal in that folder and run:

   ```sh
   python3 study.py --open
   ```

3. The first launch creates an editable `coursework/` directory and a root `Cargo.toml`. The browser opens the [local dashboard](http://127.0.0.1:6161/). Select **Start week 01**. Leave the terminal open during the session. Press **Ctrl+C** to stop the server.

## Your first exercise in IDEA

Open the **root `Cargo.toml`** with IntelliJ IDEA and Rust support, or another Rust IDE. Select `coursework/assignments/hw01/README.md`, then open `coursework/assignments/hw01/src/lib.rs`. From the repository root run:

```sh
cargo test -p cs61b-hw01 --offline
```

The starter smoke test should pass. A separate regression example is marked ignored. Run it explicitly, reproduce the bug, and fix it in your local exercise:

```sh
cargo test -p cs61b-hw01 --offline -- --ignored
```

To prepare the IDE workspace without launching the dashboard, run `python3 study.py --init` (Windows: `py -3 study.py --init`). To check all starter packages, run `cargo test --workspace --all-targets --offline`.

## Grade an exercise

Run `python3 grade.py hw01` from the repository root, or `py -3 grade.py hw01` on Windows. The command tests your editable Rust crate and prints a result for each case. Start with `grade.py list` to see all unit IDs. For a written unit, run `python3 grade.py --prepare hw05`, fill in the local response sheet, then run `python3 grade.py hw05`. Written checkpoints cover objective questions; proofs, design and demonstrations have separate review prompts.

Open **My progress → Local grades** to see the latest results. Reports and responses live under the Git-ignored `.study/` directory. See the [grading guide](grader/README.md) for batch commands, coverage and feedback.

## Where your work goes

| Location | Purpose |
| --- | --- |
| `starter/` | Versioned distribution templates. Every learner downloads the same starting point. |
| `coursework/` | Your editable exercises, notes, written answers, local tests, and project saves. Git ignores the entire directory. |
| Root `Cargo.toml` and `Cargo.lock` | Your generated Cargo workspace, also ignored by Git. |
| Browser storage | Completed study blocks. Use **My progress → Export progress** to back up or transfer your record. |
| `.study/` | An optional ignored folder for personal backups. The standard `cs61b-study-progress*.json` export filename is also ignored anywhere in the repository. |

Edit the files under **`coursework/`**. Relaunching the dashboard reuses your existing work. You can verify the separation after an edit with `git status --short` and `git check-ignore coursework/assignments/hw01/src/lib.rs`. Keep a separate backup of `coursework/` and any exported progress you want to retain. To start over while keeping your current work, extract the ZIP or clone the repository into a **new folder**. Use another port if you also want a fresh browser progress record.

## What you get

- **40 lecture companions and 14 discussions** with Rust prompts and direct links to the original Berkeley materials.
- **10 homework packets, 7 algorithm labs, 22 weekly quizzes, and 3 timed exams.** Worked answers are kept local. The public starter includes question prompts, example inputs and outputs, and runnable checks. HW05, HW07, and HW10 are original practice packets for topics whose official assignments require Gradescope access.
- **6 projects:** particle simulation, array deque, linked deque, percolation, NGordnet, and Build Your Own World. Follow the dashboard order, including P2 before P1. Launch the local viewers with `cargo run -p cs61b-p0`, `cargo run -p cs61b-p4`, or `cargo run -p cs61b-p5` and open the address printed by the program.
- **A searchable dashboard** with weekly budgets, checklists, links to local files, progress export/import and local grading results. All coding takes place in your IDE.

## If something does not open

- **No browser window:** open the local address printed in the terminal.
- **Port 6161 is in use:** run `python3 study.py --port 6162 --open` (Windows: `py -3 study.py --port 6162 --open`). Use the same browser and port on later visits to retain that progress record.
- **IDE cannot find the workspace:** run the launcher once or use `--init`, then open the generated manifest beside `study.py`.
- **Cargo cannot find a linker:** complete the platform toolchain setup specified by the [Rust installer](https://www.rust-lang.org/tools/install), then reopen your terminal.
- **Some tests are ignored:** the exercise brief explains when to enable each milestone. Several starters intentionally contain incomplete methods or a small debugging exercise.
