import { escapeHTML as esc } from "./reader.js";
import { chapterLink } from "./textbook.js";

export const checkStoragePrefix = "cs61b.rust.quick-check.v1.";
export const questionRevisions = { l2: 2 };
const revisionOf = (id) => String(questionRevisions[id] ?? 1);
// Keep the answer available for this tab and its backup if browser storage is full or blocked.
const unsaved = new Map();

export function passedCheck(id) {
  if (unsaved.has(id)) return unsaved.get(id);
  try {
    return localStorage.getItem(checkStoragePrefix + id) === revisionOf(id);
  } catch {
    return false;
  }
}

export function storeCheck(id, passed) {
  try {
    if (passed) localStorage.setItem(checkStoragePrefix + id, revisionOf(id));
    else localStorage.removeItem(checkStoragePrefix + id);
    unsaved.delete(id);
    return true;
  } catch {
    unsaved.set(id, passed);
    return false;
  }
}

export function checkLabel(id) {
  return passedCheck(id) ? "Quick check · ✓ Completed" : "Quick check · 1 question";
}

export function lectureCheck(lecture, question, chapter) {
  const weeks = lecture.weeks.map((n) =>
    '<a class="secondary" href="#week/' + n + '">Week ' + String(n).padStart(2, "0") + '</a>');
  const choices = question.choices.map((choice, i) =>
    '<label class="check-choice"><input type="radio" name="answer" required value="' + i +
    '"><span>' + esc(choice.label) + '</span></label>');
  return '<div class="book-reading"><nav class="controls" aria-label="Lecture navigation">' +
    weeks.join(" ") + '<a class="secondary" href="#resources">Resource library</a></nav>' +
    '<article class="reader"><h1>' + esc(lecture.short) + ' · Quick check</h1>' +
    '<p class="muted">Berkeley lecture · ' + esc(lecture.title) + '</p>' +
    '<form class="lecture-check"><fieldset' + (question.code ? ' aria-describedby="check-example"' : '') +
    '><legend>' + esc(question.prompt) + '</legend>' +
    (question.code ? '<pre id="check-example"><code>' + esc(question.code) + '</code></pre>' : '') +
    '<div class="check-options">' + choices.join("") + '</div></fieldset><button class="primary" type="submit">Check answer</button>' +
    '<p class="check-feedback" role="status" aria-live="polite"></p></form>' +
    '<p>' + chapterLink(chapter, 'Review in the Rust textbook') + '</p></article></div>';
}

export function mountLectureCheck(form, id, question) {
  const feedback = form.querySelector(".check-feedback");
  function showCompleted(choice) {
    form.dataset.result = "correct";
    form.querySelector(".check-options").innerHTML =
      '<p class="check-answer"><strong>Your answer</strong> · ' + esc(choice.label) + '</p>';
    form.querySelector('button[type="submit"]').remove();
    feedback.innerHTML = '<strong>✓ Completed</strong> · ' + esc(choice.feedback);
  }
  if (passedCheck(id)) {
    showCompleted(question.choices.find((choice) => choice.correct));
    return;
  }
  form.addEventListener("change", () => {
    feedback.textContent = "";
    delete form.dataset.result;
  });
  form.addEventListener("submit", (event) => {
    event.preventDefault();
    const choice = question.choices[form.elements.answer?.value];
    if (!choice) return;
    if (choice.correct) {
      const saved = storeCheck(id, true);
      showCompleted(choice);
      if (!saved) feedback.append(" Browser storage is unavailable. Export your progress before closing this tab.");
      feedback.tabIndex = -1;
      feedback.focus({ preventScroll: true });
    } else {
      form.dataset.result = "retry";
      feedback.textContent = "Try again. " + choice.feedback;
    }
  });
}
