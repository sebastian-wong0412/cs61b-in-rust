const padded = (n) => String(n).padStart(2, "0");
export function catalog(official, weeks, inventory) {
  const all = {};
  function add(id, title, group, path, links = [], short = id.toUpperCase()) {
    all[id] = { id, title, group, path, links, short };
  }
  add("practiceguide", "Practice sequence and difficulty", "Course resources", "coursework/guides/practice-sequence.md", [], "Guide");
  for (const [id, lecture] of Object.entries(official.lectures)) {
    add(
      "l" + id,
      lecture.title,
      "Lectures",
      "coursework/lectures/l" + padded(id) + ".md",
      lecture.links,
      "L" + id,
    );
  }
  for (const [id, sheet] of Object.entries(official.discussions)) {
    add(
      "d" + id,
      sheet.title,
      "Discussions",
      "coursework/discussions/d" + padded(id) + ".md",
      sheet.links,
      "D" + id,
    );
  }
  const titles = [
    "Setup & tooling",
    "Loops and strings",
    "Recursive lists & debugging",
    "Local coding rehearsal",
    "Asymptotic analysis",
    "Binary search tree map",
    "Midterm II review",
    "Bucket hash map",
    "Left-leaning red-black set",
    "Final review",
  ];
  titles.forEach((title, i) => {
    const n = i + 1,
      id = "hw" + n;
    add(
      id,
      title,
      "Homeworks",
      "coursework/assignments/hw" + padded(n) + "/README.md",
      [
        [
          [5, 7, 10].includes(n) ? "Gradescope · sign-in" : "Original spec",
          official.assignments[id],
        ],
      ],
      "HW" + padded(n),
    );
  });
  const projects = {
    p0: "Particle simulator",
    p1: "Linked deque",
    p2: "Array deque",
    p3: "Percolation",
    p4a: "NGrams & time series",
    p4b: "WordNet design",
    p4c: "Hyponym queries",
    p4d: "Ranked WordNet queries",
    p5a: "World design",
    p5b: "World generation",
    p5c: "Interactivity & checkoff",
  };
  for (const [id, title] of Object.entries(projects)) {
    const path =
      id.length === 3
        ? "coursework/assignments/" + id.slice(0, 2) + "/" + id.slice(1) + ".md"
        : "coursework/assignments/" + id + "/README.md";
    add(id, title, "Projects", path, [
      ["Original spec", official.assignments[id]],
    ]);
  }
  for (const [id, slug, title] of [
    ["mid1", "midterm-1", "Midterm I"],
    ["mid2", "midterm-2", "Midterm II"],
    ["final", "final", "Final examination"],
  ]) {
    add(id, title, "Exams", "coursework/exams/" + slug + ".md", [], "Exam");
    const keyPath = "coursework/exams/keys/" + slug + ".md";
    if (inventory.has(keyPath)) add(
      id + "key",
      title + " marking guide",
      "Answer keys",
      keyPath,
      [],
      "Key",
    );
  }
  for (const [id, title] of Object.entries({
    heap: "Array min-heap",
    graph: "Traversal & DAGs",
    weighted: "Weighted paths & MSTs",
    trie: "Prefix trie",
    sort: "Stability & partitioning",
    radix: "Stable radix passes",
    compression: "Prefix codes & decoding",
  })) {
    add(id, title, "Labs", "coursework/labs/" + id + ".md", [], "Lab");
  }
  for (const [id, title, url] of [
    [
      "book11",
      "Writing automated tests",
      "https://doc.rust-lang.org/book/ch11-00-testing.html",
    ],
    [
      "book12",
      "File I/O & error handling",
      "https://doc.rust-lang.org/book/ch12-00-an-io-project.html",
    ],
    [
      "book13",
      "Processing items with iterators",
      "https://doc.rust-lang.org/book/ch13-02-iterators.html",
    ],
    [
      "book15",
      "Box and recursive types",
      "https://doc.rust-lang.org/book/ch15-01-box.html",
    ],
    ["berkeley", "Original course calendar", "https://sp26.datastructur.es/"],
    [
      "examarchive",
      "Berkeley exam archive",
      "https://sp26.datastructur.es/resources/exam-archive/",
    ],
    [
      "data",
      "NGordnet data & file formats",
      "https://sp26.datastructur.es/proj4/proj4-data/",
    ],
    [
      "collections",
      "Rust standard collections",
      "https://doc.rust-lang.org/std/collections/",
    ],
  ])
    add(
      id,
      title,
      id.startsWith("book") || id === "collections"
        ? "Rust references"
        : "Course resources",
      null,
      [["Open resource", url]],
      "Resource",
    );
  for (const w of weeks) {
    add(
      "quiz" + w.week,
      w.title + " self-check",
      "Quizzes",
      "coursework/quizzes/w" + padded(w.week) + ".md",
      [],
      "Quiz " + padded(w.week),
    );
  }
  for (const item of Object.values(all)) {
    item.weeks = weeks
      .filter(
        (w) =>
          w.tasks.some((task) => task.refs.includes(item.id)) ||
          w.assignments.includes(item.id) ||
          w.lectures.some((n) => "l" + n === item.id) ||
          w.discussions.some((n) => "d" + n === item.id),
      )
      .map((w) => w.week);
  }
  for (const w of weeks) all["quiz" + w.week].weeks = [w.week];
  return all;
}
