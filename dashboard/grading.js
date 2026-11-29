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

function reportView(report) {
  if (!report) return "";
  const cases = report.cases || [];
  const time = new Date(report.checked_at).toLocaleString();
  const rows = cases
    .map((c) => {
      const name = esc(c.name.replaceAll("_", " "));
      const status = esc(c.status);
      const feedback = c.feedback ? "<pre>" + esc(c.feedback) + "</pre>" : "";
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
      ? "Enter whole numbers for the objective checkpoints. Save a draft or grade your answers."
      : "Save your Rust changes in your IDE, then run the checks against your local files.") +
    '</p><form class="grade-form">' +
    fields +
    '<div class="controls"><button type="submit" value="run" class="primary">' +
    (written ? "Grade answers" : "Run checks") +
    "</button>" +
    (written
      ? '<button type="submit" value="save" class="secondary">Save draft</button>'
      : "") +
    '</div></form><p class="grade-notice" role="status"></p><div class="grade-report"></div>';
  const form = host.querySelector("form"),
    notice = host.querySelector(".grade-notice");
  const controls = Array.from(form.elements);
  function update(next, message = "") {
    state = next;
    if (!state.running) receiveReport(unit, state.report);
    if (!panel.isConnected) return;
    controls.forEach((el) => (el.disabled = state.running));
    notice.textContent = state.running
      ? "Running local checks… You can leave this page and return."
      : state.error || message;
    host.querySelector(".grade-report").innerHTML = reportView(state.report);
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
      : {};
    controls.forEach((el) => (el.disabled = true));
    form.dataset.sending = "true";
    notice.textContent =
      action === "run" ? "Starting checks…" : "Saving draft…";
    try {
      update(
        await request(unit, action, body),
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
