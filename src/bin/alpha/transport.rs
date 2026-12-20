use crate::adapter;
use purchase_priority::storage;
use std::io::{BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::PathBuf;
use std::time::Duration;

const PAGE: &str = include_str!("../../../web/alpha.html");
const CSS: &str = include_str!("../../../web/alpha.css");
const SCRIPT: &str = include_str!("../../../web/alpha.js");
const MAX_HEADER: usize = 16 * 1024;
const MAX_BODY: usize = 32 * 1024 * 1024;

fn response(stream: &mut TcpStream, status: &str, content_type: &str, body: &str) {
    let _ = write!(
        stream,
        "HTTP/1.1 {status}\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\nConnection: close\r\nCache-Control: no-store\r\nX-Content-Type-Options: nosniff\r\nContent-Security-Policy: default-src 'none'; script-src 'self'; style-src 'self'; connect-src 'self'; form-action 'self'; frame-ancestors 'none'; base-uri 'none'\r\n\r\n{body}",
        body.len()
    );
}

fn data_path() -> Result<PathBuf, String> {
    if let Some(path) = std::env::var_os("PPA_DATA_FILE").filter(|s| !s.is_empty()) {
        return Ok(PathBuf::from(path));
    }
    let base = std::env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".local/share")))
        .ok_or("Set PPA_DATA_FILE or HOME to choose a local data file")?;
    Ok(base.join("ppa").join("state.ppa"))
}

fn handle(stream: &mut TcpStream, port: u16) -> Result<(), String> {
    stream
        .set_read_timeout(Some(Duration::from_secs(5)))
        .map_err(|e| e.to_string())?;
    stream
        .set_write_timeout(Some(Duration::from_secs(5)))
        .map_err(|e| e.to_string())?;
    let mut reader = BufReader::new(stream.try_clone().map_err(|e| e.to_string())?);
    let mut header = Vec::new();
    loop {
        let mut byte = [0];
        reader.read_exact(&mut byte).map_err(|e| e.to_string())?;
        header.push(byte[0]);
        if header.ends_with(b"\r\n\r\n") {
            break;
        }
        if header.len() >= MAX_HEADER {
            return Err("Request headers too large".into());
        }
    }
    let header = std::str::from_utf8(&header).map_err(|_| "Invalid headers")?;
    let mut lines = header.split("\r\n");
    let request = lines.next().ok_or("Missing request line")?;
    let mut host = None;
    let mut length = None;
    let mut content_type = None;
    let mut origin = None;
    for line in lines.filter(|line| !line.is_empty()) {
        let (name, value) = line.split_once(':').ok_or("Invalid header")?;
        let value = value.trim();
        match name.to_ascii_lowercase().as_str() {
            "host" if host.is_none() => host = Some(value),
            "content-length" if length.is_none() => {
                length = Some(
                    value
                        .parse::<usize>()
                        .map_err(|_| "Invalid content length")?,
                )
            }
            "content-type" if content_type.is_none() => content_type = Some(value),
            "origin" if origin.is_none() => origin = Some(value),
            "host" | "content-length" | "content-type" | "origin" | "transfer-encoding" => {
                return Err("Unsupported or duplicate header".into())
            }
            _ => {}
        }
    }
    let host = host.ok_or("Missing host")?;
    if host != format!("127.0.0.1:{port}") && host != format!("localhost:{port}") {
        return Err("Only local hosts are allowed".into());
    }
    if let Some(origin) = origin {
        if origin != format!("http://{host}") {
            return Err("Only same-origin requests are allowed".into());
        }
    }
    match request {
        "GET / HTTP/1.1" | "GET / HTTP/1.0" => {
            response(stream, "200 OK", "text/html; charset=utf-8", PAGE);
        }
        "GET /alpha.css HTTP/1.1" | "GET /alpha.css HTTP/1.0" => {
            response(stream, "200 OK", "text/css; charset=utf-8", CSS);
        }
        "GET /alpha.js HTTP/1.1" | "GET /alpha.js HTTP/1.0" => {
            response(stream, "200 OK", "text/javascript; charset=utf-8", SCRIPT);
        }
        "GET /state HTTP/1.1" | "GET /state HTTP/1.0" => {
            let path = data_path()?;
            let state = match path
                .try_exists()
                .map_err(|e| format!("Cannot inspect {}: {e}", path.display()))?
            {
                true => Some(storage::load(&path)?),
                false => None,
            };
            let exists = state.is_some();
            let result = format!("{}&exists={exists}", adapter::state_form(state)?);
            response(
                stream,
                "200 OK",
                "application/x-www-form-urlencoded; charset=utf-8",
                &result,
            );
        }
        "POST /rank HTTP/1.1"
        | "POST /rank HTTP/1.0"
        | "POST /state HTTP/1.1"
        | "POST /state HTTP/1.0" => {
            if content_type
                .and_then(|s| s.split(';').next())
                .map(str::trim)
                != Some("application/x-www-form-urlencoded")
            {
                return Err("Expected a URL-encoded form".into());
            }
            let length = length.ok_or("Missing content length")?;
            if length > MAX_BODY {
                return Err("Request body too large".into());
            }
            let mut body = vec![0; length];
            reader.read_exact(&mut body).map_err(|e| e.to_string())?;
            let body = std::str::from_utf8(&body).map_err(|_| "Invalid form encoding")?;
            let result = if request.starts_with("POST /state ") {
                let state = adapter::saved_state(body)?;
                let path = data_path()?;
                if let Some(parent) = path.parent().filter(|p| !p.as_os_str().is_empty()) {
                    std::fs::create_dir_all(parent)
                        .map_err(|e| format!("Cannot create {}: {e}", parent.display()))?;
                }
                let revision = storage::save(&path, &state)?;
                format!("ok=true&revision={revision}")
            } else {
                adapter::calculate(body)?
            };
            response(
                stream,
                "200 OK",
                "application/x-www-form-urlencoded; charset=utf-8",
                &result,
            );
        }
        _ => response(
            stream,
            "404 Not Found",
            "text/plain; charset=utf-8",
            "Not found",
        ),
    }
    Ok(())
}

pub(super) fn serve(port: u16) -> Result<(), Box<dyn std::error::Error>> {
    let listener = TcpListener::bind(("127.0.0.1", port))?;
    println!("PPA alpha: http://127.0.0.1:{port}");
    for stream in listener.incoming() {
        match stream {
            Ok(mut stream) => {
                if let Err(error) = handle(&mut stream, port) {
                    response(
                        &mut stream,
                        "400 Bad Request",
                        "text/plain; charset=utf-8",
                        &error,
                    );
                }
            }
            Err(error) => eprintln!("Connection error: {error}"),
        }
    }
    Ok(())
}
