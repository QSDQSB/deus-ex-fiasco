//! Just enough HTTP/1.1 for one browser on the same machine: one request per
//! connection, a body only by `Content-Length`, the connection closed after the
//! response.

use serde_json::Value;
use std::io::{self, BufRead, Write};

/// The address the grimoire listens on: loopback only, as the icons may be
/// shown on the owner's own pages alone (D49).
pub const ADDRESS: &str = "127.0.0.1:7878";

/// Larger bodies are refused: the biggest the page sends is the notes list.
const MAX_BODY: usize = 1 << 20;
const MAX_HEADER_LINES: usize = 100;

#[derive(Debug, PartialEq, Eq)]
pub struct Request {
    pub method: String,
    pub path: String,
    pub body: Vec<u8>,
    /// The `Host` and `Origin` headers, checked so that no other site the
    /// browser has open can drive the game (DNS rebinding, cross-site posts).
    pub host: Option<String>,
    pub origin: Option<String>,
}

fn invalid(message: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message.to_string())
}

pub fn read_request(reader: &mut impl BufRead) -> io::Result<Request> {
    let mut line = String::new();
    reader.read_line(&mut line)?;
    let mut parts = line.split_whitespace();
    let (Some(method), Some(target)) = (parts.next(), parts.next()) else {
        return Err(invalid("no request line"));
    };
    let (method, path) = (
        method.to_string(),
        target.split('?').next().unwrap_or(target).to_string(),
    );
    let (mut length, mut host, mut origin) = (0usize, None, None);
    for _ in 0..MAX_HEADER_LINES {
        line.clear();
        reader.read_line(&mut line)?;
        let header = line.trim_end();
        if header.is_empty() {
            let mut body = vec![0; length];
            reader.read_exact(&mut body)?;
            return Ok(Request {
                method,
                path,
                body,
                host,
                origin,
            });
        }
        if let Some((name, value)) = header.split_once(':') {
            let value = value.trim().to_string();
            match name.trim().to_ascii_lowercase().as_str() {
                "content-length" => {
                    length = value.parse().map_err(|_| invalid("bad Content-Length"))?;
                    if length > MAX_BODY {
                        return Err(invalid("body too large"));
                    }
                }
                "host" => host = Some(value),
                "origin" => origin = Some(value),
                _ => {}
            }
        }
    }
    Err(invalid("too many headers"))
}

/// Whether the request comes from the grimoire's own page: the `Host` names
/// this server, and an `Origin`, when the browser sends one, is this server.
pub fn same_origin(request: &Request) -> bool {
    let ours = |value: &str| {
        let port = ADDRESS.rsplit(':').next().unwrap_or_default();
        [format!("127.0.0.1:{port}"), format!("localhost:{port}")]
            .iter()
            .any(|host| value == host)
    };
    request.host.as_deref().is_some_and(ours)
        && request
            .origin
            .as_deref()
            .is_none_or(|origin| origin.strip_prefix("http://").is_some_and(ours))
}

#[derive(Debug)]
pub struct Response {
    pub status: u16,
    pub content_type: &'static str,
    pub body: Vec<u8>,
}

impl Response {
    pub fn json(status: u16, value: &Value) -> Self {
        Self {
            status,
            content_type: "application/json; charset=utf-8",
            body: serde_json::to_vec(value).unwrap_or_default(),
        }
    }

    /// An error the page shows by its catalogue key `errors.<key>`, with the
    /// detail as given (an engine's or the system's message).
    pub fn error(status: u16, key: &str, detail: impl Into<String>) -> Self {
        Self::json(
            status,
            &serde_json::json!({ "error": key, "detail": detail.into() }),
        )
    }

    pub fn not_found() -> Self {
        Self::error(404, "not_found", "")
    }

    pub fn file(path: &std::path::Path) -> Self {
        let content_type = match path.extension().and_then(|e| e.to_str()) {
            Some("html") => "text/html; charset=utf-8",
            Some("css") => "text/css; charset=utf-8",
            Some("js") => "text/javascript; charset=utf-8",
            Some("webp") => "image/webp",
            Some("svg") => "image/svg+xml",
            _ => "application/octet-stream",
        };
        match std::fs::read(path) {
            Ok(body) => Self {
                status: 200,
                content_type,
                body,
            },
            Err(_) => Self::not_found(),
        }
    }

    pub fn write_to(&self, writer: &mut impl Write) -> io::Result<()> {
        let reason = match self.status {
            200 => "OK",
            400 => "Bad Request",
            403 => "Forbidden",
            404 => "Not Found",
            409 => "Conflict",
            _ => "Error",
        };
        write!(
            writer,
            "HTTP/1.1 {} {reason}\r\nContent-Type: {}\r\nContent-Length: {}\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n",
            self.status,
            self.content_type,
            self.body.len()
        )?;
        writer.write_all(&self.body)?;
        writer.flush()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(raw: &str) -> io::Result<Request> {
        read_request(&mut io::BufReader::new(raw.as_bytes()))
    }

    #[test]
    fn request_line_and_json_body_parse() {
        let request = parse(
            "POST /api/answer?x=1 HTTP/1.1\r\nHost: 127.0.0.1:7878\r\nContent-Length: 14\r\n\r\n{\"decision\":3}",
        )
        .expect("parses");
        assert_eq!(request.method, "POST");
        assert_eq!(request.path, "/api/answer");
        let body: Value = serde_json::from_slice(&request.body).expect("json");
        assert_eq!(body["decision"], 3);
        assert!(same_origin(&request));
    }

    #[test]
    fn a_truncated_or_oversized_request_is_refused() {
        assert!(parse("POST / HTTP/1.1\r\nContent-Length: 10\r\n\r\n{}").is_err());
        assert!(parse("POST / HTTP/1.1\r\nContent-Length: 99999999\r\n\r\n").is_err());
        assert!(parse("").is_err());
    }

    #[test]
    fn another_site_cannot_drive_the_game() {
        let from = |host: &str, origin: &str| {
            parse(&format!(
                "POST /api/answer HTTP/1.1\r\nHost: {host}\r\nOrigin: {origin}\r\n\r\n"
            ))
            .expect("parses")
        };
        assert!(same_origin(&from(
            "localhost:7878",
            "http://localhost:7878"
        )));
        assert!(!same_origin(&from(
            "127.0.0.1:7878",
            "https://evil.example"
        )));
        assert!(!same_origin(&from(
            "evil.example:7878",
            "http://evil.example:7878"
        )));
    }

    #[test]
    fn bind_address_is_loopback() {
        let address: std::net::SocketAddr = ADDRESS.parse().expect("an address");
        assert!(address.ip().is_loopback());
    }
}
