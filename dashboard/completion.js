import { escapeHTML as esc } from "./reader.js";

const gradedGroups = new Set(["Homeworks", "Labs", "Projects", "Quizzes", "Exams", "Discussions"]);

export function judgeId(item) {
  if (!item || !gradedGroups.has(item.group)) return null;
  return item.id.replace(/^(hw|quiz|d)(\d+)$/, (_, prefix, n) => prefix + n.padStart(2, "0"));
}

export function isWrittenAssessment(item) {
  return ["Quizzes", "Discussions", "Exams"].includes(item?.group) ||
    ["p4b", "p5a", "hw5", "hw7", "hw10"].includes(item?.id);
}

export function completionMark(item, compact = false) {
  const unit = judgeId(item);
  if (!unit) return "";
  const assessment = isWrittenAssessment(item) ? " data-checkpoints" : "";
  return '<span hidden' + assessment + ' data-completion-unit="' + esc(unit) + '" class="grade-mark' +
    (compact ? ' compact' : '') + '"><span class="grade-box" aria-hidden="true"></span>' +
    '<span class="grade-mark-label"></span></span>';
}

export function allChecksPassed(report) {
  return !report?.milestone && report?.status === "passed" && Number.isInteger(report.total) &&
    report.total > 0 && report.passed === report.total;
}

export function milestoneLabel(report) {
  const result = report.status === "error" ? "Grading error"
    : report.passed + "/" + report.total + " passed";
  return "Week " + report.week + " · " + result;
}

export function paintCompletion(root, reports) {
  for (const mark of root.querySelectorAll("[data-completion-unit]")) {
    const report = reports?.[mark.dataset.completionUnit];
    const complete = allChecksPassed(report);
    mark.hidden = !reports || (mark.classList.contains("compact") && !complete);
    if (mark.hidden) continue;
    let label = "Not graded";
    if (complete) label = mark.hasAttribute("data-checkpoints") ? "Checkpoints passed" : "Completed";
    else if (report?.milestone) label = milestoneLabel(report);
    else if (report?.status === "error") label = "Grading error";
    else if (report?.total === 0) label = "No checks run";
    else if (report) label = report.passed + "/" + report.total + " passed";
    mark.classList.toggle("complete", complete);
    mark.querySelector(".grade-box").textContent = complete ? "✓" : "";
    mark.querySelector(".grade-mark-label").textContent = label;
    mark.title = report?.milestone ? report.milestone + " · Full run pending"
      : complete ? "All " + report.total + " checks passed on the latest run" : label;
  }
}
