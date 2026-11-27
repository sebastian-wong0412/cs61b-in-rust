use cs61b_p4::{popular, NGrams, Weights, WordNet};
use std::collections::HashMap;
use std::fmt::Write as _;
use std::fs::File;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::time::Duration;

fn escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

fn decode(s: &str) -> Option<String> {
    let bytes = s.as_bytes();
    let mut result = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'+' => result.push(b' '),
            b'%' => {
                let a = (*bytes.get(i + 1)? as char).to_digit(16)?;
                let b = (*bytes.get(i + 2)? as char).to_digit(16)?;
                result.push((16 * a + b) as u8);
                i += 2;
            }
            byte => result.push(byte),
        }
        i += 1;
    }
    String::from_utf8(result).ok()
}

fn chart(series: &[(String, Weights)]) -> String {
    let years = series.iter().flat_map(|(_, values)| values.keys().copied());
    let Some(first) = years.clone().min() else {
        return "<p>No observations in this interval.</p>".into();
    };
    let last = years.max().unwrap_or(first);
    let peak = series
        .iter()
        .flat_map(|(_, v)| v.values().copied())
        .fold(0.0_f64, f64::max);
    let mut svg = format!("<svg viewBox='0 0 640 240' role='img' aria-label='Relative frequency by year'><path d='M65 12V200H610' fill='none' stroke='currentColor'/><text x='4' y='22'>{peak:.3}</text><text x='65' y='224'>{first}</text><text x='570' y='224'>{last}</text>");
    let mut labels = String::new();
    for (i, (word, values)) in series.iter().enumerate() {
        let color = ["#704bb4", "#196258", "#a04314", "#335991"][i % 4];
        let mut points = String::new();
        let mut dots = String::new();
        for (&year, &value) in values {
            let x = 65.
                + 530. * (f64::from(year) - f64::from(first))
                    / (f64::from(last) - f64::from(first)).max(1.);
            let y = 200. - if peak > 0. { 180. * value / peak } else { 0. };
            write!(points, "{x:.1},{y:.1} ").unwrap();
            write!(
                dots,
                "<circle cx='{x:.1}' cy='{y:.1}' r='3' fill='{color}'/>"
            )
            .unwrap();
        }
        write!(
            svg,
            "<polyline points='{points}' stroke='{color}' fill='none'/>{dots}"
        )
        .unwrap();
        write!(labels, "<li style='color:{color}'>{}</li>", escape(word)).unwrap();
    }
    format!("{svg}</svg><ul>{labels}</ul>")
}

struct Corpus {
    grams: Result<NGrams, String>,
    net: Result<WordNet, String>,
}

