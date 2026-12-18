//! Minimal local HTTP stub for the dead Islands of Nyne services.
//!
//! Current scope (v0.1): run a loopback HTTP server, answer a health/root
//! endpoint, and log every request (method, path, headers, body) so we can
//! discover what the stock client asks for once its `matchmaking.islandsofnyne.com`
//! / S3 hosts are redirected here. No third-party dependencies.

use std::collections::HashMap;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

pub const SERVICE_NAME: &str = "ion-backend";
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Debug, Clone)]
pub struct Request {
    pub method: String,
    pub path: String,
    pub headers: HashMap<String, String>,
    pub body: Vec<u8>,
}

#[derive(Debug, Clone)]
pub struct Response {
    pub status: u16,
    pub reason: &'static str,
    pub content_type: &'static str,
    pub body: Vec<u8>,
}

impl Response {
    pub fn json(status: u16, reason: &'static str, body: impl Into<String>) -> Self {
        Self {
            status,
            reason,
            content_type: "application/json",
            body: body.into().into_bytes(),
        }
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut out = Vec::new();
        let head = format!(
            "HTTP/1.1 {} {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
            self.status,
            self.reason,
            self.content_type,
            self.body.len()
        );
        out.extend_from_slice(head.as_bytes());
        out.extend_from_slice(&self.body);
        out
    }
}

/// Read one HTTP request from a stream. Returns `Ok(None)` on clean EOF/empty
/// input and `Err` on malformed/oversized data.
pub fn read_request(stream: &mut TcpStream) -> Result<Option<Request>, String> {
    let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
    let mut buf: Vec<u8> = Vec::with_capacity(4096);
    let mut chunk = [0u8; 4096];
    let header_end;
    let max_header = 64 * 1024;
    let max_body = 1024 * 1024;

    loop {
        if let Some(pos) = find_header_end(&buf) {
            header_end = pos;
            break;
        }
        if buf.len() > max_header {
            return Err("header too large".to_string());
        }
        match stream.read(&mut chunk) {
            Ok(0) => {
                if buf.is_empty() {
                    return Ok(None);
                }
                return Err("connection closed inside headers".to_string());
            }
            Ok(n) => buf.extend_from_slice(&chunk[..n]),
            Err(e) => return Err(format!("read error: {e}")),
        }
    }

    let head = String::from_utf8_lossy(&buf[..header_end]).into_owned();
    let mut lines = head.split("\r\n");
    let request_line = lines.next().ok_or("missing request line")?;
    let mut parts = request_line.split_whitespace();
    let method = parts.next().ok_or("missing method")?.to_string();
    let target = parts.next().ok_or("missing path")?.to_string();
    let _version = parts.next().unwrap_or("HTTP/1.1");

    let mut headers = HashMap::new();
    for line in lines {
        if let Some((k, v)) = line.split_once(':') {
            headers.insert(k.trim().to_ascii_lowercase(), v.trim().to_string());
        }
    }

    let content_length: usize = headers
        .get("content-length")
        .and_then(|v| v.parse().ok())
        .unwrap_or(0);
    if content_length > max_body {
        return Err("body too large".to_string());
    }

    let body_start = header_end + 4;
    let mut body = buf[body_start..].to_vec();
    while body.len() < content_length {
        match stream.read(&mut chunk) {
            Ok(0) => break,
            Ok(n) => body.extend_from_slice(&chunk[..n]),
            Err(e) => return Err(format!("read body error: {e}")),
        }
    }
    body.truncate(content_length);

    Ok(Some(Request {
        method,
        path: target,
        headers,
        body,
    }))
}

fn find_header_end(buf: &[u8]) -> Option<usize> {
    buf.windows(4).position(|w| w == b"\r\n\r\n")
}

/// Route a request. Unknown paths return 404 JSON, but are still logged.
pub fn build_response(req: &Request) -> Response {
    let path_only = req.path.split('?').next().unwrap_or(&req.path);
    match (req.method.as_str(), path_only) {
        ("GET", "/health") => Response::json(
            200,
            "OK",
            format!(
                "{{\"ok\":true,\"service\":\"{SERVICE_NAME}\",\"version\":\"{VERSION}\"}}"
            ),
        ),
        ("GET", "/") => Response::json(
            200,
            "OK",
            format!(
                "{{\"service\":\"{SERVICE_NAME}\",\"version\":\"{VERSION}\",\"status\":\"stub\"}}"
            ),
        ),
        _ => Response::json(
            404,
            "Not Found",
            format!(
                "{{\"error\":\"not_implemented\",\"method\":\"{}\",\"path\":\"{}\"}}",
                json_escape(&req.method),
                json_escape(&req.path)
            ),
        ),
    }
}

