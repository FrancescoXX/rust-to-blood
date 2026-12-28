# 04 — Effects & Mocking (`trait` DI vs `needs` / `provide`)

This is one of Blood's signature features for Rust developers. In Rust, isolating a function from the real clock or filesystem requires defining traits (`Clock`, `FileStore`), writing mock implementations, and threading `<C: Clock, F: FileStore>` (or `dyn`) through every intermediate function.

In Blood, host capabilities are **typed services** declared with `needs { std.sys.Clock, std.sys.Fs }` and wired at the root (`main` or `test`) with `provide { ... }`. The standard library already ships first-class test layers (`std.sys.Clock.Fixed`, `std.sys.Clock.Test`, `std.sys.MemFs`, `std.sys.Env.Test`, `std.sys.Stdio.Capture`).

## Key Differences

| Concept | Rust | Blood |
|---|---|---|
| Declaring dependency | Generic trait bounds `<C: Clock, F: FileStore>` | `needs { std.sys.Clock, std.sys.Fs }` |
| Swapping real vs mock | Pass `SystemClock`/`RealFs` vs `FakeClock`/`MemFs` | `provide { std.sys.Host }` vs `provide { std.sys.Clock.Test, std.sys.MemFs }` |
| Custom mockable interface | `trait Notifier` + `struct MockNotifier` | `service Notifier { ... }` + `layer Notifier.Counting: Notifier { ... }` |
| Compile-time purity | Not enforced (any function can call `std::fs::write`) | Strictly enforced: calling `Fs` without `needs { std.sys.Fs }` is a compile error |

## Verify

```bash
(cd rust && cargo test)
(cd blood && blood check && blood test)
```
