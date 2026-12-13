import { campus } from "./campus.js";
import { mountGrader } from "./grading.js";
import { allChecksPassed, completionMark, isWrittenAssessment, judgeId, milestoneLabel, paintCompletion } from "./completion.js";
import { checkLabel, checkStoragePrefix, questionRevisions, lectureCheck, mountLectureCheck, passedCheck, storeCheck } from "./lecture-check.js";
import { catalog } from "./catalog.js";
import { chapterForLecture, chapterLink, contents, readChapter } from "./textbook.js";
import { escapeHTML as esc, markdown, materialRoute } from "./reader.js";

const main = document.querySelector("#main"),
  side = document.querySelector("#side-content");
const dialog = document.querySelector("#search-dialog"),
  search = document.querySelector("#search-input");
const KEY = "cs61b.rust.progress.v1";
let weeks,
  lectureQuestions,
  gradeReports = null,
  gradeRevision = 0,
  resources,
  inventory,
  workspace,
  launcher,
  done = new Set(),
  renderId = 0,
  filter = "All",
  lastView = "",
  saveFailed = false;
const icons = {
  home: "M3 10 12 3l9 7v10H15v-6H9v6H3z",
  schedule: "M3 6h18v15H3z M7 3v5m10-5v5M3 11h18",
  assignments: "M5 4h14v17H5z M8 9h8m-8 4h8m-8 4h5",
  resources: "M3 5q5-2 9 1 4-3 9-1v14q-5-2-9 1-5-3-9-1z M12 6v14",
  textbook: "M5 3h14v18H6a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2m-2 16a2 2 0 0 1 2-2h13M8 7h8m-8 4h6",
  progress: "M4 20h17M6 16v-3m5 3V9m5 7V5",
  local: "M3 5h7l2 3h9v12H3z",
  next: "M3 12h17m-6-6 6 6-6 6",
  clock: "M21 12a9 9 0 1 1-18 0 9 9 0 1 1 18 0ZM12 7v5l3 2",
  stack: "m12 3 10 5-10 5L2 8zM2 12l10 5 10-5M2 16l10 5 10-5",
  ext: "M6 17 18 5m-9 0h9v9",
  search: "M16 16l5 5M18 10a8 8 0 1 1-16 0 8 8 0 1 1 16 0",
};
const icon = (id) =>
  '<svg class="ico" aria-hidden="true" viewBox="0 0 24 24"><path d="' +
  icons[id] +
  '"/></svg>';
const navNames = {
  home: "Course home",
  schedule: "Schedule",
  textbook: "Rust textbook",
  assignments: "Assignments",
  resources: "Resource library",
  progress: "My progress",
  workspace: "Local workspace",
};
const ext = (label, url) =>
  '<a target="_blank" rel="noopener noreferrer" href="' +
  esc(url) +
  '">' +
  esc(label) +
  "</a>";
const route = () => location.hash.slice(1) || "home";
const view = (id) => "#" + id;
const idOf = (w, i) => "w" + w.week + "-" + (i + 1);
const checked = (w, i) => done.has(idOf(w, i));
const complete = (w) => w.tasks.every((_, i) => checked(w, i));
const current = () =>
  weeks.find((w) => !complete(w)) || weeks[weeks.length - 1];
const minutes = (w) =>
  w.tasks.reduce((sum, t, i) => sum + (checked(w, i) ? t.minutes : 0), 0);
const dur = (m) =>
  m < 60
    ? m + "m"
    : Math.floor(m / 60) + "h" + (m % 60 ? " " + (m % 60) + "m" : "");
