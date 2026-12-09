//! The widar API from Rust: one method per operation, typed errors, retries
//! with idempotency keys, files sent as they are, and uploads.
//!
//! ```no_run
//! # async fn run() -> Result<(), widar::Error> {
//! let widar = widar::Client::new()?; // reads WIDAR_API_KEY
//! let answer = widar
//!     .mark_file("photo.png", Some(serde_json::json!({ "system": "sys_..." })))
//!     .await?;
//! if let widar::Answer::File(marked) = answer {
//!     println!("{:?}", marked.header("widar-mark-id"));
//! }
//! # Ok(())
//! # }
//! ```

// An error carries the API's whole refusal (code, message, issues, details)
// so a caller reads it without a second lookup; it is on the slow path only.
#![allow(clippy::result_large_err)]

mod error;
mod resources;

use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use base64::Engine;
use md5::{Digest as _, Md5};
use percent_encoding::{utf8_percent_encode, AsciiSet, NON_ALPHANUMERIC};
use reqwest::header::{HeaderMap, HeaderName, HeaderValue};
use reqwest::{Method, StatusCode};
use serde_json::{json, Map, Value};
use sha2::Sha256;

pub use error::{Error, ErrorKind};
pub use resources::*;

/// This SDK's version, sent in the User-Agent.
pub const VERSION: &str = "1.0.0";
/// The API's address when none is given.
pub const DEFAULT_BASE_URL: &str = "https://api.widar.com";
/// The time one attempt may take.
pub const DEFAULT_TIMEOUT: Duration = Duration::from_secs(60);
/// The attempts after the first.
pub const DEFAULT_MAX_RETRIES: u32 = 2;
const MAX_WAIT: f64 = 60.0;

/// Path segments keep the unreserved characters only.
const SEGMENT: &AsciiSet = &NON_ALPHANUMERIC
    .remove(b'-')
    .remove(b'.')
    .remove(b'_')
    .remove(b'~');

/// A file the API answered with, and the answer's headers (a marked file's
/// ids: `widar-mark-id`, `widar-manifest-id`, `widar-timestamp-id`), their
/// names in lower case.
#[derive(Clone, Debug)]
pub struct Download {
    pub data: Vec<u8>,
    pub content_type: String,
    pub file_name: Option<String>,
    pub headers: Vec<(String, String)>,
}

impl Download {
    /// One header of the answer, by its name in any case.
    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers
            .iter()
            .find(|(k, _)| k.eq_ignore_ascii_case(name))
            .map(|(_, v)| v.as_str())
    }
}

/// One answer: the API's JSON as sent (`Null` for an empty answer), or a file.
#[derive(Clone, Debug)]
pub enum Answer {
    Json(Value),
    File(Download),
}

impl Answer {
    /// The JSON, or `Null` for a file.
    pub fn json(&self) -> &Value {
        match self {
            Answer::Json(v) => v,
            Answer::File(_) => &Value::Null,
        }
    }
}

/// Options of one call.
#[derive(Clone, Debug, Default)]
pub struct CallOptions {
    /// The key that makes a write safe to repeat; one is made for every
    /// write that has none.
    pub idempotency_key: Option<String>,
    pub headers: Vec<(String, String)>,
    pub timeout: Option<Duration>,
    /// A file's bytes, sent as the call's body as they are (a marking, a
    /// verification of a file); the call's parameters then go in the query.
    pub content: Option<Vec<u8>>,
    /// The media type `content` is sent as; `application/octet-stream`
    /// when `None`.
    pub content_type: Option<String>,
}

/// Builds a [`Client`]. Every setting is optional.
#[derive(Clone, Debug, Default)]
pub struct ClientBuilder {
    api_key: Option<String>,
    base_url: Option<String>,
    timeout: Option<Duration>,
    max_retries: Option<i64>,
    headers: Vec<(String, String)>,
}

