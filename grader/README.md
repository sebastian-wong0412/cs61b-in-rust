# Local grading

Use these checks as a second reader of your implementation. A passing check describes behaviour on the supplied cases. Your brief also asks about representation, complexity, debugging or design. Those parts have a separate review prompt.

## Use the grading panel

Start the dashboard with the [launcher for your platform](../README.md#download-and-start). Open a course unit and select **Open grader**, or use the unit picker under **My progress → Local grades**. For Rust, save your source in your IDE and click **Run checks**. For a written checkpoint, fill in the numbered responses and choose **Save draft** or **Grade answers**. The panel shows each check, compiler or timeout diagnostics, and the remaining manual review prompt. Return to the same unit to see its saved answers and latest report.

### When a project spans two weeks

| Project | First check | Full run also covers |
| --- | --- | --- |
| P2 · Week 3 | Fixed capacity, wraparound and moves | Resizing, equality and formatting |
| P3 · Week 8 | Union-find and opening sites | Connectivity, fullness and backwash |
| P4C · Week 13 | One-word reachability | Intersections across words |
| P5C · Week 19 | Movement and save/load | Route previews and committed walks |

Choose the week button in the panel for the first check. Its report is saved separately in `.study/milestones/`. Before the first full run, the dashboard shows a week number and the number of checks passed. Use **Run all checks** to update the assignment's completion mark. The CLI always runs the full suite.

## Optional CLI for Rust exercises

From the directory containing `grade.py`, run:

```sh
python3 grade.py list
python3 grade.py hw01
python3 grade.py p1 p2
python3 grade.py graph weighted
```

On Windows, use `py -3` wherever these examples use `python3`. Each Rust suite compiles against the corresponding crate in your editable `coursework/` directory. The checker prepares that workspace automatically on first use. The public contract tests are under `grader/checks/`. Each test runs in its own process with an eight-second execution limit. A failing or looping case does not prevent the next case from running.

For HW01, the starter passes the equality check but fails other cases. Read the reported input, reproduce it in your IDE, and rerun the command after your repair. The course dashboard's **My progress → Local grades** shows the most recent result after you refresh. The run never checks off a study block for you.

## Written checkpoints

```sh
python3 grade.py --prepare hw05
python3 grade.py hw05
```

The first command creates `.study/responses/hw05.json` and prints its location. Edit each `response` field in your IDE; leave the question IDs in place. Repeating preparation preserves existing responses. Run the second command to check them. You can also prepare all written sheets with `python3 grade.py --prepare all`.

HW05, HW07, HW10, both midterms, the final and the P4B and P5A design stages check numeric results from the numbered problems in their handouts. The 14 discussions and 22 quizzes use short follow-up questions. Blank responses count as unanswered. **Checkpoints passed** covers those numbers only. Review diagrams, code, proofs and design choices separately.

When you save an edited response sheet, the dashboard hides its earlier result until you grade it again. If an update adds new questions, running `--prepare` again adds the missing fields and preserves earlier answers.

## Running a set and reading results

- `python3 grade.py all` runs every registered suite. A new workspace normally produces incomplete and unanswered results.
- `python3 grade.py hw01 hw02 --json` prints structured reports. Exit status 0 means all selected checks passed, 1 means at least one failed, timed out or was unanswered, and 2 indicates a usage, build or execution error.
- Each report gives the name and result of each check, failure diagnostics where available, a timestamp, and a separate manual review item. The fraction counts equally weighted checks within that suite; it is not a Berkeley exam score.
- `.study/grades/` holds the most recent report for each unit. `.study/harnesses/` and `.study/build/` hold local Cargo build inputs and output. All three directories are ignored by Git. Reading the dashboard or running the grader does not send work to a server.

## What to review after the tests

| Work | Automatic checks | Review in your IDE or demo |
| --- | --- | --- |
| HW01–04, 06, 08, 09 | Public Rust contracts, edge cases, update semantics and structure-specific behaviour | Debugger use, complexity arguments and internal representations |
| P0, P1, P2, P3 | Grid transitions, model-based deque traces, resizing and connectivity | Visual behaviour, link/slot discipline and amortised costs |
| P4A, C, D | Sparse histories, per-sense reachability, vocabulary intersection and ranking | File format diagnostics, design decisions and browser output |
| P5B, C | Seed behaviour, connected terrain, movement, paths and save/load | Room design, HUD, rendering, custom features and user experience |
| Algorithm studio | Heap, traversal, weighted graphs, trie, sorting, radix and prefix-code contracts | Invariants and runtime justification |
| Discussions, quizzes, theory, exams and design documents | Companion numeric checkpoints | The written submission and its argument, code or design |
