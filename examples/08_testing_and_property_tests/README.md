# 08 — Testing, Property-Based Testing & Shrinking

Rust has built-in `#[test]` unit tests and relies on third-party crates like `proptest` or `quickcheck` for property-based testing. Blood integrates testing directly into the language (`test "name" { ... }`) and provides first-party seeded sweeps, `std.Tape` shrinking, replay tokens (`blood test --replay`), and the official `verify` package (property tests, differential comparison, and state-machine model checking).

## Key Differences

| Concept | Rust | Blood |
|---|---|---|
| Unit test | `#[test] fn name() { assert_eq!(a, b); }` | `test "human readable name" { assert a == b }` |
| Seeded sweep | External crate | Built-in: `test "name" (seed: u64)` runs seeds 0..7 (`--seeds` / `--seed`) |
| Property testing + shrinking | `proptest!` macro (`proptest` crate) | `verify.property(seed: 494, trials: 300) { mut t => ... }` (`test_deps: [verify]`) |
| VM tape fuzzing | `cargo-fuzz` / `proptest` | `test "name" (seed: u64, mut t: std.Tape)` with `blood test --engine vm --fuzz 500` |
| Overflow semantics | Wraps in `--release`, panics in debug | Always traps unless annotated `@overflow(wrap)` |

## Verify

```bash
(cd rust && cargo test)
(cd blood && blood pkg lock && blood check && blood test)
```