impl ClientBuilder {
    /// The key; `WIDAR_API_KEY` when not given.
    pub fn api_key(mut self, key: impl Into<String>) -> Self {
        self.api_key = Some(key.into());
        self
    }
    /// The address; `WIDAR_BASE_URL`, then the default.
    pub fn base_url(mut self, url: impl Into<String>) -> Self {
        self.base_url = Some(url.into());
        self
    }
    pub fn timeout(mut self, d: Duration) -> Self {
        self.timeout = Some(d);
        self
    }
    pub fn max_retries(mut self, n: i64) -> Self {
        self.max_retries = Some(n);
        self
    }
    pub fn header(mut self, name: impl Into<String>, value: impl Into<String>) -> Self {
        self.headers.push((name.into(), value.into()));
        self
    }

    pub fn build(self) -> Result<Client, Error> {
        let env = |k: &str| std::env::var(k).ok().filter(|v| !v.is_empty());
        let api_key = self
            .api_key
            .filter(|k| !k.is_empty())
            .or_else(|| env("WIDAR_API_KEY"));
        let base = self
            .base_url
            .filter(|u| !u.is_empty())
            .or_else(|| env("WIDAR_BASE_URL"))
            .unwrap_or_else(|| DEFAULT_BASE_URL.to_string());
        let base_url = check_base_url(&base)?;
        let timeout = self.timeout.unwrap_or(DEFAULT_TIMEOUT);
        if timeout.is_zero() {
            return Err(Error::argument("timeout must be above 0"));
        }
        let max_retries = self.max_retries.unwrap_or(DEFAULT_MAX_RETRIES as i64);
        if max_retries < 0 {
            return Err(Error::argument("max_retries must be 0 or more"));
        }
        let http = reqwest::Client::builder()
            .redirect(reqwest::redirect::Policy::none())
            .build()
            .map_err(|e| Error::argument(format!("http client: {e}")))?;
        Ok(Client {
            inner: Arc::new(Inner {
                api_key,
                base_url,
                timeout,
                max_retries: max_retries as u32,
                headers: self.headers,
                http,
            }),
        })
    }
}

fn is_loopback(host: &str) -> bool {
    matches!(host, "localhost" | "127.0.0.1" | "::1" | "[::1]")
}

fn check_base_url(raw: &str) -> Result<String, Error> {
    let u = reqwest::Url::parse(raw).map_err(|_| {
        Error::argument(format!(
            "base_url is not an address: {}",
            redact_address(raw)
        ))
    })?;
    let host = u.host_str().unwrap_or("");
    if (u.scheme() == "https" && !host.is_empty()) || (u.scheme() == "http" && is_loopback(host)) {
        Ok(raw.trim_end_matches('/').to_string())
    } else {
        Err(Error::argument(format!(
            "base_url must be https (http only on this machine), got {}",
            redact_address(raw)
        )))
    }
}

struct Inner {
    api_key: Option<String>,
    base_url: String,
    timeout: Duration,
    max_retries: u32,
    headers: Vec<(String, String)>,
    http: reqwest::Client,
}

/// A client of the widar API. Cheap to clone; clones share connections.
#[derive(Clone)]
pub struct Client {
    inner: Arc<Inner>,
}

struct Raw {
    status: StatusCode,
    headers: HeaderMap,
    body: Vec<u8>,
}

fn query_value(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        Value::Bool(b) => b.to_string(),
        Value::Array(items) => items.iter().map(query_value).collect::<Vec<_>>().join(","),
        Value::Null => String::new(),
        other => other.to_string(),
    }
}

/// One address cut to its scheme, host and path: no user, query or fragment.
fn redact_url(u: &mut reqwest::Url) {
    let _ = u.set_username("");
    let _ = u.set_password(None);
    u.set_query(None);
    u.set_fragment(None);
}

/// What stands in for an address that cannot be read, so cannot be cut.
const WITHHELD: &str = "[address withheld]";

fn is_scheme_char(c: u8) -> bool {
    c.is_ascii_alphanumeric() || matches!(c, b'+' | b'-' | b'.')
}

/// A character of RFC 3986's unreserved set, a sub-delimiter or '%'.
fn is_plain(c: char) -> bool {
    c.is_ascii_alphanumeric()
        || matches!(
            c,
            '.' | '_'
                | '~'
                | '%'
                | '!'
                | '$'
                | '&'
                | '\''
                | '('
                | ')'
                | '*'
                | '+'
                | ','
                | ';'
                | '='
                | '-'
        )
}

