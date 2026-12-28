# 05 — Collections & Iterators (`Vec`, `Map`, Slices, Transforms)

Comparing `Vec`, hash maps, slices, sorting, and functional data transformations.

## Key Differences

| Concept | Rust | Blood |
|---|---|---|
| Imports | `use std::collections::HashMap;` | `Vec`, `Map`, `Set` are in the prelude (no imports) |
| Slice type | `&[i64]` | `[i64]` (`Vec<T>` auto-borrows to `[T]`) |
| Map ordering | `HashMap` is unordered | `Map<K, V>` preserves insertion order (until `.remove()`); `std.SecureMap` resists HashDoS |
| Zero-copy lookup | `map.get("k")` -> `Option<&V>` | `map.get_view_str("k")` -> `Option<view V>` (whereas `map.get` clones!) |
| Iterators | Lazy `.iter().filter().map().sum()` | Eager `Vec.filter`/`Vec.map`/`Vec.fold` (no lazy `Iterator` trait yet); use `for x in xs` for zero-alloc loops |
| Closures | `\|n\| n * n` | `{ n => n * n }` (second-class, passed directly to calls) |

## Verify

```bash
(cd rust && cargo test)
(cd blood && blood check && blood test)
```
