import { escapeHTML as esc } from "./reader.js";

async function request(unit, action, body) {
  const url =
    "/api/grading/" + encodeURIComponent(unit) + (action ? "/" + action : "");
  const options = action
    ? {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify(body),
      }
    : {};
  const response = await fetch(url, options);
  const data = await response.json().catch(() => ({}));
  if (!response.ok)
    throw new Error(
      data.error ||
        "Could not contact the local grader. Reopen the course launcher and try again.",
    );
  return data;
}

// Preserve Rust's left/right order. A test may put the expected value on either side.
function feedbackView(output) {
  if (!output) return "";
  const full = "<pre>" + esc(output) + "</pre>";
  const pair = output.match(
    /assertion `left == right` failed[^\n]*\n\s*left: ([^\r\n]+)\r?\n\s*right: ([^\r\n]+)/,
  );
  if (!pair) return full;
  return '<div class="comparison"><span>Left <code>' + esc(pair[1]) +
    '</code></span><span>Right <code>' + esc(pair[2]) +
    '</code></span></div><details><summary>Full Rust output</summary>' + full + "</details>";
}

function reportView(report) {
  if (!report) return "";
  const cases = report.cases || [];
  const time = new Date(report.checked_at).toLocaleString();
  const scope = report.milestone ? esc(report.milestone) + " · " : "";
  const rows = cases
    .map((c) => {
      const name = esc(c.name.replaceAll("_", " "));
      const status = esc(c.status);
      const feedback = feedbackView(c.feedback);
      return (
        '<li><span class="grade-status" data-status="' +
        status +
        '">' +
        status +
        "</span><div><strong>" +
        name +
        "</strong>" +
        feedback +
        "</div></li>"
      );
    })
    .join("");
  return (
    '<div class="grade-results"><h3>' +
    scope +
    (report.status === "error"
      ? "Could not run checks"
      : esc(report.passed) + " of " + esc(report.total) + " checks passed") +
    "</h3><small>Last run · " +
    esc(time) +
    "</small>" +
    (report.error ? "<pre>" + esc(report.error) + "</pre>" : "") +
    (rows ? "<ul>" + rows + "</ul>" : "") +
    (report.review
      ? "<p><strong>Review separately</strong> · " + esc(report.review) + "</p>"
      : "") +
    "</div>"
  );
}

export async function mountGrader(panel, receiveReport) {
  const unit = panel.dataset.gradeUnit;
  const host = panel.querySelector(".grader-body");
  let state;
  try {
    state = await request(unit);
  } catch (error) {
    host.textContent = error.message;
    const retry = document.createElement("button");
    retry.className = "secondary";
    retry.textContent = "Retry";
    retry.onclick = () => mountGrader(panel, receiveReport);
    host.append(" ", retry);
    return;
  }
  if (!panel.isConnected) return;
  const written = Array.isArray(state.questions);
  const milestone = state.milestone;
  const fields = (state.questions || [])
    .map(
      (q) =>
        '<label class="grade-field"><span>' +
        esc(q.prompt) +
        '</span><input type="text" inputmode="numeric" maxlength="33" pattern="-?[0-9]{1,32}" name="' +
        esc(q.id) +
        '" value="' +
        esc(q.response ?? "") +
        '" placeholder="Whole number"></label>',
    )
    .join("");
  host.innerHTML =
    "<p>" +
    (written
      ? state.handout
        ? "Use your answers to the numbered problems above. Enter whole numbers here. Check your code, diagrams and reasoning separately."
        : "Try these short follow-up questions after the worksheet. Save a draft or check your answers."
      : milestone
        ? "Save your code in your IDE. Use the week button to check how far you’ve got. Choose Run all checks when you finish the project stage."
        : "Save your code in your IDE, then choose Run checks. You'll see a result for each test here.") +
    '</p><form class="grade-form">' +
    fields +
    '<div class="controls">' +
    (milestone
      ? '<button type="submit" value="milestone" class="secondary">Week ' +
        esc(milestone.week) + " · " + esc(milestone.title) + "</button>"
      : "") +
    '<button type="submit" value="run" class="primary">' +
    (written ? "Grade answers" : milestone ? "Run all checks" : "Run checks") +
    "</button>" +
    (written
      ? '<button type="submit" value="save" class="secondary">Save draft</button>'
      : "") +
    '</div></form><p class="grade-notice" role="status"></p><div class="grade-report"></div>';
  const form = host.querySelector("form"),
    notice = host.querySelector(".grade-notice");
  const controls = Array.from(form.elements);
  function update(next, message = "") {
    if (written && next.revision !== state.revision && !form.dataset.dirty) {
      for (const q of next.questions) form.elements.namedItem(q.id).value = q.response ?? "";
    }
    state = next;
    if (!state.running) receiveReport(unit, state.report ?? state.milestone_report);
    if (!panel.isConnected) return;
    controls.forEach((el) => (el.disabled = state.running));
    notice.textContent = state.running
      ? "Running local checks… You can leave this page and return."
      : state.error || message;
    const partial = state.milestone_report;
    const showPartial = partial && (!state.report || partial.checked_at > state.report.checked_at);
    host.querySelector(".grade-report").innerHTML = showPartial
      ? reportView(partial) + (state.report
        ? "<details><summary>Last full run</summary>" + reportView(state.report) + "</details>"
        : "")
      : reportView(state.report);
  }
  async function poll() {
    // A run can finish after the learner has returned to the assignment list.
    while (state.running) {
      await new Promise((resolve) => setTimeout(resolve, 650));
      update(await request(unit), "Grading complete.");
    }
  }
  function failure(error) {
    notice.textContent = error.message;
    controls.forEach((el) => (el.disabled = false));
  }
  form.addEventListener("input", () => {
    form.dataset.dirty = "true";
    notice.textContent = "Unsaved answers";
  });
  form.addEventListener("submit", async (event) => {
    event.preventDefault();
    const action = event.submitter?.value || "run";
    const body = written
      ? {
          answers: Object.fromEntries(new FormData(form)),
          revision: state.revision,
        }
      : action === "milestone" ? { milestone: true } : {};
    controls.forEach((el) => (el.disabled = true));
    form.dataset.sending = "true";
    notice.textContent =
      action === "save" ? "Saving draft…" : "Starting checks…";
    try {
      update(
        await request(unit, action === "milestone" ? "run" : action, body),
        action === "save" ? "Draft saved on this device." : "Grading complete.",
      );
      delete form.dataset.dirty;
      delete form.dataset.sending;
      await poll();
    } catch (error) {
      delete form.dataset.sending;
      failure(error);
    }
  });
  update(state);
  try {
    await poll();
  } catch (error) {
    failure(error);
  }
}
