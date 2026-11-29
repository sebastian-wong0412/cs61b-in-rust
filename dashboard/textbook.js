import { escapeHTML as esc, markdown, materialRoute } from "./reader.js";
import { completionMark } from "./completion.js";

const number = (n) => String(n).padStart(2, "0");
export function chapterLink(n, label) {
  return '<a href="#textbook/' + n + '">' + esc(label) + "</a>";
}

export function chapterForLecture(lecture, weeks) {
  // Some Berkeley lectures preview a structure weeks before the Rust implementation.
  const laterReading = { l5: 5, l6: 5, l7: 6, l9: 4 };
  return laterReading[lecture.id] ?? weeks.find(
    (week) => week.lectures.includes(Number(lecture.id.slice(1))),
  ).week;
}

export function contents(weeks) {
  const groups = [...new Set(weeks.map((w) => w.phase))];
  return '<div class="overline">Course reading</div><h1>Rust textbook</h1>' +
    '<p class="panel-note">Read the chapter for your week during its lecture or review block. Trace the example on paper, then try it in your Rust IDE.</p>' +
    groups.map((phase) => '<section class="book-part"><h2>' + esc(phase) + '</h2><ol start="' +
      weeks.find((w) => w.phase === phase).week + '">' +
      weeks.filter((w) => w.phase === phase).map((w) => "<li>" +
        chapterLink(w.week, w.title) + '<p>' + esc(w.goal) + "</p></li>").join("") +
      "</ol></section>").join("");
}

export async function readChapter(week, weeks, resources) {
  const n = week.week;
  const path = "textbook/" + number(n) + ".md";
  const response = await fetch("/" + path);
  if (!response.ok) throw Error("Could not load this textbook chapter. Reopen the course launcher after updating.");
  const body = markdown(await response.text(), path);
  const exercises = [...week.assignments, "quiz" + n].map((id) => {
    const item = resources[id];
    return '<a href="' + esc(materialRoute(item.path)) + '">' + esc(item.short + " · " + item.title) + completionMark(item, true) + "</a>";
  });
  return '<div class="book-reading"><nav class="controls" aria-label="Reading context">' +
    '<a class="secondary" href="#textbook">Contents</a><a class="secondary" href="#week/' + n +
    '">Week ' + number(n) + ' plan</a></nav><article class="reader"><div class="overline">Chapter ' +
    number(n) + " / " + esc(week.phase) + "</div>" + body +
    '<h2>In your workspace</h2><p class="links">' + exercises.join(" ") +
    '</p></article><nav class="week-foot" aria-label="Chapter navigation">' +
    (n > 1 ? chapterLink(n - 1, "← " + weeks[n - 2].title) : '<a href="#textbook">Contents</a>') +
    (n < weeks.length ? chapterLink(n + 1, weeks[n].title + " →") : '<a href="#progress">My progress →</a>') +
    "</nav></div>";
}
