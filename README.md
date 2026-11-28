# CS 61B in Rust

Study Berkeley's Spring 2026 data structures course in Rust, with an English dashboard, local IDE exercises, and a **22-week schedule at eight hours per week**. The course starts after chapter 10 of *The Rust Programming Language* and the corresponding Rustlings exercises. This is an independent adaptation of [Berkeley CS 61B](https://sp26.datastructur.es/).

## Prerequisites

- **For the dashboard** — Python 3.10 or newer and a web browser. The dashboard uses only the Python standard library. [Download Python](https://www.python.org/downloads/)
- **For Rust exercises and grading** — install the current stable Rust toolchain, which includes Cargo. The labs use Rust 2024. [Install Rust with rustup](https://rustup.rs/)

Rust also needs a system linker. If yours is missing, use the setup for your platform. [Rust installation guide](https://doc.rust-lang.org/book/ch01-01-installation.html)

- **Windows** — accept rustup’s Visual Studio C++ Build Tools prompt.
- **macOS** — run `xcode-select --install` to install the Command Line Tools.
- **Linux** — install your distribution’s C build tools. On Ubuntu or Debian, run `sudo apt install build-essential`.

To check your setup, launch the dashboard below and select **Week 01 → HW01 → Open grader → Run checks**. The untouched starter should pass **1 of 3** checks. That score confirms Python, Cargo and the linker work together.

## Download and start

The course runs locally. Online lectures and slides require an internet connection.

1. [Download the ZIP](https://github.com/sebastian-wong0412/cs61b-in-rust/archive/refs/heads/main.zip) and extract it, or run:

   ```sh
   git clone https://github.com/sebastian-wong0412/cs61b-in-rust.git
   cd cs61b-in-rust
   ```

2. Open the launcher for your desktop from the course folder.

   - **Windows** — double-click `Study.cmd`.
   - **macOS** — double-click `Study.command` in Finder. You can close the Terminal window once the dashboard opens.
   - **Linux** — right-click `Study.sh` in your file manager and choose **Run as a Program** if available. If the file opens in an editor, run `sh ./Study.sh` from the course folder.

   On macOS and Linux, the terminal fallback `sh ./Study.sh` also works when a ZIP extractor drops executable permissions.

3. The first launch creates an editable `coursework/` directory and a root `Cargo.toml`. The browser opens the [local dashboard](http://127.0.0.1:6161/). Select **Start week 01**. The launcher can close immediately. The dashboard keeps running in the background, including after you close a browser tab.

4. Select **Exit course** in the top-right corner to stop the local server for all course tabs. If a check is running, wait for its result and select **Exit course** again. Your saved progress, drafts and grades are available the next time you launch. Use the same launcher to start again or reopen a running dashboard.

## Your first exercise in IDEA

1. Open the **root `Cargo.toml`** in IntelliJ IDEA with Rust support, or another Rust IDE.
2. In the dashboard, open **Week 01 → HW01 → Open grader**. Select **Run checks** to see how the starter behaves.
3. Edit and save `coursework/assignments/hw01/src/lib.rs` in your IDE. Select **Run checks** again to see the updated results. Each failing case includes its diagnostic output.

## Grade from the dashboard

- **Rust work:** open the homework, project stage or algorithm lab and select **Open grader → Run checks**. Compilation and testing run on your machine. You can navigate away and return to the result.
- **Written work:** open a discussion, quiz, exam or theory unit. Under **Open grader**, enter the numeric checkpoint responses. **Save draft** keeps them for later. **Grade answers** saves and checks them. Proofs, design and demonstrations have separate review prompts.
- **Results:** open **My progress → Local grades** to review results or choose another unit. Grades and drafts are saved in the Git-ignored `.study/` directory. Checking a submission does not change your study-block checkboxes.

The optional CLI also supports batch checks and JSON output. See the [grading guide](grader/README.md).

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

- **No browser window:** open the [local dashboard](http://127.0.0.1:6161/) after starting the launcher.
- **Port 6161 is in use:** run `sh ./Study.sh --port 6162` on macOS or Linux, or `py -3 study.py --background --open --port 6162` on Windows. Use the same browser and port on later visits to retain that progress record.
- **IDE cannot find the workspace:** run the launcher once or use `--init`, then open the generated manifest beside `study.py`.
- **Cargo cannot find a linker:** follow the [platform setup](#prerequisites), exit the dashboard and relaunch it.
- **Some tests are ignored:** the exercise brief explains when to enable each milestone. Several starters intentionally contain incomplete methods or a small debugging exercise.
