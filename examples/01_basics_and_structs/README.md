# 01 — Basics, Structs, Enums & Pattern Matching

Side-by-side comparison of fundamental syntax, structs, enums, derives, methods, and pattern matching.

## Key Differences

| Concept | Rust | Blood |
|---|---|---|
| Local mutability | Immutable by default (`let mut x`) | Mutable by default (`let x = 0`, reassign directly) |
| Path separator | `::` (`Shape::Dot`, `std::fmt`) | `.` (`Shape.Dot`, `std.sys.Stdio`) |
| Derives | `#[derive(Debug, Clone, Copy, PartialEq, Eq)]` | `@derive(Copy, Eq, Show)` |
| Struct field defaults | No built-in syntax (use `Default` / constructors) | Inline defaults: `pub priority: u64 = 1` |
| Methods | `impl Task { fn summary(&self) -> String }` | `pub fn Task.summary(t: Task) -> str` (params borrow by default) |
| Option literals | `Some(42)` / `None` | `.Some(42)` / `.None` (or `Option.Some(42)`) |
| Pattern condition | `if let Some(n) = v` | `if v is .Some(n)` |
| String formatting | `format!("[P{}] {}", self.priority, self.title)` | `"[P${t.priority}] ${t.title}"` (requires `Show`) |
| Semicolons | Required on statements | Omitted (newline-delimited) |

## Verify

```bash
(cd rust && cargo test)
(cd blood && blood check && blood test)
```