const wr = (n) => "#week/" + n;
const percent = (a, b) => Math.round((a * 100) / b);
const numbered = (n) => String(n).padStart(2, "0");
function reflectTheme() {
  const dark = document.documentElement.dataset.theme === "dark";
  const label = dark ? "Switch to light mode" : "Switch to dark mode";
  const toggle = document.querySelector('[data-action="theme"]');
  toggle.title = label;
  toggle.setAttribute("aria-label", label);
  document.querySelector('meta[name="theme-color"]').content = dark ? "#181c20" : "#faf9f6";
}
reflectTheme();
function notify(message) {
  const node = document.querySelector("#toast");
  node.textContent = message;
  clearTimeout(notify.timer);
  notify.timer = setTimeout(() => (node.textContent = ""), 2800);
}
function safeProgress(input) {
  if (input?.version !== 1 || !Array.isArray(input.completed))
    throw Error("Unrecognised progress format.");
  const allowed = new Set(
    weeks.flatMap((w) => w.tasks.map((_, i) => idOf(w, i))),
  );
  if (input.completed.some((k) => !allowed.has(k)))
    throw Error("The file contains unknown course tasks.");
  return new Set(input.completed);
}
function save() {
  try {
    localStorage.setItem(
      KEY,
      JSON.stringify({ version: 1, completed: [...done] }),
    );
    saveFailed = false;
  } catch {
    saveFailed = true;
    notify("Browser storage is unavailable. Export a backup in My progress.");
  }
}
function localLink(item, label) {
  return (
    '<a href="' +
    esc(materialRoute(item.path)) +
    '">' +
    esc(label || item.title) +
    completionMark(item, true) +
    "</a>"
  );
}
function refLink(id) {
  const r = resources[id];
  if (!r) return "";
  if (r.group === "Lectures") {
    const video = r.links.find(([k]) => k === "Video");
    if (video) return ext(r.short + " video", video[1]);
    return '<a href="#check/' + r.id + '">' + esc(r.short) + ' quick check</a>';
  }
  return r.path
    ? localLink(
        r,
        r.short +
          (["Lab", "Exam", "Key", "Guide"].includes(r.short) ? " · " + r.title : ""),
      )
    : ext(r.title, r.links[0][1]);
}
function tag(id) {
  const r = resources[id];
  if (!r) return "";
  return (
    '<a class="tag ' +
    (r.group === "Projects" ? "project" : r.group === "Exams" ? "exam" : "") +
    '" href="' +
    materialRoute(r.path) +
    '" title="' +
    esc(r.title) +
    '">' +
    esc(r.short === "Exam" ? r.title : r.short) +
    completionMark(r, true) +
    "</a>"
  );
}
function sidebar(active) {
  const links = Object.keys(navNames)
    .filter((k) => k !== "workspace")
    .map(
      (k) =>
        '<a class="side-link" ' +
        (k === active ? 'aria-current="page"' : "") +
        ' href="#' +
        k +
        '">' +
        icon(k) +
        " " +
        navNames[k] +
        "</a>",
    )
    .join("");
  const quick = [
    ["p0", "Particle simulator"],
    ["p2", "Array deque"],
    ["p1", "Linked deque"],
    ["p3", "Percolation"],
    ["p4a", "NGordnet"],
    ["p5a", "Build your own world"],
  ];
  side.innerHTML =
    '<div class="nav-title">Course</div><nav aria-label="Course navigation">' +
    links +
    '</nav><div class="nav-title">Projects</div><nav aria-label="Projects">' +
    quick
      .map(
        ([id, name]) =>
          '<a class="side-link" href="' +
          materialRoute(resources[id].path) +
          '"><span class="mini ' + id.slice(0, 2) + '">' +
          id.slice(0, 2).toUpperCase() +
          "</span>" +
          name +
          "</a>",
      )
      .join("") +
    '</nav><div class="side-bottom"><a class="side-link" ' +
    (active === "workspace" ? 'aria-current="page"' : "") +
    ' href="#workspace">' +
    icon("local") +
    " Local workspace</a></div>";
}
function taskList(w, withRefs = true) {
  return w.tasks
    .map(
      (t, i) =>
        '<div class="task ' +
        (checked(w, i) ? "completed" : "") +
        '"><input id="check-' +
        idOf(w, i) +
        '" type="checkbox" data-task="' +
        idOf(w, i) +
        '" ' +
        (checked(w, i) ? "checked" : "") +
        '><div><label for="check-' +
        idOf(w, i) +
        '">' +
        esc(t.title) +
        "</label>" +
        (withRefs
          ? '<div class="tiny-links">' + t.refs.map(refLink).join("") + "</div>"
          : "") +
        '</div><span class="duration">' +
        dur(t.minutes) +
        "</span></div>",
    )
    .join("");
}
function ledger() {
  return (
    '<div class="ledger" aria-label="Weekly progress">' +
    weeks
      .map(
        (w) =>
          '<a class="' +
          (complete(w)
            ? "done"
            : minutes(w)
              ? "started"
              : w === current()
                ? "current"
                : "") +
          '" href="' +
          wr(w.week) +
          '" aria-label="Week ' +
          w.week +
          ", " +
          dur(minutes(w)) +
          ' completed" title="Week ' +
          w.week +
          " · " +
          dur(minutes(w)) +
          ' of 8h"></a>',
      )
      .join("") +
    "</div>"
  );
}
function progressCard() {
  const m = weeks.reduce((s, w) => s + minutes(w), 0),
    cnt = weeks.filter(complete).length,
    total = weeks.length * 480,
    p = cnt === weeks.length ? 100 : Math.min(99, percent(m, total));
  const link = route() === "progress" ? "" :
    `<a class="text-link" href="#progress">Details ${icon("next")}</a>`;
  return `<section class="panel progress-panel">
    <div class="card-head"><h2>Course progress</h2>${link}</div>
    <div class="stats">
      <div class="progress-ring" role="progressbar" aria-label="Course progress"
           aria-valuemin="0" aria-valuemax="100" aria-valuenow="${p}">
        <svg viewBox="0 0 100 100" aria-hidden="true">
          <circle cx="50" cy="50" r="45"/>
          <circle cx="50" cy="50" r="45" pathLength="100" stroke-dasharray="${p} 100"/>
        </svg>
        <strong>${p}<small>%</small></strong>
      </div>
      <dl>
        <div><dt>Weeks</dt><dd>${cnt} <span>/ ${weeks.length}</span></dd></div>
        <div><dt>Study time</dt><dd>${dur(m)} <span>/ ${dur(total)}</span></dd></div>
      </dl>
    </div>
    <div class="ledger-label"><span>Week 01</span><span>Week ${weeks.length}</span></div>
    ${ledger()}
  </section>`;
}

