# 10 — SQLite CRUD (`rusqlite` vs Pure-Blood `bsqlite`)

Rust's `rusqlite` wraps the C `libsqlite3` library via FFI (`bundled` compiles ~250K lines of C). Blood ships `bsqlite`, a **pure-Blood, zero-C, zero-`unsafe` SQLite 3 database engine** (B-tree pager, SQL parser, WAL writer, transactions, and bound parameters) as a first-party package — plus a higher-level typed `sql` / `sql.sqlite` package with `@derive(sql.Row)` and safe `sql"..."` parameter interpolation built on top of `bsqlite`.

## Key Differences

| Concept | Rust (`rusqlite`) | Blood (`bsqlite`) |
|---|---|---|
| Engine | C FFI (`libsqlite3` bundled via `cc`) | 100% pure Blood (`pkg/bsqlite`), zero C code, zero `unsafe` |
| Resource cleanup | RAII `Drop` on `Connection` | Linear `bsqlite.Database` + `defer bsqlite.Database.close(move db)` |
| Package security | Ambient C FFI access | Explicit manifest capability grant: `caps: [.Clock, .Fs, .Stdio]` |
| In-memory DB | `Connection::open_in_memory()?` | `bsqlite.Database.open_memory_rw()?` (even runs under `provide { std.sys.MemFs }`) |
| Bound parameters | `params![title]` macro | `[bsqlite.OwnedVal.text(title)]` (or `sql"..."` in `pkg/sql`) |

## Verify

```bash
(cd rust && cargo test)
(cd blood && blood pkg lock && blood check && blood test)
```