fn render(corpus: &Corpus, target: &str) -> Result<String, String> {
    let (_, query) = target.split_once('?').unwrap_or((target, ""));
    let mut fields = HashMap::new();
    for (key, val) in query.split('&').filter_map(|part| part.split_once('=')) {
        fields.insert(key, decode(val).ok_or("Malformed query encoding")?);
    }
    let field = |k, default: &str| fields.get(k).cloned().unwrap_or_else(|| default.into());
    let words_text = field("words", "tern, rook");
    let words: Vec<_> = words_text
        .split(',')
        .map(str::trim)
        .filter(|w| !w.is_empty())
        .collect();
    let first_text = field("first", "2000");
    let last_text = field("last", "2001");
    let k_text = field("k", "0");
    let action = field("view", "demo");
    let result = (|| -> Result<String, String> {
        if action == "demo" {
            return Ok(format!(
                "<h2>Plot preview</h2>{}",
                chart(&[(
                    "sample observations".into(),
                    Weights::from([(2000, 0.02), (2001, 0.03)])
                )])
            ));
        }
        let k: usize = k_text.parse().map_err(|_| "Enter a nonnegative k")?;
        if action == "related" && k == 0 {
            let candidates = corpus.net.as_ref().map_err(Clone::clone)?.common(&words);
            return Ok(format!(
                "<p>{}</p>",
                escape(&candidates.into_iter().collect::<Vec<_>>().join(", "))
            ));
        }
        let first: i32 = first_text.parse().map_err(|_| "Invalid first year")?;
        let last: i32 = last_text.parse().map_err(|_| "Invalid last year")?;
        if first > last {
            return Err("First year must precede or equal last year".into());
        }
        let grams = corpus.grams.as_ref().map_err(Clone::clone)?;
        if action == "related" {
            let candidates = corpus.net.as_ref().map_err(Clone::clone)?.common(&words);
            return Ok(format!(
                "<p>{}</p>",
                escape(&popular(candidates, grams, first, last, k).join(", "))
            ));
        }
        let series: Vec<_> = words
            .iter()
            .map(|word| (word.to_string(), grams.weights(word, first, last)))
            .collect();
        if action == "plot" {
            return Ok(chart(&series));
        }
        Ok(series
            .iter()
            .map(|(word, v)| format!("<p>{} · {v:?}</p>", escape(word)))
            .collect())
    })()
    .unwrap_or_else(|e| format!("<p>{}</p>", escape(&e)));
    Ok(format!(
        r#"<!doctype html><html lang="en"><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><title>NGordnet</title><style>body{{font:17px/1.6 system-ui;max-width:46rem;margin:4rem auto;padding:0 1rem;color:#302d37}}h1{{color:#533484}}form{{display:flex;flex-wrap:wrap;gap:1rem}}label{{display:grid}}input,button{{padding:.5em;font:inherit}}input[type=number]{{width:6rem}}svg{{width:100%}}button{{cursor:pointer}}</style><h1>NGordnet</h1><form><label>Words, comma-separated<input name="words" value="{}"></label><label>First year<input name="first" value="{}" type="number"></label><label>Last year<input name="last" value="{}" type="number"></label><label>k<input name="k" value="{}" type="number" min="0"></label><button name="view" value="text">History text</button><button name="view" value="plot">History plot</button><button name="view" value="related">Hyponyms</button></form><section aria-live="polite">{result}</section></html>"#,
        escape(&words_text),
        escape(&first_text),
        escape(&last_text),
        escape(&k_text)
    ))
}

fn serve(mut stream: TcpStream, corpus: &Corpus) -> std::io::Result<()> {
    stream.set_read_timeout(Some(Duration::from_secs(2)))?;
    let mut line = String::new();
    BufReader::new(&stream).take(8192).read_line(&mut line)?;
    let target = line.split_whitespace().nth(1).unwrap_or("/");
    let body = if target.split('?').next() == Some("/") {
        render(corpus, target).unwrap_or_else(|e| escape(&e))
    } else {
        "Unknown path".into()
    };
    write!(stream, "HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}", body.len(), body)
}

fn reader(dir: &Path, name: &str) -> Result<BufReader<File>, String> {
    File::open(dir.join(name))
        .map(BufReader::new)
        .map_err(|e| format!("{name}: {e}"))
}

fn main() -> std::io::Result<()> {
    let dir = std::env::args_os()
        .nth(1)
        .map(PathBuf::from)
        .unwrap_or_else(|| Path::new(env!("CARGO_MANIFEST_DIR")).join("data"));
    let corpus = Corpus {
        grams: (|| NGrams::read(reader(&dir, "words.tsv")?, reader(&dir, "totals.csv")?))(),
        net: (|| WordNet::read(reader(&dir, "synsets.txt")?, reader(&dir, "edges.txt")?))(),
    };
    let listener = TcpListener::bind("127.0.0.1:6144")?;
    println!("Open http://127.0.0.1:6144/ . Stop with Ctrl+C.");
    for stream in listener.incoming().flatten() {
        if let Err(e) = serve(stream, &corpus) {
            eprintln!("{e}");
        }
    }
    Ok(())
}