/// A character no address holds: a space or a control character, a quote,
/// a backslash (an escape in quoted text), and the others RFC 3986 leaves
/// out.
fn is_unreadable(c: char) -> bool {
    c <= ' ' || c == '\x7f' || matches!(c, '"' | '<' | '>' | '\\' | '^' | '`' | '{' | '|' | '}')
}

fn host_ok(host: &str) -> bool {
    let (name, port) = if let Some(inner) = host.strip_prefix('[') {
        let Some(close) = inner.find(']') else {
            return false;
        };
        if !inner[..close]
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, ':' | '.' | '_' | '~' | '%' | '-'))
        {
            return false;
        }
        ("", &inner[close + 1..])
    } else {
        let colon = host.find(':').unwrap_or(host.len());
        (&host[..colon], &host[colon..])
    };
    name.chars().all(is_plain)
        && (port.is_empty()
            || port
                .strip_prefix(':')
                .is_some_and(|p| p.bytes().all(|b| b.is_ascii_digit())))
}

/// One address cut to its scheme, host and path: never its user, query or
/// fragment. An address that does not read as one (a space, a control
/// character or a second @ in it, a host or path no address has) is
/// withheld but for its scheme, since what in it is a user or a query
/// cannot be told.
fn redact_address(raw: &str) -> String {
    let Some(colon) = raw.find("://") else {
        return WITHHELD.to_string();
    };
    let scheme = &raw[..colon];
    if !scheme
        .as_bytes()
        .first()
        .is_some_and(u8::is_ascii_alphabetic)
        || !scheme.bytes().all(is_scheme_char)
    {
        return WITHHELD.to_string();
    }
    let cut = format!("{scheme}://{WITHHELD}");
    if raw.chars().any(is_unreadable) {
        return cut;
    }
    let rest = &raw[colon + 3..];
    let end = rest.find(['/', '?', '#']).unwrap_or(rest.len());
    let mut authority = &rest[..end];
    let after = &rest[end..];
    let path = &after[..after.find(['?', '#']).unwrap_or(after.len())];
    if let Some(at) = authority.rfind('@') {
        if !authority[..at].chars().all(|c| is_plain(c) || c == ':') {
            return cut;
        }
        authority = &authority[at + 1..];
    }
    if !host_ok(authority)
        || !path
            .chars()
            .all(|c| is_plain(c) || matches!(c, ':' | '@' | '/'))
    {
        return cut;
    }
    format!("{scheme}://{authority}{path}")
}

/// Where a double-quoted address whose text starts at `from` closes, escapes
/// and all.
fn closing_quote(text: &str, from: usize) -> Option<usize> {
    let bytes = text.as_bytes();
    let mut i = from;
    while i < bytes.len() {
        match bytes[i] {
            b'"' => return Some(i),
            b'\\' if i + 1 < bytes.len() && bytes[i + 1] != b'\n' => {
                i += 1 + text[i + 1..].chars().next().map_or(1, char::len_utf8);
            }
            b'\\' => return None,
            _ => i += 1,
        }
    }
    None
}