function table(list) {
  return (
    '<div class="schedule"><div class="sched-row sched-label"><span>Week</span><span>Topic</span><span>Coursework</span><span>Progress</span></div>' +
    list
      .map(
        (w) =>
          '<div class="sched-row"><a class="mono" href="' +
          wr(w.week) +
          '">' +
          numbered(w.week) +
          '</a><a href="' +
          wr(w.week) +
          '">' +
          esc(w.title) +
          '</a><div class="tags">' +
          w.assignments
            .filter((id) => resources[id]?.short !== "Lab")
            .map(tag)
            .join("") +
          '</div><span class="status ' +
          (complete(w) ? "done" : "") +
          '">' +
          (complete(w)
            ? "Complete"
            : minutes(w)
              ? percent(minutes(w), 480) + "%"
              : "Not started") +
          "</span></div>",
      )
      .join("") +
    "</div>"
  );
}
function title(top, name, summary) {
  return (
    '<div class="page-title"><div class="overline">' +
    esc(top) +
    "</div><h1>" +
    esc(name) +
    "</h1><p>" +
    esc(summary) +
    "</p></div>"
  );
}
function home() {
  const w = current(),
    last = complete(w);
  const start = Math.min(w.week - 1, weeks.length - 4);
  const action = last ? "Review" : minutes(w) ? "Continue" : "Start";
  return `<section class="hero">
      <div class="hero-copy">
        <div class="overline">CS 61B <span>·</span> Spring 2026</div>
        <h1>Data Structures <em>in Rust</em></h1>
        <div class="hero-facts">
          <span>${icon("schedule")} ${weeks.length} weeks</span>
          <span>${icon("clock")} 8 hours / week</span>
          <span>${icon("stack")} 6 projects</span>
        </div>
        <div class="hero-actions">
          <a class="primary" href="${wr(w.week)}">${action} week ${numbered(w.week)} ${icon("next")}</a>
          <a class="hero-link" href="https://sp26.datastructur.es/" target="_blank" rel="noopener noreferrer">Berkeley course ${icon("ext")}</a>
        </div>
      </div>
      <div class="hero-art">${campus()}</div>
    </section>
    <div class="dashboard-grid">
      <section class="panel week-panel">
        <div class="card-head">
          <span class="overline">Week ${numbered(w.week)} &nbsp;·&nbsp; ${esc(w.phase)}</span>
          <a class="text-link" href="${wr(w.week)}">Week guide ${icon("next")}</a>
        </div>
        <h2>${esc(w.title)}</h2>
        ${taskList(w, false)}
      </section>
      ${progressCard()}
    </div>
    <div class="section-head">
      <h2>Course schedule</h2>
      <a class="text-link" href="#schedule">All ${weeks.length} weeks ${icon("next")}</a>
    </div>
    ${table(weeks.slice(start, start + 4))}`;
}

