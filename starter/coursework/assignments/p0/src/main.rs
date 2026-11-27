use cs61b_p0::{Material, World};
use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};
use std::time::Duration;

fn preset() -> World {
    let mut world = World::new(32, 20);
    for x in 4..26 {
        world.paint(x, 16, Material::Wall);
    }
    for x in 10..18 {
        world.paint(x, 3, Material::Sand);
    }
    world
}

fn serve(stream: &mut TcpStream, world: &mut World) -> std::io::Result<()> {
    stream.set_read_timeout(Some(Duration::from_secs(2)))?;
    let mut request = String::new();
    let mut reader = BufReader::new(&*stream);
    reader.read_line(&mut request)?;
    loop {
        let mut header = String::new();
        if reader.read_line(&mut header)? == 0 || header == "\r\n" {
            break;
        }
    }
    let mut words = request.split_whitespace();
    let method = words.next().unwrap_or("");
    let path = words.next().unwrap_or("").trim_start_matches('/');
    let mut parts = path.split('/');
    let route = parts.next().unwrap_or("");
    let (status, mime, body) = match (method, route) {
        ("GET", "") => (
            "200 OK",
            "text/html",
            include_str!("viewer.html").to_owned(),
        ),
        ("GET", "frame") => {
            let colors: Vec<_> = (0..world.height())
                .flat_map(|y| (0..world.width()).map(move |x| (x, y)))
                .map(|(x, y)| world.color(x, y))
                .collect();
            ("200 OK", "text/plain", colors.join(" "))
        }
        ("POST", "step") => {
            world.step();
            ("200 OK", "text/plain", String::new())
        }
        ("POST", "reset") => {
            *world = preset();
            ("200 OK", "text/plain", String::new())
        }
        ("POST", "paint") => {
            let x = parts.next().and_then(|s| s.parse::<usize>().ok());
            let y = parts.next().and_then(|s| s.parse::<usize>().ok());
            let kind = match parts.next() {
                Some("Air") => Some(Material::Air),
                Some("Sand") => Some(Material::Sand),
                Some("Water") => Some(Material::Water),
                Some("Wall") => Some(Material::Wall),
                Some("Plant") => Some(Material::Plant),
                Some("Flower") => Some(Material::Flower),
                Some("Fire") => Some(Material::Fire),
                _ => None,
            };
            if let (Some(x), Some(y), Some(kind)) = (x, y, kind) {
                if x < world.width() && y < world.height() {
                    world.paint(x, y, kind);
                }
            }
            ("200 OK", "text/plain", String::new())
        }
        _ => ("404 Not Found", "text/plain", String::new()),
    };
    write!(stream, "HTTP/1.1 {status}\r\nContent-Type: {mime}; charset=utf-8\r\nContent-Length: {}\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n{body}", body.len())
}

fn main() -> std::io::Result<()> {
    let listener = TcpListener::bind(("127.0.0.1", 0))?;
    println!(
        "Open http://{}/ to paint particles. Press Ctrl+C to finish.",
        listener.local_addr()?
    );
    let mut world = preset();
    for connection in listener.incoming() {
        let mut stream = connection?;
        if let Err(error) = serve(&mut stream, &mut world) {
            eprintln!("Viewer request: {error}");
        }
    }
    Ok(())
}
