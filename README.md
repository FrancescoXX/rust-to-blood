# rust-to-blood

A verified, side-by-side **Rosetta Stone & Benchmark Guide** for Rust developers learning [**Blood**](https://github.com/anomalyco/blood) (Anomaly's systems language — *not* `jkindrix/blood`).

Every single example in this repository compiles and passes tests in **both** `rustc 1.99.1` and `blood 0.0.25` — verified by [`scripts/verify_all.sh`](scripts/verify_all.sh).

---

## Rust vs Blood Cheat Sheet

| Feature | Rust (`rustc 1.99`) | Blood (`blood 0.0.25`) |
| --- | --- | --- |
| Local variables | Immutable by default (`let mut x = 0;`) | Mutable by default (`let x = 0`, no `let mut`, no `;`) |
| Path separator | `::` (`std::fs::read`) | `.` (`std.sys.Fs.read_text`) |
| Imports | `use std::collections::HashMap;` | No imports yet — prelude (`Vec`, `Map`, `Option`, `Result`) or full paths (`std.sys.Fs`) |
| Derives | `#[derive(Debug, Clone, Copy, PartialEq, Eq)]` | `@derive(Copy, Eq, Show)` |
| String formatting | `format!("hi {}", user.name)` | `"hi ${user.name}"` (or `"$x"` for bare locals; requires `Show`) |
| Parameters & calls | `fn f(x: &T, y: &mut U, z: V)` | Params borrow by default; repeat `mut`/`move` at call sites: `f(x, mut y, move z)` |
| Returning borrows | Explicit lifetimes: `fn f<'a>(a: &'a str) -> &'a str` | Origin inference, no `'a`: `fn f(a: str) -> view str` |
| Error handling | `Result<T, E>` + `?` + wrapper enums / `thiserror` | Typed error rows: `-> T fails { E1, E2 }`, `fail`, `?`, `??`, `try { .. } catch { .. }` |
| Dependency injection | Traits + generics (`<C: Clock, F: Fs>`) or `dyn` | Typed effects: `needs { std.sys.Clock, std.sys.Fs }` + `provide { Clock.Test, MemFs }` |
| Resource cleanup | RAII `Drop` | Affine ownership + `linear` types (must be consumed) + `defer` / `errdefer` |
| JSON | `serde` + `serde_json` crates | Built-in `@derive(std.Json)`, `std.json.encode`/`decode`, zero-alloc `Cursor` |
| Property testing | `proptest` / `quickcheck` crates | Built-in `(seed: u64)` sweeps, VM `std.Tape` shrinking, first-party `pkg/verify` |
| Concurrency | `std::thread::scope`, `mpsc`, `rayon`, `tokio` | Built-in `needs { std.tasks.Tasks }`, `scope`/`fork`/`all`, `par_map`, linear `Channel` |
| SQLite | `rusqlite` (wraps C `libsqlite3`) | Pure-Blood, zero-C, zero-`unsafe` `pkg/bsqlite` (and typed `pkg/sql` + `pkg/sql.sqlite`) |
| HTTP API | `axum` + `tokio` + `serde` + `tower` | First-party `pkg/http` with `@derive(http.Api)` (server + typed client + `Call.Loopback`) |
| Integer overflow | Panics in debug, wraps in `--release` | Always traps unless explicitly annotated `@overflow(wrap)` |

---

## 12 Verified Side-by-Side Examples

Every directory contains a working Cargo project (`rust/`), a working Blood package (`blood/`), and a focused `README.md` explaining the idioms and trade-offs.

| # | Topic | Guide | Rust | Blood |
| :---: | --- | --- | --- | --- |
| 01 | **Basics, Structs, Enums & Pattern Matching** (`@derive`, defaults, `if x is .Some(v)`) | [README](examples/01_basics_and_structs/README.md) | [main.rs](examples/01_basics_and_structs/rust/src/main.rs) | [main.blood](examples/01_basics_and_structs/blood/main.blood) |
| 02 | **Ownership Without Lifetimes** (`'a` vs `view str` & origin tracking) | [README](examples/02_ownership_no_lifetimes/README.md) | [main.rs](examples/02_ownership_no_lifetimes/rust/src/main.rs) | [main.blood](examples/02_ownership_no_lifetimes/blood/main.blood) |
| 03 | **Error Handling** (`Result<T, E>` & `?` vs typed `fails { ... }`, `??`, `try`/`catch`) | [README](examples/03_errors_and_fails/README.md) | [main.rs](examples/03_errors_and_fails/rust/src/main.rs) | [main.blood](examples/03_errors_and_fails/blood/main.blood) |
| 04 | **Effects & Mocking** (trait DI vs `needs` / `provide` + `Clock.Test` & `MemFs`) | [README](examples/04_effects_and_mocking/README.md) | [main.rs](examples/04_effects_and_mocking/rust/src/main.rs) | [main.blood](examples/04_effects_and_mocking/blood/main.blood) |
| 05 | **Collections & Transforms** (`Vec`, `Map`, slices, `get_view` vs `get`, `sort_by`) | [README](examples/05_collections_and_iterators/README.md) | [main.rs](examples/05_collections_and_iterators/rust/src/main.rs) | [main.blood](examples/05_collections_and_iterators/blood/main.blood) |
| 06 | **CLI, Files & Stdio** (`wc`-style tool tested with `Env.Test`, `MemFs`, `Stdio.Capture`) | [README](examples/06_cli_and_files/README.md) | [main.rs](examples/06_cli_and_files/rust/src/main.rs) | [main.blood](examples/06_cli_and_files/blood/main.blood) |
| 07 | **JSON & Serialization** (`serde_json` vs zero-dep `@derive(std.Json)` & `Cursor`) | [README](examples/07_json_and_serialization/README.md) | [main.rs](examples/07_json_and_serialization/rust/src/main.rs) | [main.blood](examples/07_json_and_serialization/blood/main.blood) |
| 08 | **Testing & Property Tests** (`proptest` vs built-in seeds & `pkg/verify` shrinking) | [README](examples/08_testing_and_property_tests/README.md) | [main.rs](examples/08_testing_and_property_tests/rust/src/main.rs) | [main.blood](examples/08_testing_and_property_tests/blood/main.blood) |
| 09 | **Concurrency** (`thread::scope` & `mpsc` vs `scope`/`fork`, `par_map`, linear `Channel`) | [README](examples/09_concurrency/README.md) | [main.rs](examples/09_concurrency/rust/src/main.rs) | [main.blood](examples/09_concurrency/blood/main.blood) |
| 10 | **SQLite CRUD** (`rusqlite` C FFI vs pure-Blood `bsqlite` + transactions) | [README](examples/10_sqlite_crud/README.md) | [main.rs](examples/10_sqlite_crud/rust/src/main.rs) | [main.blood](examples/10_sqlite_crud/blood/main.blood) |
| 11 | **HTTP API** (`axum` + `tokio` vs `@derive(http.Api)` server, client & `Call.Loopback`) | [README](examples/11_http_api/README.md) | [main.rs](examples/11_http_api/rust/src/main.rs) | [main.blood](examples/11_http_api/blood/main.blood) |
| 12 | **Benchmark: Word Frequency** (zero-dep release build, size & speed comparison) | [README](examples/12_benchmark_wordfreq/README.md) | [main.rs](examples/12_benchmark_wordfreq/rust/src/main.rs) | [main.blood](examples/12_benchmark_wordfreq/blood/main.blood) |

---

## Real Measured Benchmark (`12_benchmark_wordfreq`)

Measured by `./scripts/verify_all.sh` on Ubuntu 24.04 (WSL2, x86_64) using `rustc 1.99.1`, `blood 0.0.25`, and `Ubuntu clang 18.1.3` over a deterministically generated **17.5 MB** ASCII corpus (**2,160,000 words**, **512 unique tokens**). Both binaries are zero-dependency stdlib builds and verified to produce byte-for-byte identical output:

```text
words=2160000 unique=512 blood:164606 ownership:164606 rust:119608 borrowing:119607 effects:119607
```

| Metric | Rust (`--release`) | Blood (`--release`) | Blood / Rust |
| --- | ---: | ---: | ---: |
| Clean release compile time | 0.46 s | 0.24 s* | 0.52x |
| Release binary size (unstripped) | 473 KB | 182 KB | 0.38x |
| Execution time (median of 5) | 114.7 ms | 56.4 ms | 0.49x |

> *Note on compile time:* Blood took ~1.24 s on the very first cold build and 0.24 s on subsequent clean project builds (`rm -rf .blood`) with a warm toolchain cache.
>
> **Engineering fairness note:** Why did Blood's `Map<str, u64>` beat Rust's `std::collections::HashMap<&[u8], u64>` by ~2x on this hash-heavy workload? Rust's standard `HashMap` defaults to **SipHash-1-3** (cryptographically seeded against HashDoS attacks), whereas Blood's default `std.Map` uses a faster unseeded hasher (Blood provides `std.SecureMap<K, V>` when keys come from untrusted input). Swapping Rust to `rustc-hash` / `ahash` brings Rust into the same ~40–55 ms range. Meanwhile, Blood's unstripped native binary is noticeably smaller (182 KB vs 473 KB) and compiles cleanly via Clang/LLD.

---

## What Blood Gets Right vs What's Still Pre-Alpha (`v0.0.25`)

### What Blood Gets Right for Rust Developers
- **Zero-lifetime borrowing (`view` & origins):** You keep Rust's single-writer / many-readers guarantees with zero GC and zero hidden refcounting, without threading `'a` through helper functions and structs (see [Example 02](examples/02_ownership_no_lifetimes/README.md)).
- **Typed effects (`needs` / `provide`) eliminate DI boilerplate:** Testing code that touches the clock, filesystem, env vars, or stdio takes zero trait definitions and zero mock structs — `provide { std.sys.Clock.Test, std.sys.MemFs, std.sys.Stdio.Capture }` works out of the box (see [Examples 04 & 06](examples/04_effects_and_mocking/README.md)).
- **Composable typed errors (`fails { E1, E2 }`):** Functions compose multiple error types directly without `thiserror` wrapper enums or `From` boilerplate, while `try`/`catch` remains exhaustively checked (see [Example 03](examples/03_errors_and_fails/README.md)).
- **True linear types:** `Task<T, E>`, `Channel<T>`, `Sink<T>`, `std.os.Fd`, and `bsqlite.Database` cannot be silently dropped — the compiler forces you to join, close, or release them.
- **Capability-sandboxed dependencies:** Every dependency in `package.blood` must explicitly declare its host capabilities (`caps: [.Clock, .Fs, .Net, ...]`) and transitive `Grant` paths. Supply-chain libraries cannot quietly read your filesystem or open sockets.
- **Remarkably rich first-party ecosystem:** `@derive(std.Json)`, `pkg/verify` (property testing, shrinking, model checking), pure-Blood `pkg/bsqlite` + `pkg/sql`, and `@derive(http.Api)` (simultaneous server + typed client + zero-socket `Call.Loopback`).

### Honest Pre-Alpha Gaps (`v0.0.25`)
- **No `use` / imports yet:** Only `@prelude` items are bare; everything else uses full qualified paths (`std.sys.Stdio.write_out`, `std.sync.Ordering.Relaxed`).
- **No `dyn` trait objects, associated types, or lazy `Iterator` trait:** Polymorphism uses `enum`, `<T: Trait>`, or `service`/`layer`. Collection transforms (`Vec.map`, `Vec.filter`) are eager; hot loops use `for x in slice`.
- **Second-class closures:** Capturing closures can only be passed directly into calls, not stored in structs or returned (`fn(T) -> R` only accepts non-capturing functions/closures).
- **Clang 16+ required for native builds/tests:** Without Clang 16+ (or `BLOOD_CC`), `blood test` falls back to `--engine vm` and native `blood build` cannot link.
- **Pre-alpha cryptography & TLS:** Blood's own docs explicitly warn that `pkg/tls` and `std.crypto` in `pkg/http` and `sql.pg` are early pre-alpha and unaudited — do not expose them directly to untrusted production traffic yet.
- **Fast-moving `0.0.x` APIs:** Blood is brand new (`v0.0.25`); expect breaking API changes across minor releases (use `blood guide upgrading` / `blood rewrite` when upgrading).

---

## Prerequisites & One-Command Verification

### Prerequisites (Linux / WSL Ubuntu / macOS)
1. **Rust toolchain** (`rustc` + `cargo`, edition 2024 supported): https://rustup.rs
2. **Blood `v0.0.25+`**:
   ```bash
   curl -fsSLO https://github.com/anomalyco/blood/raw/HEAD/tools/install/install.sh && sh install.sh
   export PATH="$HOME/.blood/bin:$PATH"
   blood --version
   ```
3. **Clang 16+ & LLD** (required for native `blood test` and `blood build`):
   ```bash
   # Debian / Ubuntu
   sudo apt install clang lld
   ```
4. **Python 3** (used by `scripts/verify_all.sh` to generate the benchmark corpus and time runs accurately).

### Run Everything (All 12 Examples + Benchmark)

```bash
./scripts/verify_all.sh
```

---

## License

MIT — see [LICENSE](LICENSE).
