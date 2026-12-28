# 09 — Concurrency (Threads & Channels vs Structured Concurrency)

Rust provides OS threads (`std::thread::scope`) and `mpsc::channel` in `std`, with `rayon` or `tokio` added via crates for work-stealing and structured tasks. Blood builds structured concurrency directly into the language and `std.tasks` as an effect (`needs { std.tasks.Tasks }`).

## Key Differences

| Concept | Rust | Blood |
|---|---|---|
| Concurrency capability | Ambient (`std::thread::spawn` anywhere) | Explicit effect: `needs { std.tasks.Tasks }`, wired with `provide { std.tasks.PoolTasks }` |
| Scoped concurrency | `std::thread::scope(\|s\| { s.spawn(...); })` | `scope { let t = fork { ... }; std.tasks.Task.join_ok(move t) }` |
| Linear task handles | `JoinHandle` can be dropped (detaches thread) | `Task<T, E>` is **linear**: compiler refuses if you forget to join or cancel |
| Parallel map | External crate (`rayon::par_iter`) | Built-in `std.tasks.par_map(items, { x => ... })` |
| Channels | `std::sync::mpsc::channel()` | Linear MPMC `std.sync.Channel.new<T>(cap)` + `ch.sink()` + explicit `release` |
| Deterministic testing | Requires specialized runtimes (`loom`/`shuttle`) | `std.tasks.Tasks.Deterministic` + `SimClock` under `blood test --engine vm` |

## Verify

```bash
(cd rust && cargo test)
(cd blood && blood check && blood test)
```
