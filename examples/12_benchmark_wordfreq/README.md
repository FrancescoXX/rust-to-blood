# 12 — Benchmark: Word Frequency Counter (Rust `--release` vs Blood `--release`)

A zero-dependency CPU + file-I/O benchmark comparing idiomatic Rust and Blood on a generated multi-megabyte ASCII corpus:

- Reads the entire file into memory
- Scans ASCII alphanumeric/`_` word spans in a tight byte loop
- Tallies word frequencies in the standard library hash map (`HashMap<&[u8], u64>` in Rust vs `Map<str, u64>` with `update_or_insert_str` zero-copy lookup in Blood)
- Sorts unique words by `(count DESC, word ASC)` and prints the top 5

Run the full comparison (clean release compile time, binary size, and execution time) via:

```bash
./scripts/verify_all.sh
```

## Verify Unit Tests

```bash
(cd rust && cargo test)
(cd blood && blood check && blood test)
```
