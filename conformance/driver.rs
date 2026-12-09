//! The conformance driver: one case a line in, one result a line out. Run
//! by conformance/runner/run.py; it calls the generated methods themselves
//! through dispatch.rs.

#![allow(clippy::result_large_err)]

#[path = "dispatch.rs"]
mod dispatch;

use std::time::Duration;

use base64::Engine;
use serde_json::{json, Value};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use widar::{Answer, CallOptions, Client, Error};

fn make_client(c: &Value) -> Result<Client, Error> {
    let mut b = Client::builder();
    if let Some(k) = c["api_key"].as_str() {
        b = b.api_key(k);
    }
    if let Some(u) = c["base_url"].as_str() {
        b = b.base_url(u);
    }
    if let Some(t) = c["timeout"].as_f64() {
        b = if t <= 0.0 {
            b.timeout(Duration::ZERO)
        } else {
            b.timeout(Duration::from_secs_f64(t))
        };
    }
    if let Some(n) = c["max_retries"].as_i64() {
        b = b.max_retries(n);
    }
    if let Some(h) = c["headers"].as_object() {
        for (k, v) in h {
            b = b.header(k.clone(), v.as_str().unwrap_or("").to_string());
        }
    }
    b.build()
}

fn encode(a: Answer) -> Value {
    match a {
        Answer::Json(v) => json!({ "kind": "json", "value": v }),
        Answer::File(d) => json!({
            "kind": "binary",
            "base64": base64::engine::general_purpose::STANDARD.encode(&d.data),
            "content_type": d.content_type,
            "file_name": d.file_name,
            "headers": d.headers.into_iter().map(|(k, v)| (k, Value::String(v))).collect::<serde_json::Map<String, Value>>(),
        }),
    }
}

async fn run(c: &Value) -> Result<Value, Error> {
    let client = make_client(&c["client"])?;
    if let Some(h) = c.get("helper") {
        let path = h["path"].as_str().unwrap_or("");
        return match h["name"].as_str() {
            Some("upload_file") => client
                .upload_file(path, h["purpose"].as_str())
                .await
                .map(|v| json!({ "kind": "json", "value": v })),
            Some("mark_file") => client
                .mark_file(path, h.get("params").cloned())
                .await
                .map(encode),
            Some("verify_file") => client
                .verify_file(path, h.get("params").cloned())
                .await
                .map(encode),
            _ => Ok(json!({ "kind": "json", "value": null })),
        };
    }
    let call = &c["call"];
    let op = call["operation"].as_str().unwrap_or("");
    let path: Vec<String> = call["path"]
        .as_array()
        .map(|a| {
            a.iter()
                .map(|v| v.as_str().unwrap_or("").to_string())
                .collect()
        })
        .unwrap_or_default();
    let params = call.get("params").cloned().filter(|v| !v.is_null());
    let mut answer = None;
    for _ in 0..call["repeat"].as_u64().unwrap_or(1).max(1) {
        let mut o = CallOptions::default();
        if let Some(k) = call["options"]["idempotency_key"].as_str() {
            o.idempotency_key = Some(k.to_string());
        }
        if let Some(h) = call["options"]["headers"].as_object() {
            o.headers = h
                .iter()
                .map(|(k, v)| (k.clone(), v.as_str().unwrap_or("").to_string()))
                .collect();
        }
        if let Some(f) = call["options"]["content_file"].as_str() {
            // the runner names a fixture of the suite, which is always there
            o.content = Some(tokio::fs::read(f).await.expect("the case's content file"));
            o.content_type = call["options"]["content_type"].as_str().map(str::to_string);
        }
        let r = match dispatch::dispatch(&client, op, &path, params.clone(), o.clone()).await {
            Some(r) => r,
            None => {
                let refs: Vec<&str> = path.iter().map(String::as_str).collect();
                client.request(op, &refs, params.clone(), o).await
            }
        };
        answer = Some(r?);
    }
    Ok(encode(answer.expect("one call at least")))
}

#[tokio::main]
async fn main() {
    let mut lines = BufReader::new(tokio::io::stdin()).lines();
    let mut out = tokio::io::stdout();
    while let Ok(Some(line)) = lines.next_line().await {
        let c: Value = serde_json::from_str(&line).expect("a case");
        let mut res = match run(&c).await {
            Ok(v) => {
                let mut m = v;
                m["ok"] = json!(true);
                m
            }
            Err(e) if !e.is_api() => {
                json!({ "ok": false, "error": { "class": "ArgumentError", "message": e.message } })
            }
            Err(e) => json!({ "ok": false, "error": {
                "class": e.kind.class_name(), "is_base": true, "status": e.status, "code": e.code, "message": e.message,
                "request_id": e.request_id, "doc_url": e.doc_url, "retry_after": e.retry_after, "issues": e.issues, "details": e.details,
            }}),
        };
        res["id"] = c["id"].clone();
        out.write_all(format!("{res}\n").as_bytes())
            .await
            .expect("stdout");
        out.flush().await.expect("stdout");
    }
}
