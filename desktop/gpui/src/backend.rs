use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::env;
use std::io::{Read, Write};
use std::net::{IpAddr, Ipv4Addr, SocketAddr, TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

const CONNECT_TIMEOUT: Duration = Duration::from_secs(5);
const IO_TIMEOUT: Duration = Duration::from_secs(30);
const SIDECAR_READY_TIMEOUT: Duration = Duration::from_secs(15);

/// Raw HTTP response returned by [`CasperClient`].
#[derive(Debug, Clone)]
pub struct HttpResponse {
    pub status: u16,
    pub headers: HashMap<String, String>,
    pub body: Vec<u8>,
}

/// Pure-std loopback HTTP/1.1 client strictly restricted to `127.0.0.1:<port>`.
#[derive(Debug, Clone)]
pub struct CasperClient {
    port: u16,
}

impl CasperClient {
    /// Construct a client targeting `127.0.0.1:<port>`.
    pub fn new(port: u16) -> Result<Self, String> {
        if port == 0 {
            return Err("Port must be non-zero".to_string());
        }
        Ok(Self { port })
    }

    /// Parse and validate a strictly loopback URL (`http://127.0.0.1:<port>`).
    pub fn from_url(raw: &str) -> Result<Self, String> {
        let trimmed = raw.trim().trim_end_matches('/');
        let rest = trimmed
            .strip_prefix("http://")
            .ok_or_else(|| format!("Only http://127.0.0.1:<port> URLs are permitted: {raw}"))?;

        if rest.contains('/') || rest.contains('?') || rest.contains('#') || rest.contains('@') {
            return Err(format!(
                "Backend URL must not contain credentials, paths, or queries: {raw}"
            ));
        }

        let (host, port_str) = rest
            .split_once(':')
            .ok_or_else(|| format!("Backend URL must include an explicit port: {raw}"))?;

        if host != "127.0.0.1" {
            return Err(format!(
                "Refusing non-loopback host '{host}'; Casper connects exclusively to 127.0.0.1"
            ));
        }

        let port: u16 = port_str
            .parse()
            .map_err(|_| format!("Invalid port in backend URL: {raw}"))?;

        Self::new(port)
    }

    pub fn port(&self) -> u16 {
        self.port
    }

    pub fn base_url(&self) -> String {
        format!("http://127.0.0.1:{}", self.port)
    }

    fn host_header(&self) -> String {
        format!("127.0.0.1:{}", self.port)
    }

    fn socket_addr(&self) -> SocketAddr {
        SocketAddr::new(IpAddr::V4(Ipv4Addr::LOCALHOST), self.port)
    }

    /// Perform an HTTP/1.1 GET request against `127.0.0.1:<port>`.
    pub fn http_get(&self, path: &str) -> Result<HttpResponse, String> {
        let req = format_http_request("GET", path, &self.host_header(), None);
        self.exchange(&req)
    }

    /// Perform an HTTP/1.1 POST request with a JSON payload against `127.0.0.1:<port>`.
    pub fn http_post_json(&self, path: &str, payload: &Value) -> Result<HttpResponse, String> {
        let body = serde_json::to_vec(payload)
            .map_err(|e| format!("Failed to serialize JSON payload: {e}"))?;
        let req = format_http_request("POST", path, &self.host_header(), Some(&body));
        self.exchange(&req)
    }

    fn exchange(&self, request_bytes: &[u8]) -> Result<HttpResponse, String> {
        let mut stream = TcpStream::connect_timeout(&self.socket_addr(), CONNECT_TIMEOUT)
            .map_err(|e| format!("Failed to connect to {}: {e}", self.base_url()))?;
        stream
            .set_read_timeout(Some(IO_TIMEOUT))
            .map_err(|e| format!("Failed to configure read timeout: {e}"))?;
        stream
            .set_write_timeout(Some(IO_TIMEOUT))
            .map_err(|e| format!("Failed to configure write timeout: {e}"))?;

        stream
            .write_all(request_bytes)
            .map_err(|e| format!("Failed to send HTTP request: {e}"))?;
        stream
            .flush()
            .map_err(|e| format!("Failed to flush HTTP request: {e}"))?;

        let mut raw = Vec::new();
        stream
            .read_to_end(&mut raw)
            .map_err(|e| format!("Failed to read HTTP response: {e}"))?;

        parse_http_response(&raw)
    }

    /// Fetch available structures, modalities, personas, authors, and backends.
    pub fn fetch_options(&self) -> Result<OptionsResponse, String> {
        let resp = self.http_get("/api/options")?;
        decode_json_response(resp)
    }

    /// Fetch availability and versions for realization backends (`rules`, `claude`, `agy`).
    pub fn fetch_backend_status(&self) -> Result<BackendStatusResponse, String> {
        let resp = self.http_get("/api/backend-status")?;
        decode_json_response(resp)
    }

    /// Extract structured facts from raw source notes.
    pub fn extract_facts(&self, notes: &str) -> Result<ExtractResponse, String> {
        let payload = json!({ "notes": notes });
        let resp = self.http_post_json("/api/extract", &payload)?;
        decode_json_response(resp)
    }

    /// Generate a fact-grounded, validated draft.
    pub fn generate_draft(&self, req: &GenerateRequest) -> Result<GenerateResponse, String> {
        let payload = serde_json::to_value(req)
            .map_err(|e| format!("Failed to encode generate request: {e}"))?;
        let resp = self.http_post_json("/api/generate", &payload)?;
        decode_json_response(resp)
    }

    /// Export draft text in a supported format (`md`, `pdf`, `docx`, etc.) and return raw bytes.
    pub fn export_draft(
        &self,
        fmt: &str,
        text: &str,
        title: Option<&str>,
    ) -> Result<Vec<u8>, String> {
        let mut payload = json!({
            "format": fmt,
            "text": text,
        });
        if let Some(t) = title {
            if !t.trim().is_empty() {
                payload["title"] = Value::String(t.to_string());
            }
        }
        let resp = self.http_post_json("/api/export", &payload)?;
        if resp.status != 200 {
            return Err(extract_error_message(&resp));
        }
        Ok(resp.body)
    }
}

/// Format an HTTP/1.1 request with strict loopback `Host` and `Connection: close`.
pub fn format_http_request(method: &str, path: &str, host: &str, body: Option<&[u8]>) -> Vec<u8> {
    let mut buf = Vec::new();
    let header = match body {
        Some(bytes) => format!(
            "{method} {path} HTTP/1.1\r\nHost: {host}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
            bytes.len()
        ),
        None => format!(
            "{method} {path} HTTP/1.1\r\nHost: {host}\r\nConnection: close\r\n\r\n"
        ),
    };
    buf.extend_from_slice(header.as_bytes());
    if let Some(bytes) = body {
        buf.extend_from_slice(bytes);
    }
    buf
}

/// Parse an HTTP/1.1 response supporting both `Content-Length` framing and EOF termination.
pub fn parse_http_response(raw: &[u8]) -> Result<HttpResponse, String> {
    let split_idx = raw
        .windows(4)
        .position(|w| w == b"\r\n\r\n")
        .ok_or_else(|| "Malformed HTTP response: missing header terminator".to_string())?;

    let header_text = std::str::from_utf8(&raw[..split_idx])
        .map_err(|e| format!("Invalid UTF-8 in HTTP response headers: {e}"))?;
    let mut lines = header_text.split("\r\n");

    let status_line = lines
        .next()
        .ok_or_else(|| "Malformed HTTP response: empty status line".to_string())?;
    let status: u16 = status_line
        .split_whitespace()
        .nth(1)
        .ok_or_else(|| format!("Malformed HTTP status line: {status_line}"))?
        .parse()
        .map_err(|_| format!("Invalid HTTP status code: {status_line}"))?;

    let mut headers = HashMap::new();
    for line in lines {
        if let Some((k, v)) = line.split_once(':') {
            headers.insert(k.trim().to_ascii_lowercase(), v.trim().to_string());
        }
    }

    let body_slice = &raw[split_idx + 4..];
    let body = if let Some(cl_val) = headers.get("content-length") {
        let expected: usize = cl_val
            .parse()
            .map_err(|_| format!("Invalid Content-Length header: {cl_val}"))?;
        if body_slice.len() < expected {
            return Err(format!(
                "Truncated HTTP body: expected {expected} bytes, got {}",
                body_slice.len()
            ));
        }
        body_slice[..expected].to_vec()
    } else {
        body_slice.to_vec()
    };

    Ok(HttpResponse {
        status,
        headers,
        body,
    })
}

fn extract_error_message(resp: &HttpResponse) -> String {
    if let Ok(val) = serde_json::from_slice::<Value>(&resp.body) {
        if let Some(msg) = val.get("error").and_then(Value::as_str) {
            return format!("HTTP {}: {msg}", resp.status);
        }
    }
    let text = String::from_utf8_lossy(&resp.body);
    format!("HTTP {}: {}", resp.status, text.trim())
}

fn decode_json_response<T: for<'de> Deserialize<'de>>(resp: HttpResponse) -> Result<T, String> {
    if resp.status != 200 {
        return Err(extract_error_message(&resp));
    }
    serde_json::from_slice(&resp.body)
        .map_err(|e| format!("Failed to parse JSON response: {e}"))
}

// --- Typed API Models ---

#[derive(Debug, Clone, Deserialize)]
pub struct IdEntry {
    pub id: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct AuthorEntry {
    pub id: String,
    #[serde(default)]
    pub display_name: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct PersonaOptions {
    #[serde(default)]
    pub source: Vec<IdEntry>,
    #[serde(default)]
    pub target: Vec<IdEntry>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct OptionsResponse {
    pub personas: PersonaOptions,
    #[serde(default)]
    pub structures: Vec<IdEntry>,
    #[serde(default)]
    pub modalities: Vec<IdEntry>,
    #[serde(default)]
    pub authors: Vec<AuthorEntry>,
    #[serde(default)]
    pub backends: Vec<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct BackendEntry {
    pub backend: String,
    pub available: bool,
    #[serde(default)]
    pub version: Option<String>,
    #[serde(default)]
    pub reason: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct BackendStatusResponse {
    #[serde(default)]
    pub backends: HashMap<String, BackendEntry>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct FactItem {
    pub id: String,
    pub kind: String,
    pub text: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ExtractResponse {
    #[serde(default)]
    pub facts: Vec<FactItem>,
    #[serde(default)]
    pub warnings: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct GenerateRequest {
    pub structure: String,
    pub modality: String,
    pub source: String,
    pub target: String,
    pub notes: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub author: Option<String>,
    pub backend: String,
    pub seed: i64,
    pub fallback: bool,
}

#[derive(Debug, Clone, Deserialize)]
pub struct VoiceReportSummary {
    pub overall: f64,
    #[serde(default)]
    pub band: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ValidationSummary {
    pub ok: bool,
    #[serde(default)]
    pub persona_score: f64,
    #[serde(default)]
    pub voice_report: Option<VoiceReportSummary>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct BackendExecutionInfo {
    #[serde(default)]
    pub requested: String,
    #[serde(default)]
    pub used: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct GenerateResponse {
    pub text: String,
    pub validation: ValidationSummary,
    #[serde(default)]
    pub facts: Vec<FactItem>,
    pub backend: BackendExecutionInfo,
}

// --- Managed Loopback Sidecar ---

/// Managed local `casper serve` subprocess bound strictly to `127.0.0.1`.
pub struct CasperSidecar {
    child: Child,
    port: u16,
}

impl CasperSidecar {
    /// Allocate a free loopback port, launch `casper serve`, and wait until `/api/options` is ready.
    pub fn launch() -> Result<Self, String> {
        let port = find_free_loopback_port()?;
        let bin = locate_casper_bin();

        let mut child = Command::new(&bin)
            .args([
                "serve",
                "--host",
                "127.0.0.1",
                "--port",
                &port.to_string(),
            ])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|e| {
                format!(
                    "Failed to spawn Casper backend '{}' on 127.0.0.1:{}: {e}",
                    bin.display(),
                    port
                )
            })?;

        let client = CasperClient::new(port)?;
        let deadline = Instant::now() + SIDECAR_READY_TIMEOUT;

        while Instant::now() < deadline {
            if let Ok(Some(status)) = child.try_wait() {
                return Err(format!(
                    "Casper backend exited early with status {status} before becoming ready"
                ));
            }
            if client.fetch_options().is_ok() {
                return Ok(Self { child, port });
            }
            thread::sleep(Duration::from_millis(150));
        }

        let _ = child.kill();
        let _ = child.wait();
        Err(format!(
            "Timed out waiting {}s for Casper backend at http://127.0.0.1:{port}",
            SIDECAR_READY_TIMEOUT.as_secs()
        ))
    }

    pub fn port(&self) -> u16 {
        self.port
    }

    pub fn client(&self) -> CasperClient {
        CasperClient { port: self.port }
    }
}

impl Drop for CasperSidecar {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

fn find_free_loopback_port() -> Result<u16, String> {
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0))
        .map_err(|e| format!("Failed to bind ephemeral loopback port: {e}"))?;
    let port = listener
        .local_addr()
        .map_err(|e| format!("Failed to read ephemeral loopback port: {e}"))?
        .port();
    Ok(port)
}

/// Locate Casper CLI executable: `CASPER_BIN`, ancestor `.venv/bin/casper`, or `casper` on `PATH`.
pub fn locate_casper_bin() -> PathBuf {
    if let Ok(explicit) = env::var("CASPER_BIN") {
        let trimmed = explicit.trim();
        if !trimmed.is_empty() {
            return PathBuf::from(trimmed);
        }
    }

    let venv_rel = if cfg!(windows) {
        Path::new(".venv").join("Scripts").join("casper.exe")
    } else {
        Path::new(".venv").join("bin").join("casper")
    };

    for start in [env::current_dir().ok(), env::current_exe().ok().and_then(|p| p.parent().map(Path::to_path_buf))]
        .into_iter()
        .flatten()
    {
        for ancestor in start.ancestors() {
            let candidate = ancestor.join(&venv_rel);
            if candidate.is_file() {
                return candidate;
            }
        }
    }

    PathBuf::from("casper")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loopback_url_validation_accepts_only_ipv4_loopback() {
        let ok = CasperClient::from_url("http://127.0.0.1:8731").unwrap();
        assert_eq!(ok.port(), 8731);
        assert_eq!(ok.base_url(), "http://127.0.0.1:8731");

        let ok_slash = CasperClient::from_url("http://127.0.0.1:9000/").unwrap();
        assert_eq!(ok_slash.port(), 9000);

        for rejected in [
            "http://0.0.0.0:8731",
            "http://example.com:8731",
            "https://127.0.0.1:8731",
            "http://user@127.0.0.1:8731",
            "http://127.0.0.1:0",
            "http://127.0.0.1:8731/api/options",
            "http://127.0.0.1",
            "http://[::1]:8731",
        ] {
            assert!(
                CasperClient::from_url(rejected).is_err(),
                "expected rejection for {rejected}"
            );
        }
    }

    #[test]
    fn http_request_formatting_matches_casper_server_gates() {
        let get_req = format_http_request("GET", "/api/options", "127.0.0.1:8731", None);
        let get_str = String::from_utf8(get_req).unwrap();
        assert!(get_str.starts_with("GET /api/options HTTP/1.1\r\n"));
        assert!(get_str.contains("Host: 127.0.0.1:8731\r\n"));
        assert!(get_str.contains("Connection: close\r\n\r\n"));

        let payload = br#"{"notes":"Status: green"}"#;
        let post_req =
            format_http_request("POST", "/api/extract", "127.0.0.1:8731", Some(payload));
        let post_str = String::from_utf8(post_req).unwrap();
        assert!(post_str.starts_with("POST /api/extract HTTP/1.1\r\n"));
        assert!(post_str.contains("Content-Type: application/json\r\n"));
        assert!(post_str.contains(&format!("Content-Length: {}\r\n", payload.len())));
        assert!(post_str.ends_with(r#"{"notes":"Status: green"}"#));
    }

    #[test]
    fn http_response_parsing_handles_content_length_and_eof() {
        let with_cl = b"HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: 11\r\n\r\n{\"ok\":true}extra";
        let resp = parse_http_response(with_cl).unwrap();
        assert_eq!(resp.status, 200);
        assert_eq!(resp.body, br#"{"ok":true}"#);

        let eof_only = b"HTTP/1.1 200 OK\r\nContent-Type: text/plain\r\n\r\nhello world";
        let resp2 = parse_http_response(eof_only).unwrap();
        assert_eq!(resp2.status, 200);
        assert_eq!(resp2.body, b"hello world");
    }

    #[test]
    fn json_response_deserialization_matches_casper_api() {
        let opts_raw = br#"{
            "personas": {"source": [{"id": "tech_lead"}], "target": [{"id": "management"}]},
            "structures": [{"id": "status_update"}, {"id": "decision_memo"}],
            "modalities": [{"id": "slack"}, {"id": "memo"}],
            "authors": [{"id": "bill", "display_name": "Bill"}],
            "backends": ["rules", "claude", "agy"]
        }"#;
        let opts: OptionsResponse = serde_json::from_slice(opts_raw).unwrap();
        assert_eq!(opts.structures.len(), 2);
        assert_eq!(opts.modalities[0].id, "slack");
        assert_eq!(opts.authors[0].id, "bill");

        let gen_raw = br###"{
            "text": "## Status\n\nRollout is green.",
            "validation": {"ok": true, "persona_score": 96.5, "voice_report": {"overall": 82.4, "band": "close"}},
            "facts": [{"id": "f001", "kind": "status", "text": "Rollout is green."}],
            "backend": {"requested": "rules", "used": "rules"}
        }"###;
        let gen: GenerateResponse = serde_json::from_slice(gen_raw).unwrap();
        assert!(gen.validation.ok);
        assert_eq!(gen.backend.used, "rules");
        assert_eq!(gen.facts.len(), 1);
        assert!((gen.validation.voice_report.unwrap().overall - 82.4).abs() < 0.01);
    }

    #[test]
    fn loopback_roundtrip_get_and_post() {
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
        let port = listener.local_addr().unwrap().port();

        let handle = thread::spawn(move || {
            for _ in 0..2 {
                let (mut stream, _) = listener.accept().unwrap();
                let mut buf = [0u8; 4096];
                let n = stream.read(&mut buf).unwrap();
                let req = String::from_utf8_lossy(&buf[..n]);
                let body = if req.starts_with("GET /api/options") {
                    r#"{"personas":{"source":[{"id":"tech_lead"}],"target":[{"id":"management"}]},"structures":[{"id":"status_update"}],"modalities":[{"id":"memo"}],"authors":[],"backends":["rules"]}"#
                } else {
                    r#"{"facts":[{"id":"f001","kind":"status","text":"All systems nominal."}],"warnings":[]}"#
                };
                let resp = format!(
                    "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                    body.len(),
                    body
                );
                stream.write_all(resp.as_bytes()).unwrap();
            }
        });

        let client = CasperClient::new(port).unwrap();
        let opts = client.fetch_options().unwrap();
        assert_eq!(opts.structures[0].id, "status_update");

        let extracted = client.extract_facts("Status: All systems nominal.").unwrap();
        assert_eq!(extracted.facts.len(), 1);
        assert_eq!(extracted.facts[0].id, "f001");

        handle.join().unwrap();
    }
}
