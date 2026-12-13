<h1 align="center">CS 61B in Rust</h1>

<p align="center">An independent Rust study track for Berkeley’s Spring 2026 data structures course.</p>

<p align="center">
  <img alt="Language: Rust" src="https://img.shields.io/badge/Rust-stable-9C472C?style=flat-square">
  <img alt="Dashboard: Python 3.10 or newer" src="https://img.shields.io/badge/Python-3.10%2B-24577A?style=flat-square">
  <img alt="Pace: 22 weeks at 8 hours per week" src="https://img.shields.io/badge/22_weeks-8_h_per_week-957029?style=flat-square">
</p>

<p align="center">
  <a href="https://github.com/sebastian-wong0412/cs61b-in-rust/archive/refs/heads/main.zip"><strong>Download ZIP</strong></a> ·
  <a href="#download-and-start">Quick start</a> ·
  <a href="#inside-the-course">Course tour</a> ·
  <a href="https://sp26.datastructur.es/">Berkeley course site</a>
</p>

**Why learn CS 61B in Rust?** In Java, data structures are mostly boxes and arrows floating on a heap—the garbage collector cleans up the mess, so you rarely feel the real cost of your design choices. Rust takes off the training wheels. When the compiler refuses to let you create careless pointers, you’re forced to ask the questions that actually matter in systems and algorithms: *Who owns this data? Where does it live in memory? Why is one `O(1)` lookup ten times faster than another?* You don't just memorize Big-O in Rust—you build the intuition for why hardware cares about your code.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/screenshots/course-home-dark.png">
  <img width="100%" src="docs/screenshots/course-home.png" alt="CS 61B in Rust with the Berkeley skyline, the first week's four study blocks, course progress and the schedule.">
</picture>

<p align="center"><a href="docs/screenshots/course-home.png">Light mode</a> · <a href="docs/screenshots/course-home-dark.png">Dark mode</a> · <a href="#dashboard-tour">Dashboard tour</a></p>

Follow Berkeley’s lectures, then open a Rust starter in your IDE and test the same idea on your machine. You’ll build a deque with a circular array before tackling linked nodes and ownership. Later, you’ll use graph traversal to explore word meanings and find paths through a world you generate.

You can start this course with a basic understanding of Rust syntax.

## Download and start