function resourceRecord(r, week) {
  const heading = r.path ? r.short + " · " + r.title : r.title;
  return (
    '<div class="record"><div><h3>' +
    esc(heading) +
    completionMark(r) +
    "</h3><p>" +
    esc(r.group) +
    (r.weeks.length ? " · Week " + r.weeks.join(", ") : "") +
    '</p></div><div class="links">' +
    (r.group === "Lectures"
      ? chapterLink(week ?? chapterForLecture(r, weeks), "Rust textbook") +
        '<a href="#check/' + r.id + '">' + checkLabel(r.id) + '</a>'
      : r.path
        ? '<a href="' + materialRoute(r.path) + '">' +
          (r.group === "Course resources" ? "Open guide" : r.group === "Labs" ? "Trace & optional lab" : "Open " + esc(r.short)) + "</a>"
        : "") +
    r.links.map(([label, url]) => ext(label.startsWith("Ch. ") ? "Berkeley " + label : label, url)).join("") +
    "</div></div>"
  );
}
function records(ids, week) {
  return (
    '<div class="list">' +
    ids
      .map((id) => resources[id])
      .filter(Boolean)
      .map((r) => resourceRecord(r, week))
      .join("") +
    "</div>"
  );
}
function filterBar(labels) {
  return (
    '<div class="filters" aria-label="Filter">' +
    labels
      .map(
        (x) =>
          '<button data-filter="' +
          esc(x) +
          '" aria-pressed="' +
          (x === filter) +
          '">' +
          esc(x) +
          "</button>",
      )
      .join("") +
    "</div>"
  );
}
function schedule() {
  const phases = ["All", ...new Set(weeks.map((w) => w.phase))];
  return (
    title(
      "Spring 2026",
      "Course schedule",
      "Plan for four study blocks each week, eight hours in all. Open a week to see what to watch, read and try in Rust.",
    ) +
    filterBar(phases) +
    table(weeks.filter((w) => filter === "All" || w.phase === filter))
  );
}
function library(isAssignments) {
  const groups = isAssignments
    ? ["All", "Homeworks", "Projects", "Labs", "Quizzes", "Exams"]
    : [
        "All",
        "Lectures",
        "Discussions",
        "Rust references",
        "Course resources",
        ...(Object.values(resources).some((r) => r.group === "Answer keys")
          ? ["Answer keys"]
          : []),
      ];
  const items = Object.values(resources).filter(
    (r) => groups.includes(r.group) && (filter === "All" || r.group === filter),
  );
  return (
    title(
      "Course materials",
      isAssignments ? "Assignments" : "Resource library",
      isAssignments
        ? "Open an assignment to see where to start. Write your Rust code in your IDE. Parts of the same project share a folder, so keep your earlier work."
        : "Watch a Berkeley lecture, try its one-question quick check, or open a Rust discussion sheet.",
    ) +
    filterBar(groups) +
    items.map((r) => resourceRecord(r)).join("")
  );
}
function weekPage(w) {
  const book = { 1: "book11", 4: "book13", 5: "book15", 12: "book12" }[w.week];
  return (
    '<a class="back" href="#schedule">← Course schedule</a>' +
    title("Week " + numbered(w.week) + " / " + w.phase, w.title, w.goal) +
    '<div class="dashboard-grid"><section class="panel blocks"><div class="card-head"><h2>Study blocks</h2><span class="mono">' +
    dur(minutes(w)) +
    ` / 8h</span></div><div class="meter"><span style="width:${percent(minutes(w), 480)}%"></span></div>` +
    taskList(w) +
    '</section><section class="panel reading-panel"><div class="overline">' + icon("resources") + ' Weekly reading</div><h2>What to try in Rust</h2><p>' +
    esc(w.bridge) +
    '</p><p class="book-entry">' + chapterLink(w.week, "Read textbook chapter " + w.week) +
    '</p></section></div><section class="reader weekly-review"><h2>Check your understanding</h2><p>' +
    esc(w.question) +
    "</p>" +
    '<p>Save the last 10 minutes of the week for the quiz. ' + localLink(resources["quiz" + w.week], "Open this week’s quiz") + "</p>" +
    (inventory.has("coursework/quizzes/keys/w" + numbered(w.week) + ".md")
      ? '<a href="' +
        materialRoute("coursework/quizzes/keys/w" + numbered(w.week) + ".md") +
        '">Read your local reasoning notes</a>'
      : "") +
    '</section><div class="section-head"><h2>Resources for this week</h2></div><h3 class="resource-group">Berkeley lectures &amp; quick checks</h3>' +
    '<p class="panel-note">' + esc(w.lectureFocus) + '</p>' +
    records(w.lectures.map((n) => "l" + n), w.week) +
    (w.discussions.length
      ? '<h3 class="resource-group">Discussions</h3>' +
        records(w.discussions.map((n) => "d" + n))
      : "") +
    '<h3 class="resource-group">Local coursework</h3>' +
    records(w.assignments) +
    (book
      ? '<h3 class="resource-group">The Rust Book</h3>' + records([book])
      : "") +
    '<div class="week-foot">' +
    (w.week > 1
      ? '<a href="' + wr(w.week - 1) + '">Previous week</a>'
      : "<span></span>") +
    (w.week < 22
      ? '<a href="' + wr(w.week + 1) + '">Next week</a>'
      : '<a href="#progress">Review progress</a>') +
    "</div>"
  );
}
function gradeLabel(report, item) {
  if (report.milestone) return milestoneLabel(report);
  const passedLabel = isWrittenAssessment(item) ? "Checkpoints passed" : "Completed";
  if (report.status === "error") return "Could not run checks";
  const label =
    {
      passed: allChecksPassed(report) ? passedLabel : "Incomplete",
      unanswered: "Awaiting answers",
      needs_work: "Needs work",
    }[report.status] || "Checked";
  return label + " · " + report.passed + "/" + report.total + " checks";
}
function gradePanel(item) {
  const id = judgeId(item);
  if (!id) return "";
  return (
    '<section class="reader grade-desk" tabindex="-1" data-grade-unit="' +
    esc(id) +
    '"><div class="overline">On this device</div><h2>Local grading' + completionMark(item) +
    '</h2><div class="grader-body">Loading checks…</div></section>'
  );
}
function gradePicker() {
  const options = Object.values(resources)
    .filter(judgeId)
    .map(
      (item) =>
        '<option value="' +
        esc(materialRoute(item.path)) +
        '">' +
        esc(item.short + " · " + item.title) +
        "</option>",
    )
    .join("");
  return (
    '<div class="controls grade-picker"><label for="pick-grade">Choose a unit</label><select id="pick-grade">' +
    options +
    '</select><button class="secondary" data-action="open-grading">Open grader</button></div>'
  );
}
let focusGrading = false;
function progress(grades) {
  const recent = Object.entries(grades).sort((a, b) =>
    String(b[1].checked_at).localeCompare(String(a[1].checked_at)),
  );
  const reports = recent
    .map(([id, report]) => {
      const item = Object.values(resources).find((r) => judgeId(r) === id);
      return (
        '<div class="record"><div>' +
        (item ? localLink(item, item.short + " · " + item.title) : esc(id)) +
        "</div><span>" +
        esc(gradeLabel(report, item)) +
        "</span></div>"
      );
    })
    .join("");
  return (
    title(
      "Personal study record",
      "My progress",
      "Check off a block when you finish it. The hours below come from the schedule. They don’t measure how long you had the page open.",
    ) +
    '<div class="dashboard-grid">' +
    progressCard() +
    '<section class="panel"><div class="overline">Backup</div><h2>Your study record</h2><p class="panel-note">' +
    (saveFailed
      ? "Browser storage is unavailable in this session. Export before closing."
      : "Progress is saved in this browser for this local address. Export it before clearing browser data or switching browsers.") +
    '</p><div class="controls" style="margin-top:16px"><button class="secondary" data-action="export">Export progress</button><button class="secondary" data-action="import">Restore backup</button><input hidden type="file" id="restore" accept="application/json,.json"></div></section></div>' +
    '<div class="section-head"><h2>Local grades</h2><button class="secondary" data-action="refresh-grades">Refresh results</button></div>' +
    gradePicker() +
    (reports || '<p class="muted">Grade a unit to see its result here.</p>') +
    '<div class="section-head"><h2>Weekly study record</h2></div>' +
    table(weeks)
  );
}
function workspacePage() {
  return (
    title(
      "IDE workflow",
      "Local workspace",
      "Open the root Cargo.toml in IntelliJ IDEA with Rust support. Use the dashboard to read and record your work.",
    ) +
    '<section class="reader"><h2>Open the course</h2><p>Choose File → Open in your IDE and select this directory.</p><pre>' +
    esc(workspace) +
    '</pre><button class="secondary" data-copy="' +
    esc(workspace) +
    '">Copy workspace path</button><h2>Study locally</h2><ol><li>Open the week plan, read the Rust textbook chapter and try a quick check after each lecture.</li><li>Follow an assignment link to its brief and examples.</li><li>Edit the file named in the instructions and save it. Back here, choose <strong>Open grader</strong> to test your work. You can also run <code>cargo check --workspace</code> from the course folder.</li><li>Mark the study block complete once you can explain your result.</li></ol><h2>Your files</h2><p>Write code and answers under <code>coursework/</code>. Git ignores this entire local workspace. The original templates live under <code>starter/</code>. Browser progress and exported backups stay on your device.</p></section>'
  );
}
async function reader(path, token) {
  if (!inventory.has(path)) throw Error("This course file is unavailable.");
  const response = await fetch(
    "/" + path.split("/").map(encodeURIComponent).join("/"),
  );
  if (!response.ok) throw Error("Could not read the course file.");
  const source = await response.text();
  if (token !== renderId) return;
  const item = Object.values(resources).find((r) => r.path === path);
  const parts = path.split("/"),
    base = parts.slice(0, -1).join("/");
  let family = base;
  if (parts[1] === "assignments") family = parts.slice(0, 3).join("/");
  const related = [...inventory].filter(
    (p) => p.startsWith(family + "/") && p !== path,
  );
  const sep = workspace.startsWith("/") ? "/" : "\\",
    full = workspace + sep + path.replaceAll("/", sep);
  const weekLinks = (item?.weeks || []).map((n) =>
    '<a class="secondary" href="' + wr(n) + '">Week ' + numbered(n) + '</a>'
  ).join("");
  const module = parts[1] === "labs" ? "src/" + item?.id + ".rs" : "src/lib.rs";
  const sourcePath = family + "/" + module;
  const copySource = item && inventory.has(sourcePath) && !["p4b", "p5a"].includes(item.id);
  const copyPath = copySource ? workspace + sep + sourcePath.replaceAll("/", sep) : full;
  const body = path.endsWith(".md")
    ? markdown(source, path)
    : "<pre><code>" + esc(source) + "</code></pre>";
  return (
    '<div class="reader-tools"><div class="controls">' +
    weekLinks +
    '<a class="secondary" href="#' +
    (["lectures", "discussions", "guides"].includes(parts[1])
      ? "resources"
      : "assignments") +
    '">Browse materials</a><button class="secondary" data-copy="' +
    esc(copyPath) +
    '">' + (copySource ? "Copy " + esc(module) + " path" : "Copy file path") + "</button>" +
    (item?.group === "Lectures"
      ? '<a class="secondary" href="#check/' + item.id + '">' + checkLabel(item.id) + '</a>'
      : "") +
    (judgeId(item)
      ? '<button class="primary" data-action="jump-grading">Open grader</button>'
      : "") +
    "</div><details><summary>Local files &amp; IDE path</summary><pre>" +
    esc(copyPath) +
    "</pre>" +
    (copySource ? '<button class="secondary" data-copy="' + esc(full) + '">Copy handout path</button>' : "") +
    '<div class="file-list">' +
    related
      .map(
        (p) =>
          '<a href="' +
          materialRoute(p) +
          '">' +
          esc(p.slice(family.length + 1)) +
          "</a>",
      )
      .join("") +
    '</div></details></div><article class="reader">' +
    completionMark(item) +
    body +
    "</article>" +
    gradePanel(item)
  );
}
function receiveReport(unit, report) {
  const previous = gradeReports?.[unit];
  if (gradeReports && previous?.checked_at === report?.checked_at &&
      previous?.milestone === report?.milestone &&
      previous?.status === report?.status && previous?.passed === report?.passed &&
      previous?.total === report?.total) return;
  gradeRevision++;
  gradeReports ??= {};
  if (report) gradeReports[unit] = report;
  else delete gradeReports[unit];
  paintCompletion(main, gradeReports);
  if (route() === "progress") render();
}
async function refreshGradeReports() {
  const revision = ++gradeRevision;
  const reports = await json("/api/grades").catch(() => null);
  if (revision === gradeRevision) gradeReports = reports;
}
async function render(scroll = false) {
  const token = ++renderId,
    hash = route(),
    [page, arg] = hash.split("/");
  if (page !== lastView) {
    filter = "All";
    lastView = page;
  }
  const group =
    page === "check" ? "resources" : page === "week"
      ? "schedule"
      : page === "read"
        ? ["lectures", "discussions", "guides"].includes(hash.split("/")[2])
          ? "resources"
          : "assignments"
        : page;
  const w = page === "week" ? weeks.find((w) => w.week === Number(arg)) : null;
  const chapter = page === "textbook" && weeks.find((week) => String(week.week) === arg);
  const lecture = page === "check" && resources[arg]?.group === "Lectures" ? resources[arg] : null;
  const name = lecture ? lecture.short + " / Quick check" : chapter ? "Rust textbook / " + chapter.title : w
    ? "Week " + numbered(w.week)
    : page === "read"
      ? "Course material"
      : navNames[page] || "Course home";
  document.title = name + " · CS 61B in Rust";
  document.querySelector("#crumb").innerHTML =
    '<a href="#home">CS 61B</a><span aria-hidden="true">›</span>' + esc(name);
  main.dataset.page = page;
  sidebar(group);
  try {
    let html;
    if (["home", "week", "schedule", "assignments", "resources", "read", "progress"].includes(page) || chapter)
      await refreshGradeReports();
    if (token !== renderId) return;
    if (page === "read")
      html = await reader(decodeURIComponent(hash.slice(5)), token);
    else if (lecture) {
      lectureQuestions ??= await json("/dashboard/lecture-questions.json");
      html = lectureCheck(lecture, lectureQuestions[arg], chapterForLecture(lecture, weeks));
    }
    else if (page === "week" && w) html = weekPage(w);
    else if (page === "textbook" && !arg) html = contents(weeks);
    else if (chapter) html = await readChapter(chapter, weeks, resources);
    else if (page === "schedule") html = schedule();
    else if (page === "resources" || page === "assignments")
      html = library(page === "assignments");
    else if (page === "progress") html = progress(gradeReports || {});
    else if (page === "workspace") html = workspacePage();
    else if (page === "home") html = home();
    else throw Error("This course page does not exist.");
    if (token === renderId) {
      main.innerHTML = html;
      paintCompletion(main, gradeReports);
      if (lecture) mountLectureCheck(main.querySelector(".lecture-check"), arg, lectureQuestions[arg]);
      const gradeDesk = main.querySelector("[data-grade-unit]");
      if (gradeDesk) mountGrader(gradeDesk, receiveReport);

      if (scroll) {
        window.scrollTo(0, 0);
        main.focus({ preventScroll: true });
      }
      if (focusGrading) {
        focusGrading = false;
        if (gradeDesk) {
          gradeDesk.focus({ preventScroll: true });
          gradeDesk.scrollIntoView({ block: "start" });
        }
      }
    }
  } catch (e) {
    if (token === renderId)
      main.innerHTML =
        "<h1>Unable to open material</h1><p>" +
        esc(e.message) +
        '</p><a href="#home">Course home</a>';
  }
}
function results() {
  const q = search.value.toLowerCase().trim();
  const entries = [
    ...weeks.map((w) => ({
      title: "Week " + numbered(w.week) + " · " + w.title,
      group: w.phase,
      url: wr(w.week),
    })),
    ...Object.values(resources).map((r) => ({
      title: r.short + " · " + r.title,
      group: r.group === "Lectures" ? "Lectures · Quick check" : r.group,
      url: r.group === "Lectures" ? "#check/" + r.id : r.path ? materialRoute(r.path) : r.links[0][1],
    })),
    ...weeks.map((w) => ({
      title: "Chapter " + numbered(w.week) + " · " + w.title,
      group: "Rust textbook · " + w.phase,
      url: "#textbook/" + w.week,
    })),
  ];
  const matches = entries
    .filter((e) => (e.title + " " + e.group).toLowerCase().includes(q))
    .slice(0, 32);
  document.querySelector("#search-results").innerHTML = matches.length
    ? matches
        .map(
          (e) =>
            '<a href="' +
            esc(e.url) +
            '" ' +
            (e.url.startsWith("http")
              ? 'target="_blank" rel="noopener noreferrer"'
              : "") +
            ">" +
            esc(e.title) +
            "<small>" +
            esc(e.group) +
            "</small></a>",
        )
        .join("")
    : '<p class="muted">No matching resources.</p>';
}
function openSearch() {
  if (!weeks) return;
  search.value = "";
  results();
  dialog.showModal();
  search.focus();
}
function exportData() {
  const passedQuickChecks = Object.values(resources)
    .filter((item) => item.group === "Lectures" && passedCheck(item.id))
    .map((item) => item.id);
  const url = URL.createObjectURL(
    new Blob(
      [JSON.stringify({ version: 1, completed: [...done].sort(), passedQuickChecks, questionRevisions }, null, 2)],
      { type: "application/json" },
    ),
  );
  const a = document.createElement("a");
  a.href = url;
  a.download = "cs61b-study-progress.json";
  a.click();
  setTimeout(() => URL.revokeObjectURL(url), 1000);
}
async function exitCourse(button) {
  const form = main.querySelector(".grade-form");
  if (form?.dataset.sending) {
    notify("Your submission is being saved. Try again in a moment.");
    return;
  }
  if (form?.dataset.dirty && !confirm("Exit with unsaved answers? Choose Cancel to save a draft first.")) return;
  button.disabled = true;
  try {
    const response = await fetch("/api/exit", {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: "{}",
    });
    const result = await response.json().catch(() => ({}));
    if (!response.ok || !result.closing)
      throw Error(result.error || "The dashboard could not exit. Refresh and try again.");
    document.querySelector(".shell").remove();
    document.body.insertAdjacentHTML("afterbegin",
      '<main class="session-ended" tabindex="-1"><h1>Course closed</h1>' +
      "<p>You can close this tab. To return, reopen the course with " +
      (launcher ? "<strong>" + esc(launcher) + "</strong>" : "the launcher in your course folder") +
      ".</p></main>");
    document.title = "Course closed · CS 61B in Rust";
    document.querySelector(".session-ended").focus();
  } catch (err) {
    notify(err.message);
    button.disabled = false;
  }
}
const menuToggle = document.querySelector('[data-action="menu"]');
function setMenu(open) {
  document.body.classList.toggle("menu-open", open);
  menuToggle.setAttribute("aria-expanded", String(open));
  if (open) (side.querySelector('[aria-current="page"]') || side.querySelector("a"))?.focus();
}
document.addEventListener("click", async (e) => {
  if (e.target.closest("#search-results a")) dialog.close();
  if (document.body.classList.contains("menu-open") &&
      (e.target.closest("aside a") || !e.target.closest("aside, .menu"))) setMenu(false);
  const b = e.target.closest("button");
  if (!b) return;
  if (b.dataset.filter) {
    filter = b.dataset.filter;
    render();
    return;
  }
  if (b.dataset.copy) {
    try {
      await navigator.clipboard.writeText(b.dataset.copy);
      notify("Path copied.");
    } catch {
      window.prompt("Copy this path", b.dataset.copy);
    }
    return;
  }
  switch (b.dataset.action) {
    case "copy-example": {
      const code = b.closest(".code-sample").querySelector("code").textContent;
      try {
        await navigator.clipboard.writeText(code);
        notify("Rust example copied.");
      } catch {
        notify("Select the code to copy it with your keyboard.");
      }
      break;
    }
    case "exit":
      await exitCourse(b);
      break;
    case "open-grading":
      focusGrading = true;
      location.hash = document.querySelector("#pick-grade").value;
      break;
    case "jump-grading": {
      const desk = main.querySelector("[data-grade-unit]");
      desk?.focus({ preventScroll: true });
      desk?.scrollIntoView({ block: "start" });
      break;
    }
    case "refresh-grades":
      render();
      break;
    case "menu":
      setMenu(!document.body.classList.contains("menu-open"));
      break;
    case "search":
      openSearch();
      break;
    case "theme": {
      const next =
        document.documentElement.dataset.theme === "dark" ? "light" : "dark";
      document.documentElement.dataset.theme = next;
      reflectTheme();
      try {
        localStorage.setItem("cs61b.theme", next);
      } catch {}
      break;
    }
    case "export":
      exportData();
      break;
    case "import":
      document.querySelector("#restore")?.click();
      break;
  }
});
document.addEventListener("change", async (e) => {
  if (e.target.dataset.task) {
    const field = e.target.id,
      id = e.target.dataset.task;
    // Merge another tab's last change even if its storage event is still queued.
    try {
      const raw = localStorage.getItem(KEY);
      if (!saveFailed && raw) done = safeProgress(JSON.parse(raw));
    } catch {}
    if (e.target.checked) done.add(id);
    else done.delete(id);
    save();
    await render();
    document.getElementById(field)?.focus({ preventScroll: true });
  }
  if (e.target.id === "restore" && e.target.files.length) {
    try {
      const backup = JSON.parse(await e.target.files[0].text());
      const restored = safeProgress(backup);
      const checks = backup.passedQuickChecks;
      if (checks !== undefined && (!Array.isArray(checks) ||
          checks.some((id) => typeof id !== "string" || resources[id]?.group !== "Lectures")))
        throw Error("The file contains an unknown lecture quick check.");
      if (
        confirm(
          "Replace this browser’s course progress with the selected backup?",
        )
      ) {
        done = restored;
        save();
        if (checks) {
          const passed = new Set(checks);
          for (const lecture of Object.values(resources).filter((r) => r.group === "Lectures")) {
            const shouldPass = passed.has(lecture.id) &&
              (backup.questionRevisions?.[lecture.id] ?? 1) === (questionRevisions[lecture.id] ?? 1);
            if (shouldPass === passedCheck(lecture.id)) continue;
            if (!storeCheck(lecture.id, shouldPass)) saveFailed = true;
          }
        }
        await render();
        notify(saveFailed ? "Progress restored for this tab. Browser storage is unavailable." : "Progress restored.");
      }
    } catch (err) {
      notify(err.message || "Could not restore this backup.");
    }
    e.target.value = "";
  }
});
search.addEventListener("input", results);
dialog.addEventListener("keydown", (e) => {
  if (e.key === "Escape") {
    e.preventDefault();
    dialog.close();
  } else if (e.key === "ArrowDown" || e.key === "ArrowUp") {
    const links = Array.from(dialog.querySelectorAll("#search-results a"));
    const index = links.indexOf(e.target);
    if (index < 0 && e.target !== search) return;
    const next = e.key === "ArrowDown" ? links[index + 1] : links[index - 1] || search;
    if (next) {
      e.preventDefault();
      next.focus();
    }
  }
});
document.addEventListener("keydown", (e) => {
  if (!main.isConnected) return;
  if (e.key === "Escape" && document.body.classList.contains("menu-open") && !dialog.open) {
    setMenu(false);
    menuToggle.focus();
  }
  if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "k") {
    e.preventDefault();
    if (dialog.open) dialog.close();
    else openSearch();
  }
});
function hasUnsavedAnswers() {
  return !!main.querySelector(".grade-form[data-dirty], .grade-form[data-sending]");
}
window.addEventListener("beforeunload", (event) => {
  if (main.isConnected && hasUnsavedAnswers()) {
    event.preventDefault();
    event.returnValue = true;
  }
});
window.addEventListener("hashchange", (event) => {
  if (main.isConnected && hasUnsavedAnswers() &&
      !confirm("Leave this page with unsaved answers? Cancel to save a draft first.")) {
    history.replaceState(null, "", event.oldURL);
    return;
  }
  setMenu(false);
  if (weeks && main.isConnected) render(true);
});
window.addEventListener("focus", async () => {
  if (!main.isConnected || !main.querySelector("[data-completion-unit]")) return;
  if (route() === "progress") await render();
  else {
    await refreshGradeReports();
    paintCompletion(main, gradeReports);
  }
});
window.addEventListener("storage", (e) => {
  if (weeks && main.isConnected && (e.key === null || e.key?.startsWith(checkStoragePrefix))) {
    const id = e.key?.slice(checkStoragePrefix.length);
    if (route().startsWith("check/") && (!id || route() === "check/" + id)) render();
    else {
      for (const link of main.querySelectorAll('.record a[href^="#check/"], .reader-tools a[href^="#check/"]')) {
        const lectureId = link.hash.slice("#check/".length);
        if (!id || id === lectureId) link.textContent = checkLabel(lectureId);
      }
    }
  }
  if ((e.key === KEY || e.key === null) && weeks && main.isConnected) {
    try {
      const currentRecord = localStorage.getItem(KEY);
      done = currentRecord ? safeProgress(JSON.parse(currentRecord)) : new Set();
      if (["home", "week", "schedule", "progress"].includes(route().split("/")[0])) render();
    } catch {}
  }
});
async function json(url) {
  const response = await fetch(url);
  if (!response.ok) throw Error("Could not load " + url);
  return response.json();
}
try {
  const [w, source, files, root] = await Promise.all([
    json("/dashboard/weeks.json"),
    json("/dashboard/berkeley.json"),
    json("/api/files"),
    json("/api/workspace"),
  ]);
  weeks = w;
  inventory = new Set(files);
  resources = catalog(source, weeks, inventory);
  workspace = root.path;
  launcher = root.launcher;
  if (launcher === "Study.command")
    document.querySelector(".search-button kbd").textContent = "⌘ K";
  try {
    const raw = localStorage.getItem(KEY);
    if (raw) done = safeProgress(JSON.parse(raw));
  } catch {
    saveFailed = true;
  }
  await render();
} catch (e) {
  main.innerHTML =
    "<h1>Course files unavailable</h1><p>" +
    esc(e.message) +
    "</p><p>Reopen the course using the launcher in your course folder.</p>";
}
