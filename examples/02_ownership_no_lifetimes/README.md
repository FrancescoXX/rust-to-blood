# 02 — Ownership Without Lifetimes (`'a` vs `view` / Origins)

Both Rust and Blood enforce single-writer / many-readers memory safety with zero garbage collection and zero hidden reference counting. The key difference is **how borrows are expressed**:

## Key Differences

| Concept | Rust | Blood |
|---|---|---|
| Borrowed parameter | `a: &str` | `a: str` (parameters borrow by default!) |
| Mutable borrow | `buf: &mut String` / `f(&mut s)` | `mut buf: str` / `f(mut s)` (explicit at call site) |
| Ownership move | `owned: String` / `f(s)` | `move owned: str` / `f(move s)` (explicit at call site) |
| Returned borrow | `fn longest<'a>(a: &'a str, b: &'a str) -> &'a str` | `fn longest(a: str, b: str) -> view str` (no `'a`!) |
| Borrowed struct field | `struct Excerpt<'a> { body: &'a str }` | `struct Excerpt { body: view str }` |
| Promote view to owned | `.to_owned()` / `.to_string()` | `.to_owned()` (or `.clone()` on an owner) |

Blood infers borrow **origins** automatically (with optional `from { a, b }` ceiling clauses when narrowing). A live `view` prevents mutating its lender until the view's last use — just like Rust's NLL — without threading `'a` through function and struct signatures.

## Verify

```bash
(cd rust && cargo test)
(cd blood && blood check && blood test)
```
