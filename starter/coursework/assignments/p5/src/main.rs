use cs61b_p5::{Game, Pos};
use std::fs;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::Path;
use std::time::Duration;

const VIEW: &str = include_str!("../viewer.html");

fn command(game: &mut Game, target: &str) -> Result<(), String> {
    let parts: Vec<_> = target.split('/').collect();
    let save_path = Path::new(env!("CARGO_MANIFEST_DIR")).join("world-save.txt");
    match parts.as_slice() {
        ["", "game", "new", seed] => {
            *game = Game::generate(seed.parse().map_err(|_| "Use an unsigned 64-bit seed")?)
        }
        ["", "game", "move", key] => {
            let (dx, dy) = match *key {
                "w" => (0, 1),
                "a" => (-1, 0),
                "s" => (0, -1),
                "d" => (1, 0),
                _ => return Err("Unrecognized direction".into()),
            };
            game.move_by(dx, dy);
        }
        ["", "game", "click", x, y] => {
            let pos = Pos {
                x: x.parse().map_err(|_| "Invalid x")?,
                y: y.parse().map_err(|_| "Invalid y")?,
            };
            if game.grid.get(pos).is_some() {
                game.click(pos);
            }
        }
        ["", "game", "tick"] => game.tick(),
        ["", "game", "save"] => {
            let encoded = game.save()?;
            fs::write(save_path, encoded).map_err(|e| e.to_string())?;
            game.message = "Saved.".into();
        }
        ["", "game", "load"] => {
            let input = fs::read_to_string(save_path).map_err(|e| format!("Cannot load: {e}"))?;
            *game = Game::restore(&input)?;
            game.message = "Loaded.".into();
        }
        ["", "game", "state"] => {}
        _ => return Err("Unknown game command".into()),
    }
    Ok(())
}

fn draw(game: &Game) -> String {
    let mut rows = Vec::new();
    for y in (0..game.grid.height()).rev() {
        let mut row = String::new();
        for x in 0..game.grid.width() {
            let p = Pos { x, y };
            let glyph = if p == game.avatar {
                '@'
            } else if game.preview.contains(&p) {
                '*'
            } else {
                game.grid.get(p).expect("coordinates are in bounds").glyph()
            };
            row.push(glyph);
        }
        rows.push(row);
    }
    format!(
        "{}\n{}\n{}\n{}",
        game.grid.height(),
        game.seed,
        rows.join("\n"),
        game.message
    )
}

fn connection(mut stream: TcpStream, game: &mut Game) -> std::io::Result<()> {
    stream.set_read_timeout(Some(Duration::from_secs(2)))?;
    let mut reader = BufReader::new(&stream).take(8192);
    let mut request = String::new();
    reader.read_line(&mut request)?;
    let mut local = false;
    let mut from_viewer = false;
    let mut line = String::new();
    loop {
        line.clear();
        if reader.read_line(&mut line)? == 0 || line.trim().is_empty() {
            break;
        }
        if let Some((key, value)) = line.split_once(':') {
            if key.eq_ignore_ascii_case("host") {
                local = value.trim() == "127.0.0.1:6155";
            }
            if key.eq_ignore_ascii_case("x-game-view") {
                from_viewer = value.trim() == "1";
            }
        }
    }
    let mut words = request.split_whitespace();
    let method = words.next();
    let path = words.next();
    let (status, mime, body) = match (local, method, path) {
        (true, Some("GET"), Some("/")) => ("200 OK", "text/html", VIEW.to_owned()),
        (true, Some("POST"), Some(target)) if from_viewer && target.starts_with("/game/") => {
            if let Err(msg) = command(game, target) {
                game.message = msg;
            }
            ("200 OK", "text/plain", draw(game))
        }
        _ => ("404 Not Found", "text/plain", "Unknown route".into()),
    };
    write!(stream, "HTTP/1.1 {status}\r\nContent-Type: {mime}; charset=utf-8\r\nContent-Length: {}\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n{body}", body.len())
}

fn main() -> std::io::Result<()> {
    let listener = TcpListener::bind("127.0.0.1:6155")?;
    let mut game = Game::generate(61);
    println!("Open http://127.0.0.1:6155/ . Stop with Ctrl+C.");
    for stream in listener.incoming().flatten() {
        if let Err(e) = connection(stream, &mut game) {
            eprintln!("{e}");
        }
    }
    Ok(())
}