/// `text` with every address in it cut as `redact_address` cuts it: one
/// already withheld; one in double quotes, read whole, escapes and all; one
/// with a user, read to its last @ before its path, spaces and all; or one
/// written as it is, up to a space, a quote or an angle bracket. A signed
/// address's query (its signature), fragment and user never reach an error.
fn redact_urls(text: &str) -> String {
    let stops = |c: char| c.is_whitespace() || matches!(c, '"' | '\'' | '<' | '>');
    let bytes = text.as_bytes();
    let mut out = String::with_capacity(text.len());
    let mut done = 0;
    let mut from = 0;
    while let Some(found) = text[from..].find("://") {
        let k = from + found;
        // the scheme: from the first letter of the run of scheme characters
        // before "://", never reaching into what was already cut
        let mut run = k;
        while run > done && is_scheme_char(bytes[run - 1]) {
            run -= 1;
        }
        let Some(start) = (run..k).find(|&j| bytes[j].is_ascii_alphabetic()) else {
            from = k + 3;
            continue;
        };
        let tail = &text[k + 3..];
        let quoted = start > done && bytes[start - 1] == b'"';
        let (open, end, cut) = match quoted.then(|| closing_quote(text, k + 3)).flatten() {
            Some(close) => (
                start - 1,
                close + 1,
                format!("\"{}\"", redact_address(&text[start..close])),
            ),
            None => {
                let auth = tail
                    .find(['/', '?', '#', '"', '\'', '<', '>', '\r', '\n'])
                    .unwrap_or(tail.len());
                let len = if tail.starts_with(WITHHELD) {
                    WITHHELD.len()
                } else if let Some(at) = tail[..auth].rfind('@') {
                    at + 1 + tail[at + 1..].find(stops).unwrap_or(tail.len() - at - 1)
                } else {
                    tail.find(stops).unwrap_or(tail.len())
                };
                let end = k + 3 + len;
                (start, end, redact_address(&text[start..end]))
            }
        };
        out.push_str(&text[done..open]);
        out.push_str(&cut);
        done = end;
        from = end;
    }
    out.push_str(&text[done..]);
    out
}

fn file_name_of(disposition: Option<&str>) -> Option<String> {
    disposition?.split(';').map(str::trim).find_map(|p| {
        p.to_ascii_lowercase()
            .starts_with("filename=")
            .then(|| p[9..].trim().trim_matches('"').to_string())
    })
}

fn should_retry(raw: &Raw) -> bool {
    match error::header(&raw.headers, "x-widar-should-retry")
        .map(|v| v.to_ascii_lowercase())
        .as_deref()
    {
        Some("true") => true,
        Some("false") => false,
        _ => {
            raw.status.as_u16() == 408 || raw.status.as_u16() == 429 || raw.status.is_server_error()
        }
    }
}

fn wait_of(headers: Option<&HeaderMap>, attempt: u32) -> Duration {
    if let Some(h) = headers {
        if let Some(ms) = error::header(h, "retry-after-ms").and_then(|v| v.parse::<f64>().ok()) {
            return Duration::from_secs_f64((ms / 1000.0).clamp(0.0, MAX_WAIT));
        }
        if let Some(ra) = error::header(h, "retry-after") {
            if let Ok(s) = ra.parse::<f64>() {
                return Duration::from_secs_f64(s.clamp(0.0, MAX_WAIT));
            }
            if let Ok(at) = httpdate::parse_http_date(&ra) {
                let left = at
                    .duration_since(std::time::SystemTime::now())
                    .unwrap_or_default();
                return left.min(Duration::from_secs_f64(MAX_WAIT));
            }
        }
    }
    let base = (0.5 * 2f64.powi(attempt as i32)).min(8.0);
    Duration::from_secs_f64(base * (0.5 + rand::random::<f64>() * 0.5))
}

fn content_type_of(path: &Path) -> &'static str {
    match path
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| e.to_ascii_lowercase())
        .as_deref()
    {
        Some("pdf") => "application/pdf",
        Some("jpg" | "jpeg") => "image/jpeg",
        Some("png") => "image/png",
        Some("gif") => "image/gif",
        Some("webp") => "image/webp",
        Some("avif") => "image/avif",
        Some("heic") => "image/heic",
        Some("heif") => "image/heif",
        Some("tif" | "tiff") => "image/tiff",
        Some("mp3") => "audio/mpeg",
        Some("m4a") => "audio/mp4",
        Some("wav") => "audio/wav",
        Some("flac") => "audio/flac",
        Some("ogg") => "audio/ogg",
        Some("mp4") => "video/mp4",
        Some("mov") => "video/quicktime",
        Some("webm") => "video/webm",
        Some("txt") => "text/plain",
        Some("md") => "text/markdown",
        Some("c2pa") => "application/c2pa",
        Some("dng") => "image/x-adobe-dng",
        Some("jxl") => "image/jxl",
        Some("svg") => "image/svg+xml",
        Some("aac") => "audio/aac",
        Some("opus") => "audio/opus",
        Some("avi") => "video/x-msvideo",
        Some("markdown") => "text/markdown",
        Some("epub") => "application/epub+zip",
        Some("docx") => "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
        Some("xlsx") => "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
        Some("pptx") => "application/vnd.openxmlformats-officedocument.presentationml.presentation",
        Some("odt") => "application/vnd.oasis.opendocument.text",
        Some("ods") => "application/vnd.oasis.opendocument.spreadsheet",
        Some("odp") => "application/vnd.oasis.opendocument.presentation",
        Some("odg") => "application/vnd.oasis.opendocument.graphics",
        Some("oxps") => "application/oxps",
        _ => "application/octet-stream",
    }
}

