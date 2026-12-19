use purchase_priority::ranking::{rank, Purchase, Ratings, Weights};
use purchase_priority::timing::{Date, PurchaseTiming};
use std::collections::HashMap;
use std::io::{BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::time::Duration;

const PAGE: &str = include_str!("../../web/alpha.html");
const MAX_HEADER: usize = 16 * 1024;
const MAX_BODY: usize = 64 * 1024;
const MAX_PURCHASES: usize = 100;

fn decode(input: &str) -> Result<String, String> {
    let mut bytes = Vec::new();
    let mut chars = input.bytes();
    while let Some(b) = chars.next() {
        match b {
            b'+' => bytes.push(b' '),
            b'%' => {
                let hi = chars.next().and_then(|c| (c as char).to_digit(16));
                let lo = chars.next().and_then(|c| (c as char).to_digit(16));
                match (hi, lo) {
                    (Some(hi), Some(lo)) => bytes.push((hi * 16 + lo) as u8),
                    _ => return Err("Invalid form encoding".into()),
                }
            }
            _ => bytes.push(b),
        }
    }
    String::from_utf8(bytes).map_err(|_| "Form must contain valid UTF-8".into())
}

fn form_fields(body: &str) -> Result<HashMap<String, String>, String> {
    let mut fields = HashMap::new();
    for pair in body.split('&') {
        let (key, value) = pair.split_once('=').ok_or("Invalid form field")?;
        if fields.insert(decode(key)?, decode(value)?).is_some() {
            return Err("Duplicate form field".into());
        }
    }
    Ok(fields)
}

fn take(fields: &mut HashMap<String, String>, key: &str) -> Result<String, String> {
    fields.remove(key).ok_or_else(|| format!("Missing {key}"))
}

fn number<T: std::str::FromStr>(value: &str, label: &str) -> Result<T, String> {
    value.parse().map_err(|_| format!("Invalid {label}"))
}

fn escape(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

fn calculate(body: &str) -> Result<String, String> {
    let mut fields = form_fields(body)?;
    let as_of: Date = take(&mut fields, "as_of")?.parse()?;
    let weights = Weights::new(
        number(&take(&mut fields, "necessity_weight")?, "necessity weight")?,
        number(&take(&mut fields, "urgency_weight")?, "urgency weight")?,
        number(&take(&mut fields, "want_weight")?, "want weight")?,
    )?;
    let count: usize = number(&take(&mut fields, "count")?, "purchase count")?;
    if count == 0 || count > MAX_PURCHASES {
        return Err(format!("Enter between 1 and {MAX_PURCHASES} purchases"));
    }
    let mut purchases = Vec::with_capacity(count);
    for i in 0..count {
        let key = |field: &str| format!("p{i}_{field}");
        let id = number(&take(&mut fields, &key("id"))?, "purchase ID")?;
        let name = take(&mut fields, &key("name"))?;
        if name.trim().is_empty() || name.chars().count() > 120 {
            return Err("Purchase names must contain 1–120 characters".into());
        }
        let ratings = Ratings::new(
            number(&take(&mut fields, &key("necessity"))?, "necessity rating")?,
            number(&take(&mut fields, &key("urgency"))?, "urgency rating")?,
            number(&take(&mut fields, &key("want"))?, "want rating")?,
        )?;
        let price = take(&mut fields, &key("price"))?;
        let date = take(&mut fields, &key("date"))?;
        let timing = match (price.is_empty(), date.is_empty()) {
            (true, true) => None,
            (false, false) => Some(PurchaseTiming {
                price: price.parse()?,
                date: date.parse()?,
            }),
            _ => return Err("Enter both a price and a date, or leave both blank".into()),
        };
        purchases.push(Purchase {
            id,
            name,
            ratings,
            timing,
        });
    }
    if !fields.is_empty() {
        return Err("Unexpected form fields".into());
    }
    let mut html = String::from("<ol class=\"results\">");
    for item in rank(&purchases, weights, as_of)? {
        html.push_str(&format!(
            "<li><strong>{}</strong> <span class=\"score\">{} points</span><div>",
            escape(&item.purchase.name),
            item.score
        ));
        for (label, contribution) in [
            ("Necessity", item.breakdown.necessity),
            ("Urgency", item.breakdown.urgency),
            ("Want", item.breakdown.want),
        ] {
            html.push_str(&format!(
                "{}: {} × {} = {} · ",
                label, contribution.rating, contribution.weight, contribution.value
            ));
        }
        html.push_str(&format!("Base: {}", item.breakdown.total()));
        if let Some(timing) = item.date_adjustment {
            html.push_str(&format!(
                " · Date penalty: {} ({} days available / {} lead days)",
                timing.penalty, timing.days_available, timing.lead_days
            ));
            if timing.penalty > item.breakdown.total() {
                html.push_str(" · Final score limited to 0");
            }
        }
        html.push_str("</div></li>");
    }
    html.push_str("</ol>");
    Ok(html)
}

fn response(stream: &mut TcpStream, status: &str, content_type: &str, body: &str) {
    let _ = write!(
        stream,
        "HTTP/1.1 {status}\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\nConnection: close\r\nCache-Control: no-store\r\nX-Content-Type-Options: nosniff\r\nContent-Security-Policy: default-src 'self'; script-src 'unsafe-inline'; style-src 'unsafe-inline'; connect-src 'self'; frame-ancestors 'none'; base-uri 'none'\r\n\r\n{body}",
        body.len()
    );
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
        "POST /rank HTTP/1.1" | "POST /rank HTTP/1.0" => {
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
            match calculate(body) {
                Ok(html) => response(stream, "200 OK", "text/html; charset=utf-8", &html),
                Err(error) => response(
                    stream,
                    "400 Bad Request",
                    "text/plain; charset=utf-8",
                    &error,
                ),
            }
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

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let port: u16 = std::env::var("PPA_PORT")
        .unwrap_or_else(|_| "3000".into())
        .parse()?;
    if port == 0 {
        return Err("PPA_PORT must be nonzero".into());
    }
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
