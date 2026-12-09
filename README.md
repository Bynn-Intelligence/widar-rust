# widar for Rust

The widar API from Rust: mark your outputs with an invisible watermark and a signed C2PA credential, verify them, and do everything else the console does. One method for each call of the API, typed errors, retries that are safe to repeat, and files sent as they are.

Rust 1.89 or later, on tokio.

```
cargo add widar
```

## Mark a file

Set `WIDAR_API_KEY` to a secret key from the console, under Developers. A test key (`wd_test_`) works in test mode: free, with test certificates and test timestamps that no validator trusts. Use a secret key on your server only, never in a browser or an app.

Each output is marked for one of your systems, the generative AI system or product that made it.

```rust
let widar = widar::Client::new()?; // reads WIDAR_API_KEY
let answer = widar
    .mark_file("image.png", Some(serde_json::json!({ "system": "sys_0193f6b8e1a47c2d9b3f5a6e7d8c9b0a" })))
    .await?;
if let widar::Answer::File(marked) = answer {
    tokio::fs::write("image.marked.png", &marked.data).await?;
    println!("{:?}", marked.header("widar-mark-id"));
}
```

The answer is the marked file: an invisible watermark, a signed C2PA credential and a timestamp, in one call. Its ids come back as headers: `widar-mark-id` (the mark record), `widar-manifest-id` and `widar-timestamp-id`. The file's bytes are sent as they are, with their media type, and the parameters go in the query. widar keeps a record of what was marked (hashes and metadata), never the file.

## Verify a file

```rust
let verification = widar
    .verify_file("image.marked.png", Some(serde_json::json!({ "scope": "own" })))
    .await?;
println!("{}", verification.json()["findings"]);
```

The answer is the verification: its findings, one for each widar watermark, C2PA credential or other mark looked for, each found or not, with who signed it and when. A finding is never a verdict, and "no mark found" never means a person made the file. `scope` is `own` (your systems, the default) or `all`.

## Every call of the API

Each call is a method on its resource. The ids in the path come first, in order; an id that is empty, `.` or `..`, or holds a slash, is refused before anything is sent. Every other parameter goes in one map: the query of a `GET` or a `DELETE`, the JSON body of any other call. The answer is the API's JSON exactly as it was sent, numbers and empty objects included.

```rust
use serde_json::json;
use widar::CallOptions;

let systems = widar.systems().list(Some(json!({ "limit": 20 })), CallOptions::default()).await?;
let domain = widar
    .domains()
    .create(
        Some(json!({ "name": "example.com" })),
        CallOptions { idempotency_key: Some("domain-example-com".into()), ..Default::default() },
    )
    .await?;
```

A new domain answers its challenges: a DNS TXT record or a file on the domain, which widar checks until the domain is validated. The calls and their parameters are listed at https://widar.com/docs, one page for each resource.

A list answers `object`, `items`, `has_more` and `next_cursor`: pass `next_cursor` back as `cursor` for the next page.

## Errors

```rust
match widar.systems().get("sys_0193f6b8e1a47c2d9b3f5a6e7d8c9b0a", None, Default::default()).await {
    Err(e) if e.kind == widar::ErrorKind::NotFound => println!("no such system"),
    Err(e) => println!("{:?} {:?} {:?}", e.status, e.code, e.request_id),
    Ok(system) => println!("{}", system.json()),
}
```

| Answer | Error |
|---|---|
| `400` | `BadRequestError` |
| `401` | `AuthenticationError` |
| `402` | `InsufficientCreditError` |
| `403` | `PermissionDeniedError` |
| `404` | `NotFoundError` |
| `409` | `ConflictError` |
| `413` | `RequestTooLargeError` |
| `422` | `ValidationError`, with `issues` |
| `429` | `RateLimitError`, with `retry_after` |
| `503` | `ServiceUnavailableError`, with `retry_after` |
| Any other `5xx` | `ServerError` |
| No answer | `APIConnectionError`, or `APITimeoutError` |

In Rust each is an `ErrorKind` of `widar::Error`: `ErrorKind::NotFound` and the like.

Every error carries the API's `status`, `code`, `message`, `request_id`, `doc_url`, `issues` and `details`. The code is stable, so decide on it. Quote the request id when you write to support.

## Retries and idempotency keys

A call is tried up to three times: after a `408`, a `429`, any `5xx`, a timeout or a lost connection. The client waits as long as the API asks (`Retry-After`), up to a minute, and otherwise about half a second, then a second. It never tries a `400`, `401`, `402`, `403`, `404`, `409` or `422` again.

Every write carries an `Idempotency-Key` header, the same one on each try, so a call is never done twice. The client makes one when you pass none.

Redirects are never followed, and the address must be `https` (plain `http` only on your own machine), so the key never travels unencrypted.

## The client

`Client::builder().api_key(...).base_url(...).timeout(...).max_retries(...).header(...).build()`. Every setting is optional: the key falls back to `WIDAR_API_KEY`, the address to `WIDAR_BASE_URL`, then `https://api.widar.com`. Each try may take 60 seconds, with 2 retries.

Files: `mark_file(path, params)`, `verify_file(path, params)`, `upload_file(path, purpose)` (`document` by default, `verification` or `marking`); any call takes a file's bytes as `CallOptions { content, content_type, .. }`. Every call answers an `Answer`: `Json(Value)` or `File(Download)` with `data`, `content_type`, `file_name`, `headers` and `header(name)`.

Any route by its id or its path: `request(operation_id, path, params, options)`.

## Documentation

Every call, with its parameters, its answer and an example in each language: https://widar.com/docs. This SDK and its siblings: https://widar.com/docs/sdks.

## Support

Write to support@widar.com, with the request id of the call when you have one. Report a security issue to security@widar.com, as `SECURITY.md` says.

## Licence

Apache-2.0. See `LICENSE`.