impl Client {
    /// A client with every setting from the environment and the defaults.
    pub fn new() -> Result<Self, Error> {
        ClientBuilder::default().build()
    }

    pub fn builder() -> ClientBuilder {
        ClientBuilder::default()
    }

    /// Calls one operation of the API by its id, `systems.get`. With
    /// `options.content`, the bytes are the call's body and `params` go in
    /// the query.
    pub async fn request(
        &self,
        operation: &str,
        path: &[&str],
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        let op = OPERATIONS
            .iter()
            .find(|o| o.id == operation)
            .ok_or_else(|| Error::argument(format!("no operation {operation}")))?;
        if path.len() != op.path_params.len() {
            return Err(Error::argument(format!(
                "{operation} takes {} path parameters, got {}",
                op.path_params.len(),
                path.len()
            )));
        }
        let mut url_path = op.path.to_string();
        for (name, value) in op.path_params.iter().zip(path) {
            if value.is_empty() {
                return Err(Error::argument(format!("{name} is required")));
            }
            // A dot segment is folded away by URL parsers and a slash
            // reaches another route under the same key; no id holds either.
            if matches!(*value, "." | "..") || value.contains(['/', '\\']) {
                return Err(Error::argument(format!("{name} is not an id: {value:?}")));
            }
            url_path = url_path.replacen(
                &format!("{{{name}}}"),
                &utf8_percent_encode(value, SEGMENT).to_string(),
                1,
            );
        }
        let mut url = format!("{}{}", self.inner.base_url, url_path);
        let mut headers: Vec<(String, String)> =
            vec![("User-Agent".into(), format!("widar-rust/{VERSION}"))];
        if let Some(key) = &self.inner.api_key {
            headers.push(("Authorization".into(), format!("Bearer {key}")));
        }
        let params = match params {
            None | Some(Value::Null) => Map::new(),
            Some(Value::Object(m)) => m,
            Some(_) => return Err(Error::argument("params must be a JSON object")),
        };
        let CallOptions {
            idempotency_key,
            headers: extra_headers,
            timeout,
            content,
            content_type,
        } = options;
        let read = op.method == "GET" || op.method == "DELETE";
        if read && content.is_some() {
            return Err(Error::argument(format!(
                "a {} call takes no content",
                op.method
            )));
        }
        let mut body = None;
        if read || content.is_some() {
            let pairs: Vec<String> = params
                .iter()
                .filter(|(_, v)| !v.is_null())
                .map(|(k, v)| {
                    format!(
                        "{}={}",
                        utf8_percent_encode(k, SEGMENT),
                        utf8_percent_encode(&query_value(v), SEGMENT)
                    )
                })
                .collect();
            if !pairs.is_empty() {
                url = format!("{url}?{}", pairs.join("&"));
            }
            if let Some(bytes) = content {
                body = Some(bytes);
                headers.push((
                    "Content-Type".into(),
                    content_type.unwrap_or_else(|| "application/octet-stream".into()),
                ));
            }
        } else {
            body = Some(
                serde_json::to_vec(&Value::Object(params))
                    .map_err(|e| Error::argument(e.to_string()))?,
            );
            headers.push(("Content-Type".into(), "application/json".into()));
        }
        if op.method != "GET" {
            let key = idempotency_key.unwrap_or_else(|| uuid::Uuid::new_v4().to_string());
            headers.push(("Idempotency-Key".into(), key));
        }
        headers.extend(self.inner.headers.iter().cloned());
        headers.extend(extra_headers);
        let method =
            Method::from_bytes(op.method.as_bytes()).map_err(|e| Error::argument(e.to_string()))?;
        let timeout = timeout.unwrap_or(self.inner.timeout);
        let raw = self.send(method, &url, &headers, body, timeout).await?;
        parse(raw)
    }

