# 07 — JSON & Serialization (`serde_json` vs Built-in `std.json`)

In Rust, JSON serialization relies on the external `serde` + `serde_json` crates (and proc-macro compilation). In Blood, `@derive(std.Json)`, `std.json.encode`/`decode`, `format_pretty`, and zero-allocation `std.json.Cursor` are built straight into `std` with zero dependencies.

## Key Differences

| Concept | Rust | Blood |
|---|---|---|
| Dependencies | `serde = { features = ["derive"] }`, `serde_json` | Built into `std` (0 external deps) |
| Derive attribute | `#[derive(Serialize, Deserialize)]` | `@derive(std.Json)` |
| Omit `None` fields | `#[serde(skip_serializing_if = "Option::is_none")]` | `@std.Json(omit_empty)` (with default `= .None`) |
| Encode / Decode | `serde_json::to_string(&x)?` / `serde_json::from_str(&s)?` | `std.json.encode<T>(x)` / `std.json.decode<T>(s)?` |
| Pretty print | `serde_json::to_string_pretty(&x)?` | `std.json.format_pretty(compact)?` |
| Zero-alloc parsing | Custom `Deserializer` / `serde_json::Value` | Built-in `std.json.Cursor.new(bytes).field("id")?.as_u64()?` |

## Verify

```bash
(cd rust && cargo test)
(cd blood && blood check && blood test)
```
