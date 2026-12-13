// Course files are local and may contain literal Rust, including <T> and &str.
export const escapeHTML = (value) =>
  String(value).replace(
    /[&<>"']/g,
    (c) =>
      ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" })[
        c
      ],
  );
export const materialRoute = (path) =>
  "#read/" + path.split("/").map(encodeURIComponent).join("/");
function inline(text, path) {
  const pattern = /(`[^`\n]+`|\*\*[^*]+\*\*|\[[^\]]+\]\([^\s)]+\))/g;
  return text
    .split(pattern)
    .map((s) => {
      if (s.startsWith("`") && s.endsWith("`"))
        return "<code>" + escapeHTML(s.slice(1, -1)) + "</code>";
      if (s.startsWith("**") && s.endsWith("**"))
        return "<strong>" + escapeHTML(s.slice(2, -2)) + "</strong>";
      const m = s.match(/^\[([^\]]+)\]\(([^\s)]+)\)$/);
      if (!m) return escapeHTML(s);
      try {
        const u = new URL(m[2], location.origin + "/" + path);
        if (!["http:", "https:"].includes(u.protocol)) return escapeHTML(m[1]);
        if (u.origin === location.origin) {
          if (!u.pathname.startsWith("/coursework/")) return escapeHTML(m[1]);
          return (
            '<a href="' +
            escapeHTML(materialRoute(decodeURIComponent(u.pathname.slice(1)))) +
            '">' +
            escapeHTML(m[1]) +
            "</a>"
          );
        }
        return (
          '<a target="_blank" rel="noopener noreferrer" href="' +
          escapeHTML(u.href) +
          '">' +
          escapeHTML(m[1]) +
          "</a>"
        );
      } catch {
        return escapeHTML(s);
      }
    })
    .join("");
}
// Highlight only the short Rust examples. Escape every piece, including literals.
export function rustExample(source, id = "") {
  const syntax = /\/\/[^\n]*|"(?:\\.|[^"\\\n])*"|'(?:\\.|[^'\\\n])'|\b(?:as|break|const|continue|else|enum|false|fn|for|if|impl|in|let|loop|match|mod|move|mut|pub|ref|return|self|struct|trait|true|type|use|where|while)\b|\b[A-Za-z_]\w*!(?=[([{])|\b[A-Za-z_]\w*(?=\()|\b(?:[A-Z]\w*|[iuf]\d+|usize|isize|bool|str|char|\d[\d_]*)\b/g;
  let output = "";
  let start = 0;
  for (const { 0: token, index } of source.matchAll(syntax)) {
    const kind = token.startsWith("//") ? "comment"
      : /^["']/.test(token) ? "string"
      : token.endsWith("!") || source[index + token.length] === "(" ? "call"
      : /^[A-Z0-9]|^(?:[iuf]\d+|usize|isize|bool|str|char)$/.test(token) ? "value"
      : "keyword";
    output += escapeHTML(source.slice(start, index)) +
      '<span class="rs-' + kind + '">' + escapeHTML(token) + '</span>';
    start = index + token.length;
  }
  return '<div class="code-sample"><div class="code-bar">Rust' +
    '<button type="button" data-action="copy-example" aria-label="Copy Rust example">' +
    '<svg class="ico" viewBox="0 0 24 24" aria-hidden="true"><rect x="8" y="8" width="12" height="13" rx="2"/><path d="M15 5V3H4v12h1"/></svg>Copy</button></div>' +
    '<pre' + (id ? ' id="' + escapeHTML(id) + '"' : '') + '><code>' + output +
    escapeHTML(source.slice(start)) + '</code></pre></div>';
}

export function markdown(source, path) {
  const lines = source.replace(/\r/g, "").split("\n"),
    out = [];
  let i = 0;
  const format = (s) => inline(s, path);
  const tableCells = (s) =>
    s
      .trim()
      .replace(/^\||\|$/g, "")
      .split("|")
      .map((t) => t.trim());
  const block = (s) =>
    !s.trim() || /^(#{1,6} |\s*[-*] |\s*\d+[.)] |\s*```|> |\|)/.test(s);
  while (i < lines.length) {
    let line = lines[i++];
    if (!line.trim()) continue;
    if (line.trimStart().startsWith("```")) {
      const code = [];
      while (i < lines.length && !lines[i].trimStart().startsWith("```"))
        code.push(lines[i++]);
      if (i < lines.length) i++;
      const sourceCode = code.join("\n");
      out.push(line.trim() === "```rust"
        ? rustExample(sourceCode)
        : "<pre><code>" + escapeHTML(sourceCode) + "</code></pre>");
      continue;
    }
    const heading = line.match(/^(#{1,6})\s+(.+)/);
    if (line === "<details>") {
      const summary = lines[i]?.match(/^<summary>(.+)<\/summary>$/);
      const end = lines.indexOf("</details>", i + 1);
      if (summary && end >= 0) {
        const answer = markdown(lines.slice(i + 1, end).join("\n"), path);
        out.push("<details><summary>" + format(summary[1]) + "</summary>" + answer + "</details>");
        i = end + 1;
        continue;
      }
    }
    if (heading) {
      const h = "h" + Math.min(4, heading[1].length);
      out.push("<" + h + ">" + format(heading[2]) + "</" + h + ">");
      continue;
    }
    if (/^\s*([-*_])\1{2,}\s*$/.test(line)) {
      out.push("<hr>");
      continue;
    }
    if (
      line.includes("|") &&
      i < lines.length &&
      /^\s*\|?\s*:?-{2,}/.test(lines[i])
    ) {
      i++;
      let t =
        "<table><thead><tr>" +
        tableCells(line)
          .map((x) => "<th>" + format(x) + "</th>")
          .join("") +
        "</tr></thead><tbody>";
      while (i < lines.length && lines[i].includes("|") && lines[i].trim()) {
        t +=
          "<tr>" +
          tableCells(lines[i++])
            .map((x) => "<td>" + format(x) + "</td>")
            .join("") +
          "</tr>";
      }
      out.push(t + "</tbody></table>");
      continue;
    }
    const li = line.match(/^\s*(?:([-*])|(\d+)[.)])\s+(.+)/);
    if (li) {
      const tag = li[1] ? "ul" : "ol",
        p = li[1] ? /^\s*[-*]\s+(.+)/ : /^\s*\d+[.)]\s+(.+)/;
      const entries = [li[3]];
      while (i < lines.length && p.test(lines[i]))
        entries.push(lines[i++].match(p)[1]);
      out.push(
        "<" +
          tag +
          (li[2] && li[2] !== "1" ? ' start="' + li[2] + '"' : "") +
          ">" +
          entries.map((x) => "<li>" + format(x) + "</li>").join("") +
          "</" +
          tag +
          ">",
      );
      continue;
    }
    if (line.startsWith("> ")) {
      out.push("<blockquote>" + format(line.slice(2)) + "</blockquote>");
      continue;
    }
    while (i < lines.length && !block(lines[i]))
      line += " " + lines[i++].trim();
    out.push("<p>" + format(line) + "</p>");
  }
  return out.join("\n");
}
