//! Every error the SDK gives: one type, one kind a kind of answer.

use std::fmt;

use reqwest::header::HeaderMap;
use serde_json::{Map, Value};

/// What kind of answer an [`Error`] is. [`ErrorKind::class_name`] is the
/// class name every SDK uses for it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ErrorKind {
    /// Found before a request was sent: a bad option, an unknown operation,
    /// a missing path parameter, an unreadable file.
    Argument,
    /// Any other answer: the base of every API error.
    Api,
    BadRequest,
    Authentication,
    InsufficientCredit,
    PermissionDenied,
    NotFound,
    Conflict,
    RequestTooLarge,
    Validation,
    RateLimit,
    ServiceUnavailable,
    Server,
    Connection,
    Timeout,
}

impl ErrorKind {
    pub fn class_name(self) -> &'static str {
        match self {
            ErrorKind::Argument => "ArgumentError",
            ErrorKind::Api => "WidarError",
            ErrorKind::BadRequest => "BadRequestError",
            ErrorKind::Authentication => "AuthenticationError",
            ErrorKind::InsufficientCredit => "InsufficientCreditError",
            ErrorKind::PermissionDenied => "PermissionDeniedError",
            ErrorKind::NotFound => "NotFoundError",
            ErrorKind::Conflict => "ConflictError",
            ErrorKind::RequestTooLarge => "RequestTooLargeError",
            ErrorKind::Validation => "ValidationError",
            ErrorKind::RateLimit => "RateLimitError",
            ErrorKind::ServiceUnavailable => "ServiceUnavailableError",
            ErrorKind::Server => "ServerError",
            ErrorKind::Connection => "APIConnectionError",
            ErrorKind::Timeout => "APITimeoutError",
        }
    }

    fn of_status(status: u16) -> ErrorKind {
        match status {
            400 => ErrorKind::BadRequest,
            401 => ErrorKind::Authentication,
            402 => ErrorKind::InsufficientCredit,
            403 => ErrorKind::PermissionDenied,
            404 => ErrorKind::NotFound,
            409 => ErrorKind::Conflict,
            413 => ErrorKind::RequestTooLarge,
            422 => ErrorKind::Validation,
            429 => ErrorKind::RateLimit,
            503 => ErrorKind::ServiceUnavailable,
            s if s >= 500 => ErrorKind::Server,
            _ => ErrorKind::Api,
        }
    }
}

/// An error of a call. `status` is `None` when no answer came.
#[derive(Clone, Debug)]
pub struct Error {
    pub kind: ErrorKind,
    pub status: Option<u16>,
    pub code: Option<String>,
    pub message: String,
    pub request_id: Option<String>,
    pub doc_url: Option<String>,
    pub issues: Option<Vec<Value>>,
    pub details: Option<Map<String, Value>>,
    /// The wait the API asked for, in seconds.
    pub retry_after: Option<f64>,
}

impl Error {
    pub(crate) fn new(kind: ErrorKind, message: impl Into<String>) -> Self {
        Error {
            kind,
            status: None,
            code: None,
            message: message.into(),
            request_id: None,
            doc_url: None,
            issues: None,
            details: None,
            retry_after: None,
        }
    }

    pub(crate) fn argument(message: impl Into<String>) -> Self {
        Error::new(ErrorKind::Argument, message)
    }

    pub(crate) fn upload(status: Option<u16>, message: impl Into<String>) -> Self {
        Error {
            status,
            code: Some("upload_failed".into()),
            ..Error::new(ErrorKind::Api, message)
        }
    }

    /// Whether the error came from the API or from reaching it, not from an
    /// argument.
    pub fn is_api(&self) -> bool {
        self.kind != ErrorKind::Argument
    }

    pub(crate) fn from_answer(status: u16, headers: &HeaderMap, body: &[u8]) -> Self {
        let mut e = Error::new(ErrorKind::of_status(status), String::new());
        e.status = Some(status);
        e.request_id =
            header(headers, "x-request-id").or_else(|| header(headers, "x-widar-request-id"));
        e.retry_after = retry_after(headers);
        let parsed: Option<Value> = serde_json::from_slice(body).ok();
        match parsed
            .as_ref()
            .and_then(|v| v.get("error"))
            .and_then(Value::as_object)
        {
            Some(err) => {
                e.message = err
                    .get("message")
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_string();
                e.code = err.get("code").and_then(Value::as_str).map(str::to_string);
                e.doc_url = err
                    .get("doc_url")
                    .and_then(Value::as_str)
                    .map(str::to_string);
                e.issues = err.get("issues").and_then(Value::as_array).cloned();
                e.details = err.get("details").and_then(Value::as_object).cloned();
            }
            None => e.message = format!("The API answered {status} with no error body."),
        }
        e
    }
}

pub(crate) fn header(headers: &HeaderMap, name: &str) -> Option<String> {
    headers
        .get(name)
        .and_then(|v| v.to_str().ok())
        .map(str::to_string)
}

pub(crate) fn retry_after(headers: &HeaderMap) -> Option<f64> {
    if let Some(ms) = header(headers, "retry-after-ms").and_then(|v| v.parse::<f64>().ok()) {
        return Some(ms / 1000.0);
    }
    header(headers, "retry-after").and_then(|v| v.parse::<f64>().ok())
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match (self.status, &self.code) {
            (Some(s), Some(c)) => write!(f, "{s} {c}: {}", self.message)?,
            _ => write!(f, "{}", self.message)?,
        }
        if let Some(id) = &self.request_id {
            write!(f, " (request {id})")?;
        }
        Ok(())
    }
}

impl std::error::Error for Error {}