    async fn attempt(
        &self,
        method: Method,
        url: &str,
        headers: &[(String, String)],
        body: Option<Vec<u8>>,
        timeout: Duration,
    ) -> Result<Raw, Error> {
        let mut map = HeaderMap::new();
        for (k, v) in headers {
            let name = HeaderName::from_bytes(k.as_bytes())
                .map_err(|_| Error::argument(format!("bad header name {k}")))?;
            let value = HeaderValue::from_str(v)
                .map_err(|_| Error::argument(format!("bad header value for {k}")))?;
            map.insert(name, value);
        }
        let mut req = self
            .inner
            .http
            .request(method, url)
            .headers(map)
            .timeout(timeout);
        if let Some(b) = body {
            req = req.body(b);
        }
        let classify = |mut e: reqwest::Error| {
            if e.is_timeout() {
                Error::new(
                    ErrorKind::Timeout,
                    format!("No answer within {} seconds.", timeout.as_secs_f64()),
                )
            } else {
                if let Some(u) = e.url_mut() {
                    redact_url(u);
                }
                Error::new(
                    ErrorKind::Connection,
                    format!("Could not reach the API: {}", redact_urls(&e.to_string())),
                )
            }
        };
        let resp = req.send().await.map_err(classify)?;
        let status = resp.status();
        let headers = resp.headers().clone();
        let body = resp.bytes().await.map_err(classify)?.to_vec();
        Ok(Raw {
            status,
            headers,
            body,
        })
    }

    async fn send(
        &self,
        method: Method,
        url: &str,
        headers: &[(String, String)],
        body: Option<Vec<u8>>,
        timeout: Duration,
    ) -> Result<Raw, Error> {
        let mut attempt = 0;
        loop {
            let (failure, retry, seen) = match self
                .attempt(method.clone(), url, headers, body.clone(), timeout)
                .await
            {
                Ok(raw) if raw.status.is_success() => return Ok(raw),
                Ok(raw) => (
                    Error::from_answer(raw.status.as_u16(), &raw.headers, &raw.body),
                    should_retry(&raw),
                    Some(raw.headers),
                ),
                Err(e) if e.kind == ErrorKind::Argument => return Err(e),
                Err(e) => (e, true, None),
            };
            if retry && attempt < self.inner.max_retries {
                tokio::time::sleep(wait_of(seen.as_ref(), attempt)).await;
                attempt += 1;
                continue;
            }
            return Err(failure);
        }
    }

    /// Marks, signs and timestamps one file (`markings.create`): its bytes
    /// are sent as they are, with the type its extension names, and `params`
    /// (`system` among them) in the query. Answers the marked file as
    /// [`Answer::File`], its ids in [`Download::headers`].
    pub async fn mark_file(
        &self,
        path: impl AsRef<Path>,
        params: Option<Value>,
    ) -> Result<Answer, Error> {
        self.send_file("markings.create", path.as_ref(), params)
            .await
    }

    /// Verifies one file (`verifications.create`): its bytes sent as they
    /// are, `params` (`scope`, `wait`) in the query. Answers the findings.
    pub async fn verify_file(
        &self,
        path: impl AsRef<Path>,
        params: Option<Value>,
    ) -> Result<Answer, Error> {
        self.send_file("verifications.create", path.as_ref(), params)
            .await
    }

    async fn send_file(
        &self,
        operation: &str,
        path: &Path,
        params: Option<Value>,
    ) -> Result<Answer, Error> {
        let data = tokio::fs::read(path)
            .await
            .map_err(|e| Error::argument(format!("cannot read {}: {e}", path.display())))?;
        let options = CallOptions {
            content: Some(data),
            content_type: Some(content_type_of(path).into()),
            ..CallOptions::default()
        };
        self.request(operation, &[], params, options).await
    }

