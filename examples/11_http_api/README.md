# 11 — HTTP API (`axum` + `tokio` vs Built-in `@derive(http.Api)`)

Rust's `axum` + `tokio` + `serde` stack is clean and battle-tested, but requires wiring routes, extractors, status codes, and test HTTP requests manually. Blood's first-party `http` package lets you annotate a `service` with `@derive(http.Api)` to generate **both the HTTP server (`Notes.Http.App`) and a matching typed client (`Notes.Http.Client`)**, testable in-process with zero sockets via `http.Call.Loopback`.

## Key Differences

| Concept | Rust (`axum`) | Blood (`http` + `@derive(http.Api)`) |
|---|---|---|
| Async runtime | External `tokio` (`async fn`) | Synchronous-style handlers over Blood's `http.serve` / `WorkerPool` |
| Route definition | `Router::new().route("/notes/{id}", get(get_note))` | `@http.get(path: "/notes/{id}")` on a `service` |
| Typed client | Separate crate / manual `reqwest` | Auto-generated `Notes.Http.Client` from `@derive(http.Api)` |
| Error -> HTTP status | Return `Result<Json<T>, StatusCode>` | `fails { std.NotFound }` automatically maps to `404` (`std.Malformed` -> `400`, bad JSON -> `422`) |
| Zero-socket testing | `tower::ServiceExt::oneshot(Request::builder()...)` | `provide { Notes.Memory, Notes.Http.App, http.Call.Loopback }` + `api.get(id)?` |
| Capability sandbox | Ambient network/fs access | Explicit `Dep.caps` and transitive `Grant` entries in `package.blood` |

> **Pre-alpha note:** Blood's `pkg/http` README explicitly warns that its built-in TLS 1.3 and crypto are early pre-alpha and unaudited — do not expose Blood TLS directly to production traffic yet.

## Verify

```bash
(cd rust && cargo test)
(cd blood && blood pkg lock && blood check && blood test)
```
