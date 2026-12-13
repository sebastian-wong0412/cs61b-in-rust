// Optional maintainer check. Run from the repository root with Node 22.7+.
import assert from "node:assert/strict";
import { existsSync, readFileSync, readdirSync } from "node:fs";
import { catalog } from "../dashboard/catalog.js";
import { chapterForLecture } from "../dashboard/textbook.js";
import { judgeId, isWrittenAssessment, allChecksPassed, milestoneLabel } from "../dashboard/completion.js";
import { escapeHTML, markdown, rustExample } from "../dashboard/reader.js";

const read = path => JSON.parse(readFileSync(path, "utf8"));
const weeks = read("dashboard/weeks.json");
const official = read("dashboard/berkeley.json");
const checks = read("dashboard/lecture-questions.json");
const suites = read("grader/suites.json");
const files = new Set(readdirSync("starter/coursework", { recursive: true })
  .map(p => "coursework/" + p.replaceAll("\\", "/")));
const resources = catalog(official, weeks, files);
const units = new Set();
assert.equal(weeks.length, 22);
for (const [i, w] of weeks.entries()) {
  assert.equal(w.week, i + 1);
  assert.equal(w.tasks.length, 4);
  assert(w.lectureFocus);
  assert(w.tasks[3].refs.includes("quiz" + w.week));
  assert.equal(w.tasks.reduce((n, task) => n + task.minutes, 0), 480);
  assert(existsSync("textbook/" + String(w.week).padStart(2, "0") + ".md"));
  const ids = [
    ...w.assignments, ...w.tasks.flatMap(t => t.refs),
    ...w.discussions.map(n => "d" + n), ...w.lectures.map(n => "l" + n),
  ];
  for (const id of ids) {
    assert(resources[id], "Unknown Week " + w.week + " item " + id);
  }
}
for (const r of Object.values(resources)) {
  if (r.path) assert(files.has(r.path), "Missing handout " + r.path);
  if (r.group === "Lectures") {
    assert(chapterForLecture(r, weeks) > 0);
    assert.equal(checks[r.id]?.choices.filter(c => c.correct).length, 1, r.id);
  }
  const unit = judgeId(r);
  if (!unit) continue;
  assert(!units.has(unit), unit);
  units.add(unit);
  assert.equal(isWrittenAssessment(r), !(unit in suites), unit);
  assert(r.weeks.length, "Unassigned " + unit);
  const stage = suites[unit]?.milestone;
  if (stage) {
    assert.equal(r.weeks[0], stage.week, unit);
    const brief = readFileSync("starter/" + r.path, "utf8");
    assert(brief.includes("Week " + stage.week + " · " + stage.title), unit);
  }
}
for (const name of Object.keys(suites)) assert(units.has(name), name);
assert.equal(units.size, 67);
assert.match(markdown("1. First\n\n2. Second", "x.md"), /<ol start="2">/);

// The copy button must preserve indentation, literals, and angle brackets.
function checkSnippet(code) {
  const html = rustExample(code);
  const highlighted = html.match(/<code>([\s\S]*?)<\/code>/)[1];
  assert.equal(highlighted.replace(/<\/?span[^>]*>/g, ""), escapeHTML(code));
}
checkSnippet('    println!("<img> & \\"quoted\\""); // <tag>');
for (const { code } of Object.values(checks)) if (code) checkSnippet(code);
for (const { week } of weeks) {
  const chapter = readFileSync("textbook/" + String(week).padStart(2, "0") + ".md", "utf8");
  for (const [, code] of chapter.matchAll(/```rust\r?\n([\s\S]*?)```/g)) checkSnippet(code);
}

const full = { status: "passed", passed: 3, total: 3 };
const partial = { ...full, milestone: "Fixed-capacity ring", week: 3 };
assert(allChecksPassed(full));
assert(!allChecksPassed(partial));
assert(!allChecksPassed({ ...full, passed: 2 }));
assert.equal(milestoneLabel(partial), "Week 3 · 3/3 passed");
assert.equal(Object.keys(checks).length, 40);
console.log("Verified 22 weeks, 40 lecture checks and 67 graded units.");
