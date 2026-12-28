#!/usr/bin/env bash
set -euo pipefail

export PATH="$HOME/.local/bin:$HOME/.blood/bin:$HOME/.cargo/bin:$PATH"

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
EXAMPLES_DIR="$REPO_ROOT/examples"

echo "=== Toolchain ==="
echo "- Rust:  $(rustc --version)"
echo "- Cargo: $(cargo --version)"
echo "- Blood: $(blood --version)"
if command -v clang >/dev/null 2>&1; then
  echo "- Clang: $(clang --version | head -n 1)"
fi
echo ""

EXAMPLES=(
  01_basics_and_structs
  02_ownership_no_lifetimes
  03_errors_and_fails
  04_effects_and_mocking
  05_collections_and_iterators
  06_cli_and_files
  07_json_and_serialization
  08_testing_and_property_tests
  09_concurrency
  10_sqlite_crud
  11_http_api
  12_benchmark_wordfreq
)

pass_count=0
fail_count=0
total_checks=0
rows=()

for ex in "${EXAMPLES[@]}"; do
  rust_dir="$EXAMPLES_DIR/$ex/rust"
  blood_dir="$EXAMPLES_DIR/$ex/blood"

  rust_status="PASS"
  total_checks=$((total_checks + 1))
  if (cd "$rust_dir" && cargo test --quiet >/dev/null 2>&1); then
    pass_count=$((pass_count + 1))
  else
    rust_status="FAIL"
    fail_count=$((fail_count + 1))
  fi

  blood_status="PASS"
  total_checks=$((total_checks + 1))
  if (
    cd "$blood_dir"
    if grep -qE '(deps:|test_deps:)' package.blood && [ ! -f package.lock ]; then
      blood pkg lock >/dev/null 2>&1
    fi
    blood check >/dev/null 2>&1 && blood test >/dev/null 2>&1
  ); then
    pass_count=$((pass_count + 1))
  else
    blood_status="FAIL"
    fail_count=$((fail_count + 1))
  fi

  rows+=("| \`$ex\` | $rust_status | $blood_status |")
done

echo "### Verification Matrix"
echo ""
echo "| Example | Rust (\`cargo test\`) | Blood (\`blood check && blood test\`) |"
echo "| --- | :---: | :---: |"
for row in "${rows[@]}"; do
  echo "$row"
done
echo ""
echo "**Summary:** $pass_count/$total_checks checks passed ($fail_count failed)."
echo ""

if [ "$fail_count" -ne 0 ]; then
  echo "ERROR: One or more examples failed verification." >&2
  exit 1
fi

# ==============================================================================
# Benchmark: 12_benchmark_wordfreq (Rust --release vs Blood --release)
# ==============================================================================
BENCH_DIR="$EXAMPLES_DIR/12_benchmark_wordfreq"
CORPUS="/tmp/rust_to_blood_bench_corpus.txt"
BLOOD_BIN="/tmp/rust_to_blood_wordfreq_blood"
RUST_BIN="$BENCH_DIR/rust/target/release/wordfreq"

cleanup() {
  rm -f "$CORPUS" "$BLOOD_BIN"
}
trap cleanup EXIT

python3 - "$CORPUS" "$BENCH_DIR" "$RUST_BIN" "$BLOOD_BIN" << 'PY'
import os
import statistics
import subprocess
import sys
import time

corpus_path, bench_dir, rust_bin, blood_bin = sys.argv[1:5]

# Generate deterministic ~15 MB ASCII text corpus (~2.1M words, ~512 unique tokens)
vocab = [
    "blood", "rust", "ownership", "borrowing", "effects", "needs", "provide",
    "fails", "compiler", "systems", "memory", "safety", "zero", "cost",
    "linear", "types", "views", "origins", "sqlite", "bsqlite", "http",
    "server", "client", "loopback", "testing", "verify", "property", "shrink",
    "concurrency", "scope", "fork", "channel", "atomic", "mutex", "slice",
    "vector", "hashmap", "benchmark", "release", "native", "binary", "fast",
    "clean", "idiom", "pattern", "match", "struct", "enum", "derive", "json",
]
extra = [f"token_{i:03d}" for i in range(462)]
words = vocab + extra

