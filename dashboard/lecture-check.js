import { escapeHTML as esc } from "./reader.js";
import { chapterLink } from "./textbook.js";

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
    choices.join("") + '</fieldset><button class="primary" type="submit">Check answer</button>' +
    '<p class="check-feedback" role="status" aria-live="polite"></p></form>' +
    '<p>' + chapterLink(chapter, 'Review in the Rust textbook') + '</p></article></div>';
}

export function mountLectureCheck(form, question) {
  const feedback = form.querySelector(".check-feedback");
  form.addEventListener("change", () => {
    feedback.textContent = "";
    delete form.dataset.result;
  });
  form.addEventListener("submit", (event) => {
    event.preventDefault();
    const choice = question.choices[form.elements.answer.value];
    if (!choice) return;
    form.dataset.result = choice.correct ? "correct" : "retry";
    feedback.textContent = (choice.correct ? "Correct. " : "Try again. ") + choice.feedback;
  });
}
