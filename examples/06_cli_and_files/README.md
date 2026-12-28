# 06 — CLI, Files & Stdio

A minimal `wc`-style tool that reads either a file path argument or `stdin`, counting lines, words, and bytes.

## Key Differences

| Concept | Rust | Blood |
|---|---|---|
| CLI args | `std::env::args().skip(1)` | `std.os.args()` (already excludes `argv[0]`; requires `needs { std.sys.Env }`) |
| Read file as UTF-8 | `std::fs::read_to_string(path)?` | `std.sys.Fs.read_text(path)?` (fails `{ std.sys.IoError, std.Malformed }`) |
| Read all stdin | `stdin.read_to_string(&mut buf)?` | `std.sys.Stdio.read_all_bytes(cap)?.to_str()?` |
| Write stdout | `writeln!(stdout, ...)` | `std.sys.Stdio.write_out("...\n")?` |
| Testing CLI I/O | Refactor into generic `run_with_io<R: Read, W: Write>` + temp files | Keep `run_cli()` untouched; test with `provide { Env.Test, MemFs, Stdio.Capture }` |

## Verify

```bash
(cd rust && cargo test)
(cd blood && blood check && blood test)
```