lines = []
idx = 0
n_vocab = len(vocab)
n_words = len(words)
for line_no in range(180000):
    # Zipf-like skew: mix frequent core words with longer-tail tokens
    w0 = vocab[(line_no * 7) % 12]
    w1 = vocab[(line_no * 13 + 3) % n_vocab]
    w2 = words[(line_no * 31 + 5) % n_words]
    w3 = vocab[(line_no * 5 + 1) % 6]
    w4 = words[(line_no * 17 + 11) % n_words]
    w5 = vocab[(line_no * 3) % 4]
    w6 = words[(line_no * 23 + 7) % n_words]
    w7 = vocab[(line_no * 11 + 2) % 20]
    w8 = vocab[(line_no * 19) % n_vocab]
    w9 = words[(line_no * 29 + 1) % n_words]
    w10 = vocab[(line_no * 2) % 8]
    w11 = vocab[(line_no * 7 + 4) % 15]
    lines.append(f"{w0} {w1}, {w2} {w3}; {w4} {w5} {w6} {w7}: {w8} {w9} {w10} {w11}.\n")

with open(corpus_path, "w", encoding="ascii") as f:
    f.writelines(lines)

corpus_mb = os.path.getsize(corpus_path) / (1024 * 1024)

# Clean release compile: Rust
rust_dir = os.path.join(bench_dir, "rust")
subprocess.run(["cargo", "clean"], cwd=rust_dir, check=True, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
t0 = time.perf_counter()
subprocess.run(["cargo", "build", "--release", "--quiet"], cwd=rust_dir, check=True)
rust_compile_s = time.perf_counter() - t0
rust_size_kb = os.path.getsize(rust_bin) / 1024.0

# Clean release compile: Blood
blood_dir = os.path.join(bench_dir, "blood")
blood_store = os.path.join(blood_dir, ".blood")
if os.path.exists(blood_store):
    subprocess.run(["rm", "-rf", blood_store], check=True)
t0 = time.perf_counter()
subprocess.run(["blood", "build", "--release", "-o", blood_bin], cwd=blood_dir, check=True, stdout=subprocess.DEVNULL)
blood_compile_s = time.perf_counter() - t0
blood_size_kb = os.path.getsize(blood_bin) / 1024.0

# Verify identical output
rust_out = subprocess.check_output([rust_bin, corpus_path], text=True).strip()
blood_out = subprocess.check_output([blood_bin, corpus_path], text=True).strip()
if rust_out != blood_out:
    raise SystemExit(f"Benchmark output mismatch!\nRust:  {rust_out}\nBlood: {blood_out}")

# Warm-up + 5 timed runs each
subprocess.run([rust_bin, corpus_path], check=True, stdout=subprocess.DEVNULL)
subprocess.run([blood_bin, corpus_path], check=True, stdout=subprocess.DEVNULL)

rust_times = []
blood_times = []
for _ in range(5):
    t0 = time.perf_counter()
    subprocess.run([rust_bin, corpus_path], check=True, stdout=subprocess.DEVNULL)
    rust_times.append((time.perf_counter() - t0) * 1000.0)

    t0 = time.perf_counter()
    subprocess.run([blood_bin, corpus_path], check=True, stdout=subprocess.DEVNULL)
    blood_times.append((time.perf_counter() - t0) * 1000.0)

rust_ms = statistics.median(rust_times)
blood_ms = statistics.median(blood_times)

print(f"### Benchmark: `12_benchmark_wordfreq` ({corpus_mb:.1f} MB corpus, 5-run median)")
print("")
print(f"- Verified identical output: `{rust_out}`")
print("")
print("| Metric | Rust (`--release`) | Blood (`--release`) | Blood / Rust |")
print("| --- | ---: | ---: | ---: |")
print(f"| Clean release compile time | {rust_compile_s:.2f} s | {blood_compile_s:.2f} s | {blood_compile_s / rust_compile_s:.2f}x |")
print(f"| Release binary size (unstripped) | {rust_size_kb:.0f} KB | {blood_size_kb:.0f} KB | {blood_size_kb / rust_size_kb:.2f}x |")
print(f"| Execution time (median of 5) | {rust_ms:.1f} ms | {blood_ms:.1f} ms | {blood_ms / rust_ms:.2f}x |")
PY