    /// Uploads one file and answers its upload: `upload_id` to name in a
    /// marking batch (purpose `document`, the default when `None`), a check
    /// of a large file (`verification`) or a long audio or video marking
    /// (`marking`).
    pub async fn upload_file(
        &self,
        path: impl AsRef<Path>,
        purpose: Option<&str>,
    ) -> Result<Value, Error> {
        let path = path.as_ref();
        let data = tokio::fs::read(path)
            .await
            .map_err(|e| Error::argument(format!("cannot read {}: {e}", path.display())))?;
        let b64 = base64::engine::general_purpose::STANDARD;
        let file = json!({
            "file_name": path.file_name().and_then(|n| n.to_str()).unwrap_or("file"),
            "content_type": content_type_of(path),
            "byte_size": data.len(),
            "checksum": b64.encode(Md5::digest(&data)),
            "sha256": b64.encode(Sha256::digest(&data)),
        });
        let answer = self
            .request(
                "uploads.create",
                &[],
                Some(json!({ "purpose": purpose.unwrap_or("document"), "files": [file] })),
                CallOptions::default(),
            )
            .await?;
        let upload = answer.json()["uploads"][0].clone();
        if !upload.is_object() {
            return Err(Error::new(
                ErrorKind::Server,
                "The upload answer holds no upload.",
            ));
        }
        self.put(&upload, data).await?;
        Ok(upload)
    }

    async fn put(&self, upload: &Value, data: Vec<u8>) -> Result<(), Error> {
        let url = upload["url"].as_str().unwrap_or("");
        let ok = reqwest::Url::parse(url)
            .map(|u| {
                u.scheme() == "https"
                    || (u.scheme() == "http" && is_loopback(u.host_str().unwrap_or("")))
            })
            .unwrap_or(false);
        if !ok {
            return Err(Error::upload(
                None,
                "The upload address is not https; nothing was sent.",
            ));
        }
        let headers: Vec<(String, String)> = upload["headers"]
            .as_object()
            .map(|m| {
                m.iter()
                    .map(|(k, v)| (k.clone(), v.as_str().unwrap_or("").to_string()))
                    .collect()
            })
            .unwrap_or_default();
        let mut attempt = 0;
        loop {
            let (failure, retry, seen) = match self
                .attempt(
                    Method::PUT,
                    url,
                    &headers,
                    Some(data.clone()),
                    self.inner.timeout,
                )
                .await
            {
                Ok(raw) if raw.status.is_success() => return Ok(()),
                Ok(raw) => {
                    let s = raw.status.as_u16();
                    (
                        Error::upload(Some(s), format!("The storage refused the file ({s}).")),
                        s >= 500 || s == 429,
                        Some(raw.headers),
                    )
                }
                Err(e) if e.kind == ErrorKind::Argument => return Err(e),
                Err(e) => (
                    Error::upload(
                        None,
                        format!("Could not reach the storage: {}", redact_urls(&e.message)),
                    ),
                    true,
                    None,
                ),
            };
            if retry && attempt < self.inner.max_retries {
                tokio::time::sleep(wait_of(seen.as_ref(), attempt)).await;
                attempt += 1;
                continue;
            }
            return Err(failure);
        }
    }
}

fn parse(raw: Raw) -> Result<Answer, Error> {
    if raw.status == StatusCode::NO_CONTENT || raw.body.is_empty() {
        return Ok(Answer::Json(Value::Null));
    }
    let kind = error::header(&raw.headers, "content-type")
        .unwrap_or_default()
        .split(';')
        .next()
        .unwrap_or("")
        .trim()
        .to_ascii_lowercase();
    if kind == "application/json" || kind.ends_with("+json") {
        return serde_json::from_slice(&raw.body)
            .map(Answer::Json)
            .map_err(|_| Error {
                status: Some(raw.status.as_u16()),
                ..Error::new(
                    ErrorKind::Api,
                    format!(
                        "The API answered {} with a body that is not JSON.",
                        raw.status.as_u16()
                    ),
                )
            });
    }
    Ok(Answer::File(Download {
        data: raw.body,
        content_type: if kind.is_empty() {
            "application/octet-stream".into()
        } else {
            kind
        },
        file_name: file_name_of(error::header(&raw.headers, "content-disposition").as_deref()),
        headers: raw
            .headers
            .iter()
            .filter_map(|(k, v)| {
                Some((
                    k.as_str().to_ascii_lowercase(),
                    v.to_str().ok()?.to_string(),
                ))
            })
            .collect(),
    }))
}