pub fn json_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out
}

/// Shared logger that writes request records to stdout and an optional file.
#[derive(Clone)]
pub struct RequestLog {
    file: Option<Arc<Mutex<std::fs::File>>>,
}

impl RequestLog {
    pub fn new(path: Option<&std::path::Path>) -> Result<Self, String> {
        let file = match path {
            Some(p) => {
                if let Some(parent) = p.parent() {
                    std::fs::create_dir_all(parent)
                        .map_err(|e| format!("failed to create log dir {}: {e}", parent.display()))?;
                }
                let f = std::fs::OpenOptions::new()
                    .create(true)
                    .append(true)
                    .open(p)
                    .map_err(|e| format!("failed to open log file {}: {e}", p.display()))?;
                Some(Arc::new(Mutex::new(f)))
            }
            None => None,
        };
        Ok(Self { file })
    }

    pub fn log_request(&self, req: &Request) {
        let ts = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        let body_preview: String = String::from_utf8_lossy(&req.body)
            .chars()
            .take(1000)
            .collect();
        let mut line = format!("{ts} {} {}\n", req.method, req.path);
        for (k, v) in &req.headers {
            line.push_str(&format!("  {k}: {v}\n"));
        }
        if !req.body.is_empty() {
            line.push_str(&format!("  body[{}]: {}\n", req.body.len(), body_preview));
        }
        print!("{line}");
        let _ = std::io::stdout().flush();
        if let Some(file) = &self.file {
            if let Ok(mut f) = file.lock() {
                let _ = f.write_all(line.as_bytes());
                let _ = f.flush();
            }
        }
    }
}

pub fn handle_connection(mut stream: TcpStream, log: RequestLog) {
    match read_request(&mut stream) {
        Ok(Some(req)) => {
            log.log_request(&req);
            let resp = build_response(&req);
            let _ = stream.write_all(&resp.to_bytes());
            let _ = stream.flush();
        }
        Ok(None) => {}
        Err(e) => {
            eprintln!("bad request: {e}");
            let resp = Response::json(400, "Bad Request", "{\"error\":\"bad_request\"}");
            let _ = stream.write_all(&resp.to_bytes());
        }
    }
}

pub fn serve(listener: TcpListener, log: RequestLog, shutdown: Arc<AtomicBool>) -> Result<(), String> {
    listener
        .set_nonblocking(true)
        .map_err(|e| format!("set_nonblocking failed: {e}"))?;
    let local = listener.local_addr().map_err(|e| e.to_string())?;
    println!("{SERVICE_NAME} {VERSION} listening on http://{local}");
    while !shutdown.load(Ordering::Relaxed) {
        match listener.accept() {
            Ok((stream, _peer)) => {
                let log = log.clone();
                std::thread::spawn(move || handle_connection(stream, log));
            }
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                std::thread::sleep(Duration::from_millis(25));
            }
            Err(e) => return Err(format!("accept failed: {e}")),
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn req(method: &str, path: &str) -> Request {
        Request {
            method: method.to_string(),
            path: path.to_string(),
            headers: HashMap::new(),
            body: Vec::new(),
        }
    }

    #[test]
    fn health_response() {
        let resp = build_response(&req("GET", "/health"));
        assert_eq!(resp.status, 200);
        let body = String::from_utf8(resp.body).unwrap();
        assert!(body.contains("\"ok\":true"));
        assert!(body.contains(SERVICE_NAME));
    }

    #[test]
    fn unknown_path_is_404() {
        let resp = build_response(&req("POST", "/matchmaking/queue"));
        assert_eq!(resp.status, 404);
        let body = String::from_utf8(resp.body).unwrap();
        assert!(body.contains("not_implemented"));
    }

    #[test]
    fn escapes_json() {
        assert_eq!(json_escape("a\"b\\c\n"), "a\\\"b\\\\c\\n");
    }

    #[test]
    fn response_has_http_headers() {
        let resp = build_response(&req("GET", "/health"));
        let wire = String::from_utf8(resp.to_bytes()).unwrap();
        assert!(wire.starts_with("HTTP/1.1 200 OK\r\n"));
        assert!(wire.contains("Content-Type: application/json\r\n"));
        assert!(wire.contains("Connection: close\r\n"));
    }
}
