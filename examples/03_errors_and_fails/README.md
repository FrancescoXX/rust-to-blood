# 03 — Error Handling (`Result<T, E>` vs Typed `fails { ... }`)

Rust represents recoverable errors as values (`Result<T, E>`), which often leads to wrapper error enums and `From` boilerplate (or crates like `thiserror`). Blood gives functions a **typed failure row** (`fails { E1, E2 }`) checked exhaustively by the compiler.

## Key Differences

| Concept | Rust | Blood |
|---|---|---|
| Signature | `fn f() -> Result<u16, ConfigError>` | `fn f() -> u16 fails { EmptyInput, OutOfRange, std.Malformed }` |
| Composing errors | Manual wrapper enum + `From` / `thiserror` | Just list the error types in `fails { ... }` |
| Raising an error | `return Err(ConfigError::EmptyInput);` | `fail EmptyInput {}` |
| Propagation | `expr?` | `expr?` (same!) |
| Inline fallback | `parse_port(raw).unwrap_or(fallback)` | `parse_port(raw) ?? fallback` |
| Exhaustive handling | `match parse_port(raw) { Ok(p) => ..., Err(e) => ... }` | `try { parse_port(raw)? } catch { E1 => ..., E2 => ... }` |
| Convert to `Result` | Already `Result<T, E>` | `try single_fail_fn()` produces `Result<T, E>` |

Notice that in Blood, `tests` automatically infer `fails`, so you can write `assert parse_port(" 8080 ")? == 8080` directly inside `test "..." { ... }`.

## Verify

```bash
(cd rust && cargo test)
(cd blood && blood check && blood test)
```