1. Install **Python 3.10+** for the dashboard and **stable Rust with Cargo** for the exercises. [Prerequisites](#prerequisites)
2. [Download and extract the ZIP](https://github.com/sebastian-wong0412/cs61b-in-rust/archive/refs/heads/main.zip), or clone with `git clone https://github.com/sebastian-wong0412/cs61b-in-rust.git`.
3. Open the launcher in the course folder.

   | Windows | macOS | Linux |
   | --- | --- | --- |
   | Double-click `Study.cmd`. | Double-click `Study.command` in Finder. | Right-click `Study.sh` and choose **Run as a Program**, or run `sh ./Study.sh`. |

4. In the dashboard, choose **Start week 01**. In IntelliJ IDEA with Rust support, or your preferred Rust IDE, open the **root `Cargo.toml`** created by the launcher.

The dashboard runs in the background. You can close the launcher window or browser tab and come back later. **Exit course** stops the server for all course tabs. If a check is running, wait for the result and click it again. [Open the running dashboard](http://127.0.0.1:6161/)

### Your first green check

Open **Week 01 → HW01 → Open grader → Run checks**. The untouched starter passes **1 of 3** checks. Read one failure, edit `coursework/assignments/hw01/src/lib.rs` in your IDE, save it, then run the checks again.

When all the Rust checks pass, the assignment shows **☑ Completed** on its brief, in the assignments list and in the week plan. Written work shows **Checkpoints passed** for correct numeric answers. Review your reasoning and design separately. Saving a changed answer clears its previous result until you grade again.

P2, P3, P4C and P5C span multiple weeks. Use the **Week …** button to check just the current step, then **Run all checks** when you finish the project stage. Only the full run changes the completion mark. You can check off each study block independently.

## Inside the course

**22 weeks · 176 study hours · 6 projects.** Start with particle simulation, build array and linked deques, model percolation, query word histories in NGordnet, then design a replayable world in Build Your Own World.

- **Read the Rust textbook.** Open **Rust textbook** in the dashboard or follow the chapter link in your week plan. The 22 local chapters include worked examples you can run in your IDE, practice questions and links to the corresponding Berkeley reading. Reading fits inside the weekly eight hours. [Read the first chapter](textbook/01.md)
- **Follow the practice sequence.** The guide matches Rust assignments to their Berkeley counterparts, shows where to pause between milestones and identifies the optional programming labs. [Practice sequence and difficulty](starter/coursework/guides/practice-sequence.md)
- **Watch and check.** Each of Berkeley’s 40 lectures has a one-question **Quick check**. Pick an option and click **Check answer** for feedback. You can retry a missed question. Once you answer correctly, the check opens with your answer and its explanation whenever you return in the same browser. Slides, videos and 14 discussions are also linked from the weekly plan.
- **Build and test.** Work through 10 homework packets and short traces from 7 algorithm labs. Each lab also offers an optional full implementation. HW05, HW07 and HW10 provide local practice for topics whose official homework requires Gradescope access. Three projects include local viewers for inspecting your simulations and queries.
- **Check your understanding.** Use 22 weekly quizzes and 3 timed exams to revisit the material. Save a draft or grade the numeric checkpoints in the browser. Proofs and design decisions have separate review prompts. **My progress → Local grades** brings you back to your latest results. [Grading guide and optional CLI](grader/README.md)

### Dashboard tour

Select a screenshot to see it at full size. These examples use a fresh course copy with one sample study block checked off in Week 03.

| Plan your week | Read the Rust textbook |
| --- | --- |
| [![Week 03 in dark mode with four timed blocks and a circular array reading prompt.](docs/screenshots/week-plan.png)](docs/screenshots/week-plan.png) | [![Chapter 1 with a highlighted Hello, world! program and its output.](docs/screenshots/rust-textbook.png)](docs/screenshots/rust-textbook.png) |
| Follow the lecture links and see how much of the eight-hour plan you’ve covered. | Copy a runnable example into your IDE, then compare the output with the chapter. |
| **Try a Quick check** | **Run the local grader** |
| [![A Rust ownership question with three possible lines of code.](docs/screenshots/quick-check.png)](docs/screenshots/quick-check.png) | [![The HW01 starter passes one test and fails two. Each failed assertion shows both values and a link to the Rust output.](docs/screenshots/local-grader.png)](docs/screenshots/local-grader.png) |
| Predict which line compiles after a move. Retry a missed question or return to a saved explanation. | The untouched HW01 starter passes one of three checks. Compare the two values in each failed assertion and expand **Full Rust output** for the trace. |

## Prerequisites

- **Dashboard** — Python 3.10 or newer and a web browser. The dashboard uses Python’s standard library. [Download Python](https://www.python.org/downloads/)
- **Rust exercises** — current stable Rust and Cargo. The labs use Rust 2024. [Install Rust with rustup](https://rustup.rs/)
- **System linker** — on Windows, accept rustup’s Visual Studio C++ Build Tools prompt. On macOS, use `xcode-select --install`. On Ubuntu or Debian, use `sudo apt install build-essential` if the build tools are missing. [Rust installation guide](https://doc.rust-lang.org/book/ch01-01-installation.html)

## Where your work goes

| Location | What it holds |
| --- | --- |
| `starter/` | Versioned course templates. Everyone starts with the same files. |
| `coursework/` | Your editable Rust code, notes, tests and project saves. Git ignores this directory. |
| Root `Cargo.toml` and `Cargo.lock` | Your local IDE workspace, generated on first launch and ignored by Git. |
| `.study/` | Local grading reports, written drafts and grader build files. Git ignores this directory. |
| Browser storage | Your completed study blocks and passed lecture quick checks for this browser and local address. Both are included in **Export progress**. |

**Updating an existing checkout.** The launcher preserves your editable workspace. After updating the repository, close the dashboard and back up `coursework/`. Using your file manager, copy the updated handouts, examples and starter files you want from `starter/coursework/` to the matching paths in `coursework/`. To take the new HW02, copy its whole folder, including `src/main.rs`. Keep your solutions when merging changes to other assignments. Relaunch the dashboard. New downloads already include these files.

To move computers, back up `coursework/` and `.study/`, and select **My progress → Export progress** for the browser checklist. Use **Restore backup** in the new browser. To start fresh, extract the course into a new folder and use another port for a separate browser record.

<details>
<summary><strong>Troubleshooting</strong></summary>

- **Browser did not open.** Start the launcher and visit the [local dashboard](http://127.0.0.1:6161/).
- **The launcher opens as text or lost its executable permission.** On macOS or Linux, run `sh ./Study.sh` from the course folder.
- **Port 6161 is in use.** Use `sh ./Study.sh --port 6162` on macOS or Linux, or `py -3 study.py --background --open --port 6162` on Windows. Return to the same port to resume your browser record.
- **IDE cannot find the workspace.** Run the launcher once or use `study.py --init` with Python, then open the generated manifest beside `study.py`.
- **Cargo cannot find a linker.** Complete your [platform setup](#prerequisites), exit the dashboard and relaunch it.
- **Some tests are ignored.** The exercise brief explains when to enable each milestone’s tests. Several starters deliberately contain unfinished methods or a debugging exercise.

</details>

## Course credits

UC Berkeley’s CS 61B staff created the Spring 2026 course, lectures, slides and original assignments. This independent study edition adds the Rust sequence, local workspace, dashboard and grader. Linked course materials remain subject to their authors’ terms. [Berkeley course site](https://sp26.datastructur.es/) · [Course policies](https://sp26.datastructur.es/policies/)

## License

You may use, adapt and redistribute this project’s original work, including commercially. The following terms apply to contributions made for *CS 61B in Rust*.

- **Software** — the dashboard, launchers, grader, Rust starters, tests and code examples use **GPL-3.0-only**. When distributing a modified program, keep it under GPLv3. When distributing binaries, provide the corresponding source as the license specifies. [Software license](LICENSE)
- **Course materials** — all other original content, including the course sequence, prose, prompts, sample datasets, illustrations and screenshots, uses **CC BY-SA 4.0**. Credit *CS 61B in Rust* and its contributors, link to the license, indicate changes and share adaptations under the same or a compatible license. [Course materials license](LICENSES/CC-BY-SA-4.0.txt)

Berkeley’s materials and other third-party works keep their respective terms. For materials adapted from another source, the licenses above cover this project’s original contributions only.