/// A group of operations, `client.systems()`.
#[derive(Clone, Copy)]
pub struct Resource<'a> {
    client: &'a Client,
}

impl<'a> Resource<'a> {
    async fn call(
        &self,
        operation: &str,
        path: &[&str],
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.client.request(operation, path, params, options).await
    }
}

/// One operation of the API.
#[derive(Clone, Copy, Debug)]
pub struct Operation {
    pub id: &'static str,
    pub method: &'static str,
    pub path: &'static str,
    pub path_params: &'static [&'static str],
    /// Public calls take no key.
    pub public: bool,
}

#[cfg(test)]
mod tests {
    use super::{redact_address, redact_urls, WITHHELD};

    #[test]
    fn an_address_keeps_its_scheme_host_and_path_only() {
        for (text, want) in [
            (
                "error sending request for url (http://127.0.0.1:9/_storage/upl_1?X-Signature=sig#f)",
                "error sending request for url (http://127.0.0.1:9/_storage/upl_1",
            ),
            (
                "Put \"https://user:pw@s3.example.com/b/k?X-Amz-Signature=sig\": refused",
                "Put \"https://s3.example.com/b/k\": refused",
            ),
            ("https://h/p#frag and http://x/y", "https://h/p and http://x/y"),
            ("1://a?b and no address", "1://a?b and no address"),
            ("plain text", "plain text"),
            ("é://ü?x ftp://a@b/c?d", "é://ü?x ftp://b/c"),
        ] {
            assert_eq!(redact_urls(text), want, "{text}");
        }
    }

    /// An address that does not read as one (a space, a control character
    /// or a second @ in it) is withheld but for its scheme, quoted, bare or
    /// on its own.
    #[test]
    fn an_address_that_does_not_read_as_one_is_withheld() {
        let w = WITHHELD;
        for (text, want) in [
            (
                "Put \"http://127.0.0.1:9/_storage/upl_1?X-Signature=sig#sig\": dial tcp"
                    .to_string(),
                "Put \"http://127.0.0.1:9/_storage/upl_1\": dial tcp".to_string(),
            ),
            (
                "https://user:pw@s3.example.com/b/k?X-Amz-Signature=sig and ftp://a/b#c".into(),
                "https://s3.example.com/b/k and ftp://a/b".into(),
            ),
            (
                "parse \"http://u:p@127.0.0.1:9/v1/x?c=a\\x7fsig\": invalid".into(),
                format!("parse \"http://{w}\": invalid"),
            ),
            (
                "credentials: http://agent sig:pw-sig@127.0.0.1:9/x?X-Signature=sig".into(),
                format!("credentials: http://{w}"),
            ),
            (
                "error sending request for url (http://agent-sig:pw@sig@127.0.0.1:9/x?sig)".into(),
                format!("error sending request for url (http://{w}"),
            ),
            (
                "base URL is not an address: \"https://u:pw-sig@[::1/v1?k=sig\"".into(),
                format!("base URL is not an address: \"https://{w}\""),
            ),
            (
                format!("refused: http://{w} and \"https://{w}\""),
                format!("refused: http://{w} and \"https://{w}\""),
            ),
        ] {
            assert_eq!(redact_urls(&text), want, "{text}");
        }
        for (raw, want) in [
            (
                "https://u:p@api.example.com/v1/x?token=sig#sig",
                "https://api.example.com/v1/x".to_string(),
            ),
            (
                "http://[::1]:9/_storage/upl_1?X-Signature=sig",
                "http://[::1]:9/_storage/upl_1".into(),
            ),
            ("https://user:p ss@host/x?token=sig", format!("https://{w}")),
            (
                "https://agent-sig:pw@sig@host/x?token=sig",
                format!("https://{w}"),
            ),
            (
                "http://u:p@127.0.0.1:9/v1/x?c=a\x7fsig",
                format!("http://{w}"),
            ),
            ("user:pw-sig@host/x?token=sig", w.to_string()),
        ] {
            assert_eq!(redact_address(raw), want, "{raw}");
        }
    }
}
